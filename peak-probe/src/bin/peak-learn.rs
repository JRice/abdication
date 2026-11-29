//! Peak learn: maps the menu-only settings that have no CC or NRPN in Novation's chart.
//!
//! Change one setting on the Peak (one or two steps is enough); the tool notices which patch
//! bytes moved and asks what you changed. Type a name (e.g. "LFO 3 Rate") and Enter, or just
//! Enter to skip. Type "q" to finish. Nothing is stored on the Peak.
//!
//! Usage: cargo run --release --bin peak-learn
//! Appends to peak-learn.csv (label, offset, old, new).

use peak_probe::*;
use std::fs::OpenOptions;
use std::io::{self, BufRead, Write};
use std::time::Duration;

const LEARN_PATH: &str = "peak-learn.csv";
const DATA: std::ops::Range<usize> = 16..PATCH_LEN - 1;
const POLL: Duration = Duration::from_millis(250);

fn changed(before: &[u8], after: &[u8]) -> Vec<usize> {
    DATA.filter(|&i| before.get(i) != after.get(i)).collect()
}

fn main() -> Result<()> {
    let mut peak = Peak::connect()?;
    let mut log = OpenOptions::new().create(true).append(true).open(LEARN_PATH)?;
    if log.metadata()?.len() == 0 {
        writeln!(log, "label,offset,old,new")?;
    }
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    println!("Change one menu setting on the Peak; I'll ask what it was.");
    println!("To stop: Ctrl+C at any time (everything named so far is already saved), or \"q\" at the prompt.");
    let mut last = peak.request_patch()?;
    loop {
        std::thread::sleep(POLL);
        let now = peak.request_patch()?;
        let offsets = changed(&last, &now);
        if offsets.is_empty() {
            continue;
        }
        for &i in &offsets {
            println!("  byte {i}: {} -> {}", last[i], now[i]);
        }
        print!("What did you change? ");
        io::stdout().flush()?;
        let label = lines.next().transpose()?.unwrap_or_default();
        let label = label.trim();
        if label.eq_ignore_ascii_case("q") {
            break;
        }
        if !label.is_empty() {
            for &i in &offsets {
                writeln!(log, "{},{i},{},{}", label.replace(',', ";"), last[i], now[i])?;
            }
        }
        last = now; // a change made while you were typing shows up on the next poll
    }
    println!("Saved to {LEARN_PATH}.");
    Ok(())
}
