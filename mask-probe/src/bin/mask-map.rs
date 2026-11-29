//! Mask map: finds where each CC parameter lives in the 64-byte voice.
//!
//! The Mask1EX cannot be asked for its edit buffer, so each round sets every CC parameter to its
//! lowest or highest value, you store the result in a spare user slot on the panel, and this
//! reads the slot back. Round 1 is all low, round 2 all high; in the seven rounds after that a
//! parameter is high when the matching bit of its number is set, so the way a voice bit behaves
//! across the rounds names the parameter that owns it.
//!
//! Usage: cargo run --release --bin mask-map -- [port_name_part] [midi_channel]
//! Writes mask-map-report.txt and mask-map.csv. Uses one user slot of your choice, which is
//! left holding a nonsense voice afterwards.

use mask_probe::*;
use peak_probe::log::Report;
use peak_probe::{hex, Result};
use std::thread::sleep;
use std::time::Duration;

const REPORT_PATH: &str = "mask-map-report.txt";
const CSV_PATH: &str = "mask-map.csv";
const SIGNATURE_BITS: usize = 7;
const ROUNDS: usize = 2 + SIGNATURE_BITS;
const CC_GAP: Duration = Duration::from_millis(3);
const CC_MAX: u8 = 127;

/// Whether parameter `index` is at its highest value in `round`.
fn is_high(round: usize, index: usize) -> bool {
    match round {
        0 => false,
        1 => true,
        _ => (index + 1) >> (round - 2) & 1 == 1, // +1 so no parameter is low in every bit round
    }
}

/// One voice bit's value in each round, packed with round 0 in bit 0.
fn bit_history(voices: &[Voice], offset: usize, bit: u8) -> u16 {
    voices.iter().enumerate().fold(0, |acc, (round, voice)| acc | ((voice[offset] >> bit & 1) as u16) << round)
}

fn signature(index: usize) -> u16 {
    (0..ROUNDS).fold(0, |acc, round| acc | (is_high(round, index) as u16) << round)
}

/// For each parameter, the (offset, bit mask) pairs whose bits follow it, straight or inverted.
fn owners(voices: &[Voice]) -> (Vec<Vec<(usize, u8)>>, Vec<(usize, u8)>) {
    let all_rounds = (1u16 << ROUNDS) - 1;
    let mut owned = vec![Vec::<(usize, u8)>::new(); VOICE_CCS.len()];
    let mut unexplained = Vec::new();
    for offset in 0..VOICE_LEN {
        for bit in 0..8 {
            let history = bit_history(voices, offset, bit);
            if history == 0 || history == all_rounds {
                continue; // never moved
            }
            let owner = (0..VOICE_CCS.len()).find(|&i| history == signature(i) || history == !signature(i) & all_rounds);
            let list = match owner {
                Some(index) => &mut owned[index],
                None => &mut unexplained,
            };
            match list.last_mut() {
                Some((at, mask)) if *at == offset => *mask |= 1 << bit,
                _ => list.push((offset, 1 << bit)),
            }
        }
    }
    (owned, unexplained)
}

/// Waits until the stored voice changes, or returns None when asked to stop.
fn read_written(mask: &mut Mask, watcher: &mut SlotWatcher) -> Result<Option<Voice>> {
    loop {
        if prompt("  Stored? Press Enter (or q to stop): ")?.eq_ignore_ascii_case("q") {
            return Ok(None);
        }
        if let Some((_, voice)) = watcher.changed(mask)? {
            return Ok(Some(voice));
        }
        println!("  No stored voice changed. Run mask-learn to find out whether it is the CCs or the Write.");
    }
}

