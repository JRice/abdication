//! Mask ping: checks, by eye and by ear, that ordinary channel messages reach the Mask1EX.
//! The SysEx voice request is known to work; notes, CCs and program changes are not yet.
//!
//! 1. Program changes: steps through the first three factory voices. Watch the display.
//! 2. Notes: four notes on whichever voice is selected.
//! 3. CC: one held note while volume (CC 7) fades up from silence, twice.
//!
//! Usage: cargo run --release --bin mask-ping -- [port_name_part] [midi_channel]
//! Writes mask-ping-report.txt with your answers.

use mask_probe::*;
use peak_probe::log::Report;
use peak_probe::Result;
use std::thread::sleep;
use std::time::Duration;

const REPORT_PATH: &str = "mask-ping-report.txt";
const CC_VOLUME: u8 = 7;
const NOTES: [u8; 4] = [48, 55, 60, 67];
const VELOCITY: u8 = 110;

fn pause(ms: u64) {
    sleep(Duration::from_millis(ms));
}

fn ask(report: &mut Report, question: &str) -> Result<()> {
    let answer = prompt(&format!("{question} "))?;
    report.line(format!("{question} -> {answer}"));
    Ok(())
}

fn main() -> Result<()> {
    let arg = |n: usize| std::env::args().nth(n);
    let port_hint = arg(1).unwrap_or_else(|| DEFAULT_PORT_HINT.into());
    let channel: u8 = arg(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut mask = Mask::connect(&port_hint, channel)?;
    let mut report = Report::create(REPORT_PATH)?;
    report.line(format!("mask-ping {}  port \"{}\", channel {channel}", env!("CARGO_PKG_VERSION"), mask.out_name));
    pause(1000); // let the port settle before the first short message

    println!("\n1. Program changes: factory voices 1, 2, 3, two seconds apart. Watch the Mask's display.");
    for program in 0..3 {
        mask.select(0, program)?;
        pause(2000);
    }
    ask(&mut report, "Did the display step through three voices? (y/n, and what it shows now)")?;

    println!("\n2. Four notes on the current voice.");
    for key in NOTES {
        mask.note(key, VELOCITY)?;
        pause(500);
        mask.note(key, 0)?;
        pause(150);
    }
    ask(&mut report, "Did you hear four notes? (y/n)")?;

    println!("\n3. One held note, volume fading up from silence by CC, twice.");
    mask.note(NOTES[0], VELOCITY)?;
    for value in (0..=127u8).chain(0..=127) {
        mask.cc(CC_VOLUME, value)?;
        pause(25);
    }
    mask.note(NOTES[0], 0)?;
    ask(&mut report, "What did you hear? (f = two fade-ins, s = a steady note, 0 = nothing)")?;

    report.line(format!("Done. Answers are in {REPORT_PATH}."));
    Ok(())
}
