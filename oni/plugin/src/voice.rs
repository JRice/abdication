//! A Mask1EX voice: the 64 bytes the synth stores, which is also exactly what Oni saves with
//! the Bitwig project and writes back to restore the sound.
//!
//! The byte map follows GEOMASK (geosynths.uk/mask1). Bits it doesn't explain are kept as
//! they were, because Jeremy's factory voices use some of them.

use std::ops::Range;

pub const LEN: usize = 64;
pub const NAME: Range<usize> = 1..9;
/// User voices on the Mask1EX.
pub const USER_VOICES: u16 = 200;
const SYSEX_START: u8 = 0xF0;
const SYSEX_END: u8 = 0xF7;
const CMD_WRITE: u8 = 0x01;
/// Sent after a write: stores it in the synth's memory.
pub const COMMIT: [u8; 7] = [SYSEX_START, 0x00, 0x00, 0x05, 0x7F, 0x7F, SYSEX_END];
/// Program changes reach voices in banks of 128; on Jeremy's Mask1EX (measured with
/// mask-where) bank 2 is U000-U127 and bank 3 is U128-U199.
const BANK_SIZE: u16 = 128;
const FIRST_USER_BANK: u16 = 2;
const CC_BANK: u8 = 32;

/// The unit's INIT voice, as read from Jeremy's Mask1EX.
pub const INIT: [u8; LEN] = [
    0x78, 0x49, 0x4E, 0x49, 0x54, 0x00, 0x00, 0x00, 0x00, 0x7F, 0x00, 0x60, 0x0F, 0x14, 0x60, 0x0F,
    0x00, 0x60, 0x00, 0x00, 0x60, 0x0F, 0x00, 0x07, 0xE8, 0x00, 0x00, 0x0C, 0x07, 0xE8, 0x00, 0x00,
    0x0C, 0x0A, 0x00, 0x00, 0x0A, 0x00, 0x00, 0x00, 0x0C, 0x3C, 0x01, 0x00, 0x4F, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x0F, 0x00, 0x24, 0x00, 0xF0, 0x51, 0x00, 0x00, 0x00, 0x67, 0x00, 0x00, 0x00,
];

/// Where a setting sits in the voice and how its number is packed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    /// `width` bits of one byte, starting at bit `shift`.
    Bits { offset: usize, shift: u8, width: u8 },
    /// A whole byte as a two's-complement number.
    Signed(usize),
    /// Seven bits as a two's-complement number (the eighth bit is another setting).
    Signed7(usize),
    /// An oscillator mask, 0-511: the low byte here, bit 8 as 0x40 four bytes on.
    Mask(usize),
    /// `width` bits holding `top - value`.
    Reversed { offset: usize, shift: u8, width: u8, top: i16 },
    /// A nibble holding value + `bias`.
    Biased { offset: usize, shift: u8, bias: i16 },
    /// A layer's or split's other voice, 16 bits: factory voice n as n, user voice n as -(n + 1).
    Linked(usize),
}

