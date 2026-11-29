//! Shared pieces for talking to a Kodamo Mask1EX over USB MIDI: finding its ports, sending CCs
//! and program changes, and reading stored voices as SysEx.
//!
//! The SysEx format is undocumented; it was read from Kodamo's Voice Organizer page.
//! Messages are `F0 00 00 <command> ... F7` with no manufacturer ID. Writing follows GEOMASK
//! (geosynths.uk/mask1): the voice goes to a user slot by its index within the user bank, then a
//! commit message stores it. Factory slots cannot be written from here, and the firmware
//! upgrade command (0x00 0x39 0x27) appears nowhere in this crate.

use midir::{MidiInputConnection, MidiOutputConnection};
use peak_probe::{input_ports, open_input, open_output, output_ports, Message, Result};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};

pub const DEFAULT_PORT_HINT: &str = "mask";
pub const VOICE_LEN: usize = 64;
/// A voice travels as two nibbles per byte, low nibble first.
pub const VOICE_NIBBLES: usize = VOICE_LEN * 2;
pub const FACTORY_VOICES: u16 = 377;
/// Where Kodamo's Organizer expects user voices in read requests. On Jeremy's unit requests
/// 384-455 return INIT voices and no request returns what is stored in U000-U199, so the
/// read-based tools (SlotWatcher, mask-map, mask-learn) cannot see user voices there.
pub const FIRST_USER_SLOT: u16 = 384;
pub const USER_VOICES: u16 = 200;
pub const NAME_RANGE: std::ops::Range<usize> = 1..9;

const SYSEX_START: u8 = 0xF0;
const SYSEX_END: u8 = 0xF7;
const CMD_REQUEST_VOICE: u8 = 0x02;
const CMD_WRITE_VOICE: u8 = 0x01;
const COMMIT: [u8; 7] = [SYSEX_START, 0x00, 0x00, 0x05, 0x7F, 0x7F, SYSEX_END];
const CC_BANK_LSB: u8 = 32;
/// Program changes reach voices in banks of 128. Measured on Jeremy's original Mask1EX:
/// banks 0-1 are factory P000-P255, bank 2 is U000-U127, bank 3 is U128-U199.
const BANK_SIZE: u16 = 128;
const FIRST_USER_BANK: u16 = 2;
/// Gaps around the two write messages; sent closer together they can leave the firmware stuck.
const BEFORE_WRITE: Duration = Duration::from_millis(60);
const BEFORE_COMMIT: Duration = Duration::from_millis(120);
const AFTER_COMMIT: Duration = Duration::from_millis(300);
const REPLY_TIMEOUT: Duration = Duration::from_millis(500);

pub type Voice = [u8; VOICE_LEN];

/// The unit's INIT voice, as read from Jeremy's Mask1EX.
pub const INIT_VOICE: Voice = [
    0x78, 0x49, 0x4E, 0x49, 0x54, 0x00, 0x00, 0x00, 0x00, 0x7F, 0x00, 0x60, 0x0F, 0x14, 0x60, 0x0F,
    0x00, 0x60, 0x00, 0x00, 0x60, 0x0F, 0x00, 0x07, 0xE8, 0x00, 0x00, 0x0C, 0x07, 0xE8, 0x00, 0x00,
    0x0C, 0x0A, 0x00, 0x00, 0x0A, 0x00, 0x00, 0x00, 0x0C, 0x3C, 0x01, 0x00, 0x4F, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x0F, 0x00, 0x24, 0x00, 0xF0, 0x51, 0x00, 0x00, 0x00, 0x67, 0x00, 0x00, 0x00,
];

