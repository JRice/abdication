//! A Peak patch as the synth dumps it: 527 bytes of SysEx, which is also exactly what Akmē
//! saves with the Bitwig project and sends back to restore the sound.

use std::ops::Range;

use crate::layout::Def;

pub const LEN: usize = 527;
/// Product bytes of a Peak (`01 10 00 7E`) after Novation's ID.
pub const HEADER: [u8; 8] = [0xF0, 0x00, 0x20, 0x29, 0x01, 0x10, 0x00, 0x7E];
const SUMMIT_PRODUCT: [u8; 4] = [0x01, 0x11, 0x01, 0x33];
pub const NAME: Range<usize> = 16..32;
pub const DATA_END: usize = LEN - 1;
const COMMAND: usize = 8;
/// "Replace current patch": the Peak answers a dump request with this command, so a dump
/// sent back unchanged replaces the sounding patch without storing it.
const CMD_REPLACE_CURRENT: u8 = 0x00;
const CMD_CURRENT_PATCH: u8 = 0x40;

/// The request for the sounding patch.
pub fn request() -> Vec<u8> {
    let mut r = HEADER.to_vec();
    r.extend_from_slice(&[CMD_CURRENT_PATCH, 0, 0, 0, 0, 0, 0, 0, 0xF7]);
    r
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patch {
    bytes: Vec<u8>,
}

impl Patch {
    /// A dump from the Peak (or from saved state), if it has the shape of one.
    pub fn from_dump(bytes: &[u8]) -> Option<Self> {
        let novation = bytes.len() == LEN && bytes.starts_with(&HEADER[..4]) && bytes[LEN - 1] == 0xF7;
        let product = bytes.get(4..8).is_some_and(|p| p == &HEADER[4..8] || p == SUMMIT_PRODUCT);
        let seven_bit = bytes[1..LEN - 1].iter().all(|b| *b < 0x80);
        (novation && product && seven_bit).then(|| Self { bytes: bytes.to_vec() })
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    /// The message that makes this the sounding patch.
    pub fn replace_message(&self) -> Vec<u8> {
        let mut m = self.bytes.clone();
        m[COMMAND] = CMD_REPLACE_CURRENT;
        m
    }

    pub fn get(&self, d: &Def) -> u8 {
        let b = &self.bytes;
        if d.pair {
            (b[d.offset] << 1) | (b[d.offset + 1] >> 6)
        } else {
            b[d.offset]
        }
    }

    pub fn set(&mut self, d: &Def, v: u8) {
        if d.pair {
            self.bytes[d.offset] = v >> 1;
            self.bytes[d.offset + 1] = (v & 1) << 6;
        } else {
            self.bytes[d.offset] = v & 0x7F;
        }
    }

    pub fn name(&self) -> String {
        self.bytes[NAME].iter().map(|&b| if (0x20..0x7F).contains(&b) { b as char } else { ' ' }).collect::<String>().trim_end().to_string()
    }

    /// Up to 16 printable ASCII characters, padded with spaces as the Peak does.
    pub fn set_name(&mut self, name: &str) {
        let mut chars = name.chars().filter(|c| (' '..='~').contains(c));
        for b in &mut self.bytes[NAME] {
            *b = chars.next().map(|c| c as u8).unwrap_or(b' ');
        }
    }
}

/// The MIDI messages for one change: a CC, a CC pair, or an NRPN (committed on CC 6 alone:
/// on the Peak CC 38 is a parameter of its own, never a data LSB). None for settings that
/// have no message of their own.
pub fn messages(wire: crate::layout::Wire, value: u8, channel: u8) -> Option<Vec<[u8; 3]>> {
    use crate::layout::Wire::*;
    let cc = 0xB0 | (channel & 0x0F);
    match wire {
        Cc(n) => Some(vec![[cc, n, value.min(127)]]),
        Cc14(n) => Some(vec![[cc, n, value >> 1], [cc, n + 32, (value & 1) << 6]]),
        Nrpn(msb, lsb) => Some(vec![[cc, 99, msb], [cc, 98, lsb], [cc, 6, value.min(127)]]),
        Patch => None,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::layout::{table, Wire};

    /// Jeremy's "Tardis" patch, as his Peak dumped it (peak-map's baseline).
    pub const TARDIS: &[u8; LEN] = include_bytes!("../tests/tardis.syx");

    #[test]
    fn reads_the_tardis_dump() {
        let p = Patch::from_dump(TARDIS).expect("a valid dump");
        let t = table();
        let v = |k: &str| p.get(&t.defs[t.id(k)]);
        assert_eq!(p.name(), "Tardis");
        assert_eq!(v("osc3.coarse"), 203);
        assert_eq!(v("mix.osc2"), 216);
        assert_eq!(v("filter.freq"), 190);
        assert_eq!(v("mod1.src_a"), 9);
        assert_eq!(v("mod2.dest"), 18);
        assert_eq!(v("clock.bpm"), 120);
        assert_eq!(v("arp.chance"), 100);
    }

    #[test]
    fn round_trips_every_setting() {
        let mut p = Patch::from_dump(TARDIS).unwrap();
        for d in &table().defs {
            for v in [d.min, (d.min as u16 + d.max as u16) as u8 / 2, d.max] {
                p.set(d, v);
                assert_eq!(p.get(d), v, "{}", d.key);
            }
        }
        assert!(Patch::from_dump(p.bytes()).is_some(), "edits keep the dump valid");
    }

    #[test]
    fn rejects_what_isnt_a_dump() {
        assert!(Patch::from_dump(&TARDIS[..526]).is_none());
        let mut bad = TARDIS.to_vec();
        bad[100] = 0x80;
        assert!(Patch::from_dump(&bad).is_none());
    }

    #[test]
    fn names() {
        let mut p = Patch::from_dump(TARDIS).unwrap();
        p.set_name("Blue Box Ü 2026 and more");
        assert_eq!(p.name(), "Blue Box  2026 a");
        assert_eq!(p.bytes()[31], b'a');
    }

    #[test]
    fn wire_messages() {
        assert_eq!(messages(Wire::Cc14(14), 203, 0), Some(vec![[0xB0, 14, 101], [0xB0, 46, 64]]));
        assert_eq!(messages(Wire::Nrpn(3, 2), 70, 0), Some(vec![[0xB0, 99, 3], [0xB0, 98, 2], [0xB0, 6, 70]]));
        assert_eq!(messages(Wire::Patch, 1, 0), None);
        assert_eq!(request().len(), 17);
        assert_eq!(Patch::from_dump(TARDIS).unwrap().replace_message()[8], 0);
    }
}
