//! Mask probe: answers the questions that decide how the Mask1EX editor plugin can work.
//!
//! 1. What are the Mask1EX's USB MIDI ports called?
//! 2. Does it answer a stored-voice request, and what does the reply look like?
//! 3. Does that request see the edit buffer (a CC edit shows up) or only what is stored?
//! 4. What does the unit transmit when a parameter is edited or a voice is chosen on the panel?
//!
//! It also saves both banks, as a backup and as material for mapping the 64 voice bytes.
//! Read-only apart from step 3, which selects factory voice 0 and moves its cutoff
//! (the edit buffer only; nothing is written to memory).
//!
//! Usage: cargo run --release -- [listen_seconds] [port_name_part] [midi_channel]
//!        defaults: 45, "mask", 1
//! Writes mask-probe-report.txt, mask-factory.m1b and mask-user.m1b (the Organizer's bank format).

use mask_probe::*;
use peak_probe::log::{list_ports, listen, Report};
use peak_probe::{hex, input_ports, output_ports, Result};
use std::time::Duration;

const REPORT_PATH: &str = "mask-probe-report.txt";
const FACTORY_PATH: &str = "mask-factory.m1b";
const USER_PATH: &str = "mask-user.m1b";
const CC_FILTER_CUTOFF: u8 = 20;
const SETTLE: Duration = Duration::from_millis(150);

fn main() -> Result<()> {
    let arg = |n: usize| std::env::args().nth(n);
    let listen_secs: u64 = arg(1).and_then(|s| s.parse().ok()).unwrap_or(45);
    let port_hint = arg(2).unwrap_or_else(|| DEFAULT_PORT_HINT.into());
    let channel: u8 = arg(3).and_then(|s| s.parse().ok()).unwrap_or(1);

    let mut report = Report::create(REPORT_PATH)?;
    report.line(format!("mask-probe {}  ({})", env!("CARGO_PKG_VERSION"), std::env::consts::OS));

    report.heading("Ports");
    list_ports(&mut report, "Inputs", &input_ports()?.names);
    list_ports(&mut report, "Outputs", &output_ports()?.names);
    let mut mask = match Mask::connect(&port_hint, channel) {
        Ok(mask) => mask,
        Err(e) => {
            report.line(format!("{e}. Run again with part of the right port name as the second argument."));
            return Ok(());
        }
    };
    report.line(format!("Using input  \"{}\"", mask.in_name));
    report.line(format!("Using output \"{}\", MIDI channel {channel}", mask.out_name));

    report.heading("Stored voice request");
    let Some(first) = show_voice(&mut report, &mut mask, 0)? else {
        report.line("No usable reply, so the SysEx steps are skipped.");
        return listen_step(&mut report, &mask, listen_secs);
    };
    show_voice(&mut report, &mut mask, FIRST_USER_SLOT)?;

    report.heading("Does the request see the edit buffer?");
    edit_buffer_test(&mut report, &mut mask, &first)?;

    report.heading("Banks");
    save_bank(&mut report, &mut mask, "factory", 0, FACTORY_VOICES, FACTORY_PATH)?;
    save_bank(&mut report, &mut mask, "user", FIRST_USER_SLOT, USER_VOICES, USER_PATH)?;

    listen_step(&mut report, &mask, listen_secs)
}

fn listen_step(report: &mut Report, mask: &Mask, secs: u64) -> Result<()> {
    report.heading(&format!("Listening for {secs} s"));
    report.line("On the Mask1EX now: pick a section and turn Data slowly, press Param >>, change voice once,");
    report.line("then play a note or move a mod wheel on anything routed through it.");
    listen(report, mask.incoming(), Duration::from_secs(secs));
    report.line("");
    report.line(format!("Done. The results are in {REPORT_PATH}, {FACTORY_PATH} and {USER_PATH}."));
    Ok(())
}

/// Requests one slot and prints the raw reply and the decoded voice.
fn show_voice(report: &mut Report, mask: &mut Mask, slot: u16) -> Result<Option<Voice>> {
    report.line(format!("Slot {slot}: sending {}", hex(&voice_request(slot))));
    let Some(reply) = mask.request_voice(slot)? else {
        report.line("  no reply");
        return Ok(None);
    };
    report.line(format!("  reply, {} bytes: {}", reply.len(), hex(&reply)));
    let Some((header, voice)) = decode_voice(&reply) else {
        report.line("  not a voice (too short or not framed as SysEx)");
        return Ok(None);
    };
    report.line(format!("  header after F0: {}", hex(header)));
    report.line(format!("  name \"{}\"  voice: {}", voice_name(&voice), hex(&voice)));
    Ok(Some(voice))
}

/// Selects factory voice 0, moves its cutoff by CC, and checks whether slot 0 reads back changed.
fn edit_buffer_test(report: &mut Report, mask: &mut Mask, stored: &Voice) -> Result<()> {
    mask.select(0, 0)?;
    std::thread::sleep(SETTLE);
    for cutoff in [0, 127] {
        mask.cc(CC_FILTER_CUTOFF, cutoff)?;
        std::thread::sleep(SETTLE);
        let outcome = match mask.read_voice(0)? {
            None => "no reply".to_string(),
            Some(voice) => match diff(stored, &voice).as_slice() {
                [] => "identical to the stored voice".to_string(),
                changes => changes.iter().map(|(at, a, b)| format!("byte {at}: {a:02X} -> {b:02X}")).collect::<Vec<_>>().join(", "),
            },
        };
        report.line(format!("Cutoff CC {CC_FILTER_CUTOFF} = {cutoff:>3}: {outcome}"));
    }
    mask.select(0, 0)?; // reload the voice so the cutoff edit is dropped
    report.line("Changed bytes mean the edit buffer is readable; \"identical\" means only stored voices are.");
    Ok(())
}

/// Reads `count` slots from `first` into an .m1b file (raw 64-byte voices), stopping at a gap.
fn save_bank(report: &mut Report, mask: &mut Mask, label: &str, first: u16, count: u16, path: &str) -> Result<()> {
    let bank = mask.read_bank(first, count)?;
    std::fs::write(path, bank.concat())?;
    report.line(format!("Read {} of {count} {label} voices into {path}", bank.len()));
    Ok(())
}
