//! Mask where: finds how voice numbers line up on this unit, after a write landed on U008 while
//! reading slot 392 and selecting bank 3 / program 8 both pointed somewhere else.
//!
//! 1. Scan: requests every voice number from 0 to 1023 and lists which ranges answer, with the
//!    names at each end, and every place the name MASKTEST turns up. Read-only.
//! 2. Program changes: selects a few bank/program pairs and asks what the display shows.
//!
//! Usage: cargo run --release --bin mask-where -- [port_name_part] [midi_channel]
//! Writes mask-where-report.txt.

use mask_probe::*;
use peak_probe::log::Report;
use peak_probe::Result;
use std::time::Duration;

const REPORT_PATH: &str = "mask-where-report.txt";
const LAST_ID: u16 = 1023;
const SCAN_TIMEOUT: Duration = Duration::from_millis(150);
const MARKER: &str = "MASKTEST";
const SELECTIONS: [(u8, u8); 7] = [(0, 8), (1, 8), (2, 8), (3, 8), (4, 8), (2, 0), (3, 0)];

/// A run of consecutive voice numbers that answered: (first, last, first name, last name).
type Run = (u16, u16, String, String);

fn main() -> Result<()> {
    let arg = |n: usize| std::env::args().nth(n);
    let port_hint = arg(1).unwrap_or_else(|| DEFAULT_PORT_HINT.into());
    let channel: u8 = arg(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut mask = Mask::connect(&port_hint, channel)?;
    let mut report = Report::create(REPORT_PATH)?;
    report.line(format!("mask-where {}  port \"{}\", channel {channel}", env!("CARGO_PKG_VERSION"), mask.out_name));

    report.heading(&format!("Scan of voice numbers 0-{LAST_ID} (about two minutes)"));
    let mut runs: Vec<Run> = Vec::new();
    let mut marked = Vec::new();
    for id in 0..=LAST_ID {
        let Some((_, voice)) = mask.request_voice_within(id, SCAN_TIMEOUT)?.as_deref().and_then(decode_voice) else { continue };
        let name = voice_name(&voice);
        if name == MARKER {
            marked.push(id);
        }
        match runs.last_mut() {
            Some(run) if run.1 + 1 == id => (run.1, run.3) = (id, name),
            _ => runs.push((id, id, name.clone(), name)),
        }
        if id % 64 == 0 {
            println!("  ... {id}");
        }
    }
    for (first, last, first_name, last_name) in &runs {
        report.line(format!("{first:>4} - {last:<4} answer ({} voices): \"{first_name}\" ... \"{last_name}\"", last - first + 1));
    }
    report.line(format!("{MARKER} found at voice number(s): {marked:?}"));

    report.heading("Program changes");
    for (bank, program) in SELECTIONS {
        mask.select(bank, program)?;
        let shown = prompt(&format!("Bank {bank}, program {program} sent. What does the display show (number and name)? "))?;
        report.line(format!("bank {bank} program {program} -> {shown}"));
    }
    report.line(format!("Done. The results are in {REPORT_PATH}."));
    Ok(())
}
