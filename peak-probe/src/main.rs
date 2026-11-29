//! Peak probe: answers three questions before the Peak editor plugin is built.
//!
//! 1. What are the Peak's USB MIDI ports called?
//! 2. Can two clients open the same port at once (Windows MIDI Services multi-client)?
//! 3. Does the Peak answer a "current patch" SysEx request, and what does the dump look like?
//!
//! Then it listens for a while so knob turns on the Peak show which CC/NRPN numbers it sends.
//!
//! Usage: cargo run --release --bin peak-probe -- [listen_seconds]   (default 30)
//! Writes peak-probe-report.txt (everything printed) and current-patch.syx (if a dump arrived).

use midir::{MidiInputPort, MidiOutputPort};
use peak_probe::log::{list_ports, listen, Report};
use peak_probe::*;
use std::fs::File;
use std::io::Write;
use std::time::Duration;

const REPORT_PATH: &str = "peak-probe-report.txt";
const PATCH_PATH: &str = "current-patch.syx";

fn main() -> Result<()> {
    let listen_secs: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(30);
    let mut report = Report::create(REPORT_PATH)?;
    report.line(format!("peak-probe {}  ({})", env!("CARGO_PKG_VERSION"), std::env::consts::OS));

    report.heading("Ports");
    let inputs = input_ports()?;
    let outputs = output_ports()?;
    list_ports(&mut report, "Inputs", &inputs.names);
    list_ports(&mut report, "Outputs", &outputs.names);
    let (in_port, in_name) = inputs.peak().ok_or("no input port with \"Peak\" in its name")?;
    let (out_port, out_name) = outputs.peak().ok_or("no output port with \"Peak\" in its name")?;
    report.line(format!("Using input  \"{in_name}\""));
    report.line(format!("Using output \"{out_name}\""));

    report.heading("Multi-client");
    let (input, rx) = open_input(&in_port, "peak-probe in")?;
    check_second_open(&mut report, &in_port, &out_port);
    let mut peak = Peak::from_parts(open_output(&out_port, "peak-probe out")?, input, rx);

    report.heading("Current patch request");
    request_patch(&mut report, &mut peak)?;

    report.heading(&format!("Listening for {listen_secs} s"));
    report.line("Turn a few knobs on the Peak now (one at a time, slowly), and change patch once.");
    listen(&mut report, peak.incoming(), Duration::from_secs(listen_secs));

    report.line("");
    report.line(format!("Done. Send back {REPORT_PATH} (and {PATCH_PATH} if it was written)."));
    Ok(())
}

/// The old Windows MIDI stack refuses a second open of a port that is already open.
fn check_second_open(report: &mut Report, in_port: &MidiInputPort, out_port: &MidiOutputPort) {
    let second_in = open_input(in_port, "peak-probe in 2");
    let outs = open_output(out_port, "peak-probe out 1").and_then(|a| Ok((a, open_output(out_port, "peak-probe out 2")?)));
    report.line(format!("Second input open:  {}", outcome(&second_in)));
    report.line(format!("Two outputs open:   {}", outcome(&outs)));
}

fn outcome<T>(result: &Result<T>) -> String {
    match result {
        Ok(_) => "OK (port is shared: multi-client)".into(),
        Err(e) => format!("FAILED ({e})"),
    }
}

/// Tries a few spellings of the request until the Peak answers with a patch.
fn request_patch(report: &mut Report, peak: &mut Peak) -> Result<()> {
    let short = |header: [u8; 8]| [&header[..], &[CMD_CURRENT_PATCH, 0xF7]].concat();
    let candidates = [
        ("Peak header, padded", patch_request(PEAK_HEADER)),
        ("Peak header, short", short(PEAK_HEADER)),
        ("Summit header, padded", patch_request(SUMMIT_HEADER)),
    ];
    for (label, request) in candidates {
        report.line(format!("Sending {label}: {}", hex(&request)));
        match peak.request_patch_with(&request)? {
            Some(patch) => {
                save_patch(report, &patch);
                return Ok(());
            }
            None => report.line("  no patch reply"),
        }
    }
    report.line("The Peak never answered with a patch.");
    Ok(())
}

fn save_patch(report: &mut Report, patch: &[u8]) {
    report.line(format!("  got {} bytes (expected {PATCH_LEN})", patch.len()));
    report.line(format!("  header: {}", hex(&patch[..patch.len().min(16)])));
    if patch.len() >= 32 {
        let name: String = patch[16..32].iter().map(|&b| printable(b)).collect();
        report.line(format!("  name (bytes 16-31): \"{name}\""));
    }
    match File::create(PATCH_PATH).and_then(|mut f| f.write_all(patch)) {
        Ok(_) => report.line(format!("  saved to {PATCH_PATH}")),
        Err(e) => report.line(format!("  could not save: {e}")),
    }
}

