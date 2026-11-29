//! Peak map: learns where each CC/NRPN parameter lives in the Peak's patch dump.
//!
//! For every parameter in peak-params.csv (plus the 16 mod-matrix slots) it restores the
//! starting patch, sets the parameter to a few test values, reads the patch back and records
//! which bytes changed. Nothing is stored on the Peak: the starting patch is put back at the end.
//!
//! Usage: cargo run --release --bin peak-map
//! Writes peak-map.csv, peak-map-report.txt and baseline-patch.syx.

use peak_probe::params::{self, Kind, Param};
use peak_probe::*;
use std::fs::File;
use std::io::Write;

const MAP_PATH: &str = "peak-map.csv";
const REPORT_PATH: &str = "peak-map-report.txt";
const BASELINE_PATH: &str = "baseline-patch.syx";
/// Patch data runs from the name (byte 16) to just before F7.
const DATA: std::ops::Range<usize> = 16..PATCH_LEN - 1;
const SETTLE_MS: u64 = 30;

/// A third and two thirds of the way through the range, plus the top: three distinct values
/// show both where the parameter lives and how its value is laid out.
fn test_values(param: &Param) -> Vec<u8> {
    let span = (param.max - param.min) as u16;
    let mut values: Vec<u8> = [span / 3, span * 2 / 3, span]
        .iter()
        .map(|&step| param.min + step as u8)
        .collect();
    values.dedup();
    values
}

fn load_params() -> Vec<Param> {
    params::load().into_iter().chain(params::mod_matrix()).collect()
}

/// Prints to the console and to the report file at once.
struct Report(File);

impl Report {
    fn line(&mut self, text: impl AsRef<str>) {
        println!("{}", text.as_ref());
        let _ = writeln!(self.0, "{}", text.as_ref());
    }
}

fn changed(baseline: &[u8], patch: &[u8], ignore: &[usize]) -> Vec<usize> {
    DATA.filter(|&i| baseline.get(i) != patch.get(i) && !ignore.contains(&i)).collect()
}

fn describe_changes(baseline: &[u8], patch: &[u8], offsets: &[usize]) -> String {
    offsets
        .iter()
        .map(|&i| format!("{i}={:02X}>{:02X}", baseline[i], patch[i]))
        .collect::<Vec<_>>()
        .join(" ")
}

fn main() -> Result<()> {
    let params = load_params();
    let mut report = Report(File::create(REPORT_PATH)?);
    let mut map = File::create(MAP_PATH)?;
    writeln!(map, "section,name,kind,number,value,changes,needed_cc38")?;

    let mut peak = Peak::connect()?;
    let baseline = peak.request_patch()?;
    File::create(BASELINE_PATH)?.write_all(&baseline)?;
    report.line(format!("Baseline: {} bytes, \"{}\"", baseline.len(),
        baseline[16..32].iter().map(|&b| printable(b)).collect::<String>().trim_end()));

    // Bytes that change with nothing touched would show up in every diff.
    let mut unstable = Vec::new();
    for _ in 0..2 {
        let again = peak.request_patch()?;
        unstable.extend(changed(&baseline, &again, &unstable));
    }
    report.line(format!("Unstable bytes (ignored): {unstable:?}"));

    peak.replace_current(&baseline)?;
    peak.settle(SETTLE_MS * 2);
    let restored = peak.request_patch()?;
    let restore_ok = changed(&baseline, &restored, &unstable).is_empty();
    report.line(format!("Edit-buffer write round trip: {}", if restore_ok { "OK" } else { "MISMATCH" }));
    if !restore_ok {
        report.line("Stopping: without a reliable restore, every diff would carry the last one's changes.");
        return Ok(());
    }

    let mut touched = vec![false; PATCH_LEN];
    let mut silent = Vec::new();
    for (n, param) in params.iter().enumerate() {
        let mut any_change = false;
        for value in test_values(param) {
            peak.replace_current(&baseline)?;
            peak.settle(SETTLE_MS);
            param.kind.apply(&mut peak, value)?;
            peak.settle(SETTLE_MS);
            let mut patch = peak.request_patch()?;
            let mut offsets = changed(&baseline, &patch, &unstable);

            let mut needed_cc38 = false;
            if offsets.is_empty() && matches!(param.kind, Kind::Nrpn(..)) {
                peak.cc(38, 0)?; // some synths commit an NRPN only on the data LSB
                peak.settle(SETTLE_MS);
                patch = peak.request_patch()?;
                offsets = changed(&baseline, &patch, &unstable);
                needed_cc38 = !offsets.is_empty();
            }

            any_change |= !offsets.is_empty();
            offsets.iter().for_each(|&i| touched[i] = true);
            let changes = describe_changes(&baseline, &patch, &offsets);
            writeln!(map, "{},{},{},{value},{changes},{needed_cc38}", param.section, param.name, param.kind.label())?;
        }
        if !any_change {
            silent.push(format!("{} / {}", param.section, param.name));
        }
        report.line(format!("[{:>3}/{}] {} / {}{}", n + 1, params.len(), param.section, param.name,
            if any_change { "" } else { "  (no change seen)" }));
    }

    peak.replace_current(&baseline)?;
    report.line("");
    report.line("Starting patch restored (nothing was stored).");
    report.line(format!("Parameters with no change seen ({}): {}", silent.len(), silent.join("; ")));
    let untouched: Vec<String> = DATA
        .filter(|&i| !touched[i] && !(16..32).contains(&i))
        .map(|i| format!("{i}={:02X}", baseline[i]))
        .collect();
    report.line(format!("Data bytes no parameter touched ({}): {}", untouched.len(), untouched.join(" ")));
    report.line(format!("Send back {MAP_PATH} and {REPORT_PATH}."));
    Ok(())
}