/// Voice parameters the Mask1EX takes as CCs (manual, "MIDI implementation"), all 0-127.
/// The mask's other three quarters (CC 94/95, 46/47, 48/49) set the same parameter as 23/24.
pub const VOICE_CCS: &[(u8, &str)] = &[
    (3, "Pan spread"), (7, "Volume"), (9, "Transpose"), (84, "Portamento"), (44, "Play mode"), (45, "Env rate scaling"),
    (14, "Osc1 tune"), (29, "Osc1 semi"), (23, "Osc1 mask"), (52, "Osc1 mask env start"), (54, "Osc1 mask env speed"), (56, "Osc1 mask env loop"),
    (103, "Osc1 attack"), (107, "Osc1 decay"), (111, "Osc1 sustain"), (115, "Osc1 release"), (25, "Osc1 level"),
    (15, "Osc2 tune"), (30, "Osc2 semi"), (24, "Osc2 mask"), (53, "Osc2 mask env start"), (55, "Osc2 mask env speed"), (57, "Osc2 mask env loop"),
    (104, "Osc2 attack"), (108, "Osc2 decay"), (112, "Osc2 sustain"), (116, "Osc2 release"), (26, "Osc2 level"),
    (31, "Noise freq"), (50, "Noise tracking"),
    (106, "Noise attack"), (110, "Noise decay"), (114, "Noise sustain"), (118, "Noise release"), (28, "Noise level"),
    (20, "Filter cutoff"), (21, "Filter resonance"), (22, "Filter mode"), (19, "Filter tracking"), (51, "Filter extra"),
    (105, "Filter attack"), (109, "Filter decay"), (113, "Filter sustain"), (117, "Filter release"), (27, "Filter env level"),
    (41, "Pitch env start"), (42, "Pitch env speed"), (43, "Pitch env end"),
    (33, "LFO1 dest"), (35, "LFO1 wave"), (37, "LFO1 delay"), (39, "LFO1 decay"), (85, "LFO1 amount"), (87, "LFO1 speed"),
    (34, "LFO2 dest"), (36, "LFO2 wave"), (38, "LFO2 delay"), (40, "LFO2 decay"), (86, "LFO2 amount"), (88, "LFO2 speed"),
    (92, "FX1 type"), (90, "FX1 balance"), (93, "FX2 type"), (91, "FX2 balance"),
    (89, "Arp speed"), (119, "Arp type"),
];

pub fn voice_request(slot: u16) -> Vec<u8> {
    vec![SYSEX_START, 0x00, 0x00, CMD_REQUEST_VOICE, (slot & 0x7F) as u8, (slot >> 7) as u8, SYSEX_END]
}

/// A write message for user voice `user_index` (0-based within the user bank, unlike reads).
pub fn voice_write(user_index: u16, voice: &Voice) -> Vec<u8> {
    let nibbles = voice.iter().flat_map(|&b| [b & 0x0F, b >> 4]);
    [SYSEX_START, 0x00, 0x00, CMD_WRITE_VOICE, (user_index & 0x7F) as u8, (user_index >> 7) as u8]
        .into_iter().chain(nibbles).chain([SYSEX_END]).collect()
}

/// Splits a voice reply into its header (whatever follows F0 before the data) and the voice.
/// The Organizer skips two bytes after F0; taking the last 128 data bytes tolerates other lengths.
pub fn decode_voice(reply: &[u8]) -> Option<(&[u8], Voice)> {
    let body = reply.strip_prefix(&[SYSEX_START])?.strip_suffix(&[SYSEX_END])?;
    let (header, nibbles) = body.split_at(body.len().checked_sub(VOICE_NIBBLES)?);
    let mut voice = [0; VOICE_LEN];
    for (byte, pair) in voice.iter_mut().zip(nibbles.chunks_exact(2)) {
        *byte = pair[0] & 0x0F | pair[1] << 4;
    }
    Some((header, voice))
}

pub fn voice_name(voice: &Voice) -> String {
    voice[NAME_RANGE].iter().map(|&b| peak_probe::printable(b)).collect()
}

/// (offset, before, after) for every byte that differs.
pub fn diff(before: &Voice, after: &Voice) -> Vec<(usize, u8, u8)> {
    (0..VOICE_LEN).filter(|&i| before[i] != after[i]).map(|i| (i, before[i], after[i])).collect()
}

