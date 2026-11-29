//! Mask capture: plays oscillator masks as one plain note each, so a recording of the
//! Mask1EX's output holds a waveform per mask for the editor to draw.
//!
//! It stores a bare voice in user slot U199 (oscillator 1 only, filter open, no effects or
//! modulation), lets you set the recording level on a test note, then plays a three-blip
//! marker, mask 31 (a sine, to measure the note by), then masks FIRST to 511, half a second
//! apart. Record the Mask's output from before the marker until it says to stop.
//!
//! A mask repeats over 2^(top bit - 4) note cycles, so the masks from 128 up need a higher
//! note than the low ones to repeat twice within a held note.
//!
//! Usage: cargo run --release --bin mask-capture -- [note] [first_mask] [port_name_part] [midi_channel]
//!        defaults: 72, 128 (the first capture was note 48 from mask 0)
//! Writes mask-capture-log-NOTE.csv: when each note started, in ms after the marker's first blip.

use mask_probe::*;
use peak_probe::Result;
use std::fmt::Write as _;
use std::thread::sleep;
use std::time::{Duration, Instant};

const SLOT: u16 = 199;
const MASKS: u16 = 512;
/// Oscillator 1's mask: one CC per quarter of 0-511.
const MASK_CCS: [u8; 4] = [23, 94, 46, 48];
const OSC1_LEVEL_OFFSET: usize = 13;
const OSC1_LEVEL: u8 = 40;
const REFERENCE_MASK: u16 = 7;
const SINE_MASK: u16 = 31;
const MARKER_NOTE: u8 = 96;
const VELOCITY: u8 = 127;
const SETTLE: Duration = Duration::from_millis(40);
const HELD: Duration = Duration::from_millis(300);
const REST: Duration = Duration::from_millis(160);

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn set_mask(mask: &mut Mask, value: u16) -> Result<()> {
    mask.cc(MASK_CCS[(value >> 7) as usize], (value & 0x7F) as u8)
}

fn play(mask: &mut Mask, key: u8, held: Duration, rest: Duration) -> Result<()> {
    mask.note(key, VELOCITY)?;
    sleep(held);
    mask.note(key, 0)?;
    sleep(rest);
    Ok(())
}

fn main() -> Result<()> {
    let arg = |n: usize| std::env::args().nth(n);
    let note: u8 = arg(1).and_then(|s| s.parse().ok()).unwrap_or(72);
    let first: u16 = arg(2).and_then(|s| s.parse().ok()).unwrap_or(128).min(MASKS - 1);
    let port_hint = arg(3).unwrap_or_else(|| DEFAULT_PORT_HINT.into());
    let channel: u8 = arg(4).and_then(|s| s.parse().ok()).unwrap_or(1);
    let log_path = format!("mask-capture-log-{note}.csv");
    let masks: Vec<u16> = (first > SINE_MASK).then_some(SINE_MASK).into_iter().chain(first..MASKS).collect();
    let mut mask = Mask::connect(&port_hint, channel)?;

    let mut voice = INIT_VOICE;
    voice[NAME_RANGE].copy_from_slice(b"CAPTURE\0");
    voice[OSC1_LEVEL_OFFSET] = OSC1_LEVEL;
    mask.write_user_voice(SLOT, &voice)?;
    mask.select_user(SLOT)?;
    sleep(ms(300));
    println!("The Mask should now show U{SLOT} CAPTURE (this overwrote that slot).");

    set_mask(&mut mask, REFERENCE_MASK)?;
    loop {
        println!("Test note, three seconds: set the recording level so it peaks around -12 dB.");
        play(&mut mask, note, ms(3000), ms(300))?;
        if prompt("Enter to hear it again, g when the level is set: ")?.eq_ignore_ascii_case("g") {
            break;
        }
    }
    prompt("Start recording, then press Enter. Don't touch the Mask until this finishes: ")?;

    sleep(ms(1500));
    let start = Instant::now();
    for _ in 0..3 {
        play(&mut mask, MARKER_NOTE, ms(80), ms(120))?;
    }
    sleep(ms(1000));
    let mut log = String::from("mask,note_on_ms\n");
    println!("Playing {} masks on note {note}, about {} s.", masks.len(), masks.len() / 2 + 3);
    for (i, &value) in masks.iter().enumerate() {
        set_mask(&mut mask, value)?;
        sleep(SETTLE);
        writeln!(log, "{value},{}", start.elapsed().as_millis())?;
        play(&mut mask, note, HELD, REST)?;
        if i % 32 == 31 {
            println!("  {} of {}", i + 1, masks.len());
        }
    }
    sleep(ms(1000));
    std::fs::write(&log_path, log)?;
    println!("Done: stop recording. Save it as mask-capture-{note}.wav in this folder, untouched (no normalising or effects).");
    println!("Timings are in {log_path}. U{SLOT} still holds the CAPTURE voice.");
    Ok(())
}
