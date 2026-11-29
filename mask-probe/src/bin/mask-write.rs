//! Mask write: checks the path the editor plugin would use for a full recall: store a voice
//! in a user slot, select that slot, play it.
//!
//! Stores a test voice (INIT with the name MASKTEST, a square wave on oscillator 1 and a
//! half-closed filter) in one user slot, selects it and plays four notes, then offers to
//! store a plain INIT voice there again. The unit cannot be asked what a user slot holds,
//! so whatever was in that slot before is not saved: pick one you do not need.
//!
//! Usage: cargo run --release --bin mask-write -- [user_voice] [port_name_part] [midi_channel]
//!        defaults: 8 (U08), "mask", 1
//! Writes mask-write-report.txt.

use mask_probe::*;
use peak_probe::log::Report;
use peak_probe::Result;
use std::thread::sleep;
use std::time::Duration;

const REPORT_PATH: &str = "mask-write-report.txt";
const TEST_NAME: &[u8; 8] = b"MASKTEST";
const CUTOFF_OFFSET: usize = 9;
const OSC1_MASK_OFFSET: usize = 23;
const SQUARE_MASK: u8 = 8;
const NOTES: [u8; 4] = [48, 55, 60, 67];

fn play(mask: &mut Mask) -> Result<()> {
    for key in NOTES {
        mask.note(key, 110)?;
        sleep(Duration::from_millis(500));
        mask.note(key, 0)?;
        sleep(Duration::from_millis(150));
    }
    Ok(())
}

/// Stores `voice`, selects its slot so the playing part reloads it, and plays it.
fn store_and_play(mask: &mut Mask, user_index: u16, voice: &Voice) -> Result<()> {
    mask.write_user_voice(user_index, voice)?;
    mask.select_user(user_index)?;
    sleep(Duration::from_millis(300));
    play(mask)
}

fn main() -> Result<()> {
    let arg = |n: usize| std::env::args().nth(n);
    let user_index: u16 = arg(1).and_then(|s| s.parse().ok()).unwrap_or(8);
    let port_hint = arg(2).unwrap_or_else(|| DEFAULT_PORT_HINT.into());
    let channel: u8 = arg(3).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut mask = Mask::connect(&port_hint, channel)?;
    let mut report = Report::create(REPORT_PATH)?;
    report.line(format!("mask-write {}  port \"{}\", channel {channel}, user voice {user_index}", env!("CARGO_PKG_VERSION"), mask.out_name));

    let mut test = INIT_VOICE;
    test[NAME_RANGE].copy_from_slice(TEST_NAME);
    test[CUTOFF_OFFSET] = 64;
    test[OSC1_MASK_OFFSET] = SQUARE_MASK;
    store_and_play(&mut mask, user_index, &test)?;
    let seen = prompt("Does the display show MASKTEST on that slot, and were the notes hollow and dull (square, filter half shut)? ")?;
    report.line(format!("Test voice: display and sound -> {seen}"));

    if prompt("Store a plain INIT voice there again? (Enter = yes, n = keep MASKTEST): ")?.eq_ignore_ascii_case("n") {
        report.line("Left MASKTEST in place.");
    } else {
        store_and_play(&mut mask, user_index, &INIT_VOICE)?;
        let seen = prompt("Does the display show INIT, and were the notes bright again? ")?;
        report.line(format!("INIT again: display and sound -> {seen}"));
    }
    report.line(format!("Done. The results are in {REPORT_PATH}."));
    Ok(())
}