/// A two-way connection to the Mask1EX.
pub struct Mask {
    out: MidiOutputConnection,
    rx: Receiver<Message>,
    _input: MidiInputConnection<()>,
    channel: u8,
    pub in_name: String,
    pub out_name: String,
}

impl Mask {
    /// `channel` is 1-16, the unit's Global > MIDI CH.
    pub fn connect(port_hint: &str, channel: u8) -> Result<Self> {
        let missing = |kind: &str| format!("no MIDI {kind} port with \"{port_hint}\" in its name");
        let (in_port, in_name) = input_ports()?.find(port_hint).ok_or_else(|| missing("input"))?;
        let (out_port, out_name) = output_ports()?.find(port_hint).ok_or_else(|| missing("output"))?;
        let (input, rx) = open_input(&in_port, "mask in")?;
        let out = open_output(&out_port, "mask out")?;
        Ok(Self { out, rx, _input: input, channel: channel.clamp(1, 16) - 1, in_name, out_name })
    }

    pub fn incoming(&self) -> &Receiver<Message> {
        &self.rx
    }

    fn send(&mut self, bytes: &[u8]) -> Result<()> {
        Ok(self.out.send(bytes)?)
    }

    pub fn cc(&mut self, number: u8, value: u8) -> Result<()> {
        self.send(&[0xB0 | self.channel, number, value])
    }

    /// Velocity 0 releases the key.
    pub fn note(&mut self, key: u8, velocity: u8) -> Result<()> {
        self.send(&[0x90 | self.channel, key, velocity])
    }

    /// Bank 0 is the factory presets, banks 1-4 the user voices.
    pub fn select(&mut self, bank: u8, program: u8) -> Result<()> {
        self.cc(CC_BANK_LSB, bank)?;
        self.send(&[0xC0 | self.channel, program])
    }

    /// Reads `count` stored voices from `first`, stopping at the first slot that does not answer.
    pub fn read_bank(&mut self, first: u16, count: u16) -> Result<Vec<Voice>> {
        let mut bank = Vec::with_capacity(count as usize);
        for slot in first..first + count {
            match self.read_voice(slot)? {
                Some(voice) => bank.push(voice),
                None => break,
            }
        }
        Ok(bank)
    }

    pub fn read_voice(&mut self, slot: u16) -> Result<Option<Voice>> {
        Ok(self.request_voice(slot)?.as_deref().and_then(decode_voice).map(|(_, voice)| voice))
    }

    /// Selects user voice `user_index` (0-199), loading it into the playing part.
    pub fn select_user(&mut self, user_index: u16) -> Result<()> {
        self.select((FIRST_USER_BANK + user_index / BANK_SIZE) as u8, (user_index % BANK_SIZE) as u8)
    }

    /// Stores `voice` permanently in a user slot. The playing part keeps its old sound until
    /// the slot is selected again.
    pub fn write_user_voice(&mut self, user_index: u16, voice: &Voice) -> Result<()> {
        if user_index >= USER_VOICES {
            return Err(format!("user voice {user_index} is outside 0-{}", USER_VOICES - 1).into());
        }
        std::thread::sleep(BEFORE_WRITE);
        self.send(&voice_write(user_index, voice))?;
        std::thread::sleep(BEFORE_COMMIT);
        self.send(&COMMIT)?;
        std::thread::sleep(AFTER_COMMIT);
        Ok(())
    }

    pub fn drain(&self) {
        while self.rx.try_recv().is_ok() {}
    }

    /// Asks for a stored voice and returns the raw SysEx reply, joined if it arrived in pieces.
    pub fn request_voice(&mut self, slot: u16) -> Result<Option<Vec<u8>>> {
        self.request_voice_within(slot, REPLY_TIMEOUT)
    }

