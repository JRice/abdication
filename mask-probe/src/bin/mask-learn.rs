//! Mask learn: two checks, then a by-hand way to map voice bytes.
//!
//! 1. Hearing test: holds a note and sweeps the filter cutoff by CC. A sweep you can hear means
//!    the Mask1EX takes CCs.
//! 2. Loop: change ONE setting on the panel, store it (Write, Write, Write), and this shows which
//!    stored bytes moved and asks for a label. The first pass also proves the Write is seen.
//! 3. Once a slot is known: sends cutoff = 0 by CC and asks you to store again, which shows
//!    whether a CC edit is something Write keeps.
//!
//! Usage: cargo run --release --bin mask-learn -- [port_name_part] [midi_channel]
//! Appends to mask-learn.csv. Stop with q at any prompt.

use mask_probe::*;
use peak_probe::Result;
use std::fs::OpenOptions;
use std::io::Write;
use std::thread::sleep;
use std::time::Duration;

const CSV_PATH: &str = "mask-learn.csv";
const CC_FILTER_CUTOFF: u8 = 20;
const CC_FILTER_RESONANCE: u8 = 21;
const TEST_KEY: u8 = 48;
const SWEEP_STEP: Duration = Duration::from_millis(25);

fn changes(before: &Voice, after: &Voice) -> String {
    diff(before, after).iter().map(|(at, a, b)| format!("{at}: {a:02X}>{b:02X}")).collect::<Vec<_>>().join("  ")
}

/// Holds a note while the cutoff goes down and back up twice, with some resonance to make it obvious.
fn hearing_test(mask: &mut Mask) -> Result<()> {
    println!("Hearing test: a held note with the filter sweeping closed and open, twice (about 13 s).");
    mask.cc(CC_FILTER_RESONANCE, 90)?;
    mask.note(TEST_KEY, 100)?;
    for value in (0..=127u8).rev().chain(0..=127).cycle().take(512) {
        mask.cc(CC_FILTER_CUTOFF, value)?;
        sleep(SWEEP_STEP);
    }
    mask.note(TEST_KEY, 0)
}

fn main() -> Result<()> {
    let arg = |n: usize| std::env::args().nth(n);
    let port_hint = arg(1).unwrap_or_else(|| DEFAULT_PORT_HINT.into());
    let channel: u8 = arg(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut mask = Mask::connect(&port_hint, channel)?;
    let mut csv = OpenOptions::new().create(true).append(true).open(CSV_PATH)?;
    let mut log = |label: &str, text: &str| writeln!(csv, "{label},{text}");

    println!("Select the user voice to sacrifice on the Mask1EX and leave it selected.");
    hearing_test(&mut mask)?;
    let heard = prompt("What did you hear? (s = note with a sweep, n = steady note, 0 = nothing): ")?;
    log("hearing test", &heard)?;

    let mut watcher = SlotWatcher::start(&mut mask)?;
    let mut cc_checked = false;
    loop {
        println!("\nChange ONE setting on the panel, then Write, Write, Write.");
        let label = prompt("Label for what you changed, e.g. \"cutoff 100 to 37\" (q to stop): ")?;
        if label.eq_ignore_ascii_case("q") {
            break;
        }
        match watcher.changed(&mut mask)? {
            None => println!("  No stored voice changed: the Write did not reach a user slot this tool can read."),
            Some((before, after)) => {
                let moved = changes(&before, &after);
                println!("  slot {}: {moved}", watcher.slot().unwrap_or_default());
                log(&label, &moved)?;
            }
        }
        if watcher.slot().is_some() && !cc_checked {
            cc_checked = true;
            mask.cc(CC_FILTER_CUTOFF, 0)?;
            println!("\nCC check: cutoff was just set to 0 by CC. Change nothing; look at Filter > CUTF if you like.");
            if prompt("Now Write, Write, Write, then press Enter (q to stop): ")?.eq_ignore_ascii_case("q") {
                break;
            }
            let moved = match watcher.changed(&mut mask)? {
                Some((before, after)) => changes(&before, &after),
                None => "nothing (Write does not keep a CC edit, or the CC was ignored)".to_string(),
            };
            println!("  CC cutoff 0, stored: {moved}");
            log("CC 20 = 0 then Write", &moved)?;
        }
    }
    println!("Saved to {CSV_PATH}.");
    Ok(())
}