fn main() -> Result<()> {
    let arg = |n: usize| std::env::args().nth(n);
    let port_hint = arg(1).unwrap_or_else(|| DEFAULT_PORT_HINT.into());
    let channel: u8 = arg(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    let mut mask = Mask::connect(&port_hint, channel)?;
    let mut report = Report::create(REPORT_PATH)?;
    report.line(format!("mask-map {}  port \"{}\", channel {channel}", env!("CARGO_PKG_VERSION"), mask.out_name));

    println!("On the Mask1EX, select the user voice you want to sacrifice (any INIT one) and leave it selected.");
    println!("Each round: wait for \"sent\", then press Write, Write, Write to store over that same voice.");
    let mut watcher = SlotWatcher::start(&mut mask)?;
    let mut voices = Vec::with_capacity(ROUNDS);
    for round in 0..ROUNDS {
        for (index, &(cc, _)) in VOICE_CCS.iter().enumerate() {
            mask.cc(cc, if is_high(round, index) { CC_MAX } else { 0 })?;
            sleep(CC_GAP);
        }
        println!("Round {} of {ROUNDS}: sent.", round + 1);
        let Some(voice) = read_written(&mut mask, &mut watcher)? else {
            report.line("Stopped early; nothing mapped.");
            return Ok(());
        };
        report.line(format!("round {}: {}", round + 1, hex(&voice)));
        voices.push(voice);
    }

    let (owned, unexplained) = owners(&voices);
    let fields = |bits: &[(usize, u8)]| bits.iter().map(|(at, mask)| format!("{at}:{mask:02X}")).collect::<Vec<_>>().join(" ");
    let values = |bits: &[(usize, u8)], voice: &Voice| bits.iter().map(|&(at, mask)| format!("{:02X}", voice[at] & mask)).collect::<Vec<_>>().join(" ");
    let mut csv = String::from("cc,name,fields (offset:bitmask),at CC 0,at CC 127\n");
    report.heading("Parameters (offset:bit mask, value at CC 0 -> at CC 127)");
    for (&(cc, name), bits) in VOICE_CCS.iter().zip(&owned) {
        let (low, high) = (values(bits, &voices[0]), values(bits, &voices[1]));
        let found = if bits.is_empty() { "NOT FOUND".to_string() } else { format!("{}   {low} -> {high}", fields(bits)) };
        report.line(format!("CC {cc:>3} {name:<20} {found}"));
        csv.push_str(&format!("{cc},{name},{},{low},{high}\n", fields(bits)));
    }
    report.heading("Bits that moved but follow no single parameter");
    report.line(if unexplained.is_empty() { "none".into() } else { fields(&unexplained) });
    std::fs::write(CSV_PATH, csv)?;
    report.line("");
    report.line(format!("Done. The results are in {REPORT_PATH} and {CSV_PATH}."));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A pretend synth: parameter i is a 7-bit field in byte i, except parameter 2, which is stored inverted.
    fn pretend_voice(round: usize) -> Voice {
        let mut voice = [0; VOICE_LEN];
        for index in 0..VOICE_LEN.min(VOICE_CCS.len()) {
            let value = if is_high(round, index) { 100 } else { 0 };
            voice[index] = if index == 2 { 100 - value } else { value };
        }
        voice
    }

    #[test]
    fn every_parameter_has_its_own_signature() {
        let mut seen: Vec<u16> = (0..VOICE_CCS.len()).flat_map(|i| [signature(i), !signature(i) & 0x1FF]).collect();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), VOICE_CCS.len() * 2);
    }

    #[test]
    fn fields_are_traced_to_their_parameters() {
        let voices: Vec<Voice> = (0..ROUNDS).map(pretend_voice).collect();
        let (owned, unexplained) = owners(&voices);
        assert!(unexplained.is_empty());
        assert_eq!(owned[0], [(0, 0b0110_0100)]); // 100 = the bits that differ between 0 and 100
        assert_eq!(owned[2], [(2, 0b0110_0100)]);
        assert_eq!(owned[63], [(63, 0b0110_0100)]);
        assert!(owned[VOICE_CCS.len() - 1].is_empty());
    }
}