    /// As `request_voice`, giving up after `timeout`; a short one keeps scans over silent slots quick.
    pub fn request_voice_within(&mut self, slot: u16, timeout: Duration) -> Result<Option<Vec<u8>>> {
        self.drain();
        self.send(&voice_request(slot))?;
        let deadline = Instant::now() + timeout;
        let mut reply = Vec::new();
        while let Some(left) = deadline.checked_duration_since(Instant::now()) {
            let Ok((_, bytes)) = self.rx.recv_timeout(left) else { break };
            if reply.is_empty() && bytes.first() != Some(&SYSEX_START) {
                continue; // not the start of a SysEx: clock, active sensing, a stray CC
            }
            reply.extend(bytes);
            if reply.last() == Some(&SYSEX_END) {
                return Ok(Some(reply));
            }
        }
        Ok(None)
    }
}

/// Finds the user slot a panel Write lands in, then follows only that slot.
pub struct SlotWatcher {
    slot: Option<u16>,
    last: Vec<Voice>,
}

impl SlotWatcher {
    pub fn start(mask: &mut Mask) -> Result<Self> {
        Ok(Self { slot: None, last: mask.read_bank(FIRST_USER_SLOT, USER_VOICES)? })
    }

    pub fn slot(&self) -> Option<u16> {
        self.slot
    }

    /// The stored voice that changed since the last look, as (before, after).
    pub fn changed(&mut self, mask: &mut Mask) -> Result<Option<(Voice, Voice)>> {
        let now = match self.slot {
            Some(slot) => mask.read_voice(slot)?.into_iter().collect(),
            None => mask.read_bank(FIRST_USER_SLOT, USER_VOICES)?,
        };
        let Some(index) = (0..now.len().min(self.last.len())).find(|&i| now[i] != self.last[i]) else {
            return Ok(None);
        };
        let pair = (self.last[index], now[index]);
        self.slot.get_or_insert(FIRST_USER_SLOT + index as u16);
        self.last = vec![now[index]];
        Ok(Some(pair))
    }
}

/// Asks a question on the console and returns the trimmed answer.
pub fn prompt(text: &str) -> Result<String> {
    use std::io::Write;
    print!("{text}");
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer)?;
    Ok(answer.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_splits_the_slot_into_seven_bit_halves() {
        assert_eq!(voice_request(FIRST_USER_SLOT), [0xF0, 0, 0, 2, 0, 3, 0xF7]);
        assert_eq!(voice_request(376), [0xF0, 0, 0, 2, 120, 2, 0xF7]);
    }

    #[test]
    fn reply_decodes_low_nibble_first_and_keeps_the_header() {
        let voice: Voice = std::array::from_fn(|i| (i * 4 + 3) as u8);
        let nibbles = voice.iter().flat_map(|&b| [b & 0x0F, b >> 4]);
        let reply: Vec<u8> = [0xF0, 0x00, 0x00].into_iter().chain(nibbles).chain([0xF7]).collect();
        let (header, decoded) = decode_voice(&reply).unwrap();
        assert_eq!(header, [0, 0]);
        assert_eq!(decoded, voice);
    }

    #[test]
    fn a_written_voice_reads_back_the_same() {
        let voice: Voice = std::array::from_fn(|i| (i * 7 + 1) as u8);
        let message = voice_write(199, &voice);
        assert_eq!(message.len(), 135);
        assert_eq!(message[..6], [0xF0, 0, 0, 1, 71, 1]);
        // a reply carries the same nibbles after a 3-byte header instead of a 6-byte one
        let reply: Vec<u8> = [0xF0, 0, 0].into_iter().chain(message[6..].iter().copied()).collect();
        assert_eq!(decode_voice(&reply).unwrap().1, voice);
    }

    #[test]
    fn short_or_unframed_replies_are_rejected() {
        assert!(decode_voice(&[0xF0, 0, 0, 1, 2, 0xF7]).is_none());
        assert!(decode_voice(&[0x90, 60, 100]).is_none());
    }

    #[test]
    fn diff_lists_changed_offsets() {
        let a = [0; VOICE_LEN];
        let mut b = a;
        b[20] = 9;
        assert_eq!(diff(&a, &b), [(20, 0, 9)]);
    }
}