fn bit_mask(shift: u8, width: u8) -> u8 {
    (((1u16 << width) - 1) as u8) << shift
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Voice {
    bytes: [u8; LEN],
}

impl Default for Voice {
    fn default() -> Self {
        Self { bytes: INIT }
    }
}

impl Voice {
    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        Some(Self { bytes: bytes.try_into().ok()? })
    }

    pub fn bytes(&self) -> &[u8; LEN] {
        &self.bytes
    }

    pub fn get(&self, field: Field) -> i16 {
        let b = &self.bytes;
        let bits = |offset: usize, shift: u8, width: u8| ((b[offset] & bit_mask(shift, width)) >> shift) as i16;
        match field {
            Field::Bits { offset, shift, width } => bits(offset, shift, width),
            Field::Signed(o) => b[o] as i8 as i16,
            Field::Signed7(o) => ((b[o] << 1) as i8 >> 1) as i16,
            Field::Mask(o) => b[o] as i16 | (bits(o + 4, 6, 1) << 8),
            Field::Reversed { offset, shift, width, top } => top - bits(offset, shift, width),
            Field::Biased { offset, shift, bias } => bits(offset, shift, 4) - bias,
            Field::Linked(o) => i16::from_le_bytes([b[o], b[o + 1]]),
        }
    }

    /// Stores `value`, leaving every bit outside the field as it was.
    pub fn set(&mut self, field: Field, value: i16) {
        let b = &mut self.bytes;
        let mut put = |offset: usize, shift: u8, width: u8, v: i16| {
            let mask = bit_mask(shift, width);
            b[offset] = (b[offset] & !mask) | (((v as u8) << shift) & mask);
        };
        match field {
            Field::Bits { offset, shift, width } => put(offset, shift, width, value),
            Field::Signed(o) => put(o, 0, 8, value),
            Field::Signed7(o) => put(o, 0, 7, value),
            Field::Mask(o) => {
                put(o, 0, 8, value & 0xFF);
                put(o + 4, 6, 1, value >> 8);
            }
            Field::Reversed { offset, shift, width, top } => put(offset, shift, width, top - value),
            Field::Biased { offset, shift, bias } => put(offset, shift, 4, value + bias),
            Field::Linked(o) => b[o..o + 2].copy_from_slice(&value.to_le_bytes()),
        }
    }

    pub fn name(&self) -> String {
        let shown = |&b: &u8| if (0x21..0x7F).contains(&b) { b as char } else { ' ' };
        self.bytes[NAME].iter().map(shown).collect::<String>().trim_end().to_string()
    }

    /// Up to eight printable ASCII characters, in capitals as the Mask shows them.
    pub fn set_name(&mut self, name: &str) {
        let mut chars = name.chars().filter(|c| (' '..='~').contains(c)).map(|c| c.to_ascii_uppercase());
        for b in &mut self.bytes[NAME] {
            *b = chars.next().map(|c| c as u8).unwrap_or(0);
        }
    }

    /// The message that stores this voice in user slot `user_index` (follow it with COMMIT).
    pub fn write_message(&self, user_index: u16) -> Vec<u8> {
        let nibbles = self.bytes.iter().flat_map(|&b| [b & 0x0F, b >> 4]);
        [SYSEX_START, 0x00, 0x00, CMD_WRITE, (user_index & 0x7F) as u8, (user_index >> 7) as u8]
            .into_iter().chain(nibbles).chain([SYSEX_END]).collect()
    }
}

/// Bank select and program change that load user voice `user_index` into the playing part.
pub fn select_user(user_index: u16, channel: u8) -> [Vec<u8>; 2] {
    let (bank, program) = (FIRST_USER_BANK + user_index / BANK_SIZE, user_index % BANK_SIZE);
    [vec![0xB0 | channel, CC_BANK, bank as u8], vec![0xC0 | channel, program as u8]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_unpack_the_init_voice() {
        let v = Voice::default();
        assert_eq!(v.get(Field::Mask(23)), 7, "saw");
        assert_eq!(v.get(Field::Bits { offset: 44, shift: 0, width: 5 }), 15, "volume");
        assert_eq!(v.get(Field::Reversed { offset: 51, shift: 0, width: 4, top: 15 }), 0, "portamento off");
        assert_eq!(v.get(Field::Biased { offset: 60, shift: 4, bias: 6 }), 0, "layer balance centred");
        assert_eq!(v.get(Field::Signed(24)), -24);
        assert_eq!(v.name(), "INIT");
    }

    #[test]
    fn a_field_leaves_its_neighbours_alone() {
        let mut v = Voice::default();
        v.set(Field::Mask(23), 300);
        assert_eq!(v.get(Field::Mask(23)), 300);
        assert_eq!(v.get(Field::Bits { offset: 27, shift: 0, width: 6 }), 12, "mask envelope speed shares the byte");
        v.set(Field::Signed7(19), -20);
        assert_eq!(v.get(Field::Signed7(19)), -20);
        assert_eq!(v.bytes()[19] & 0x80, 0, "the loop bit is untouched");
        v.set(Field::Linked(53), -9);
        assert_eq!(v.bytes()[53..55], [0xF7, 0xFF]);
    }

    #[test]
    fn names_are_eight_capitals() {
        let mut v = Voice::default();
        v.set_name("Glass jaw and more");
        assert_eq!(v.name(), "GLASS JA");
        v.set_name("ab");
        assert_eq!(v.bytes()[NAME], [b'A', b'B', 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn write_and_select_match_what_worked_on_the_hardware() {
        let m = Voice::default().write_message(199);
        assert_eq!(m.len(), 135);
        assert_eq!(m[..8], [0xF0, 0, 0, 1, 71, 1, 0x08, 0x07]);
        // mask-where: bank 2 program 8 showed U08, bank 3 program 8 showed U136, bank 4 gave U199.
        assert_eq!(select_user(8, 0), [vec![0xB0, 32, 2], vec![0xC0, 8]]);
        assert_eq!(select_user(199, 0), [vec![0xB0, 32, 3], vec![0xC0, 71]]);
    }
}
