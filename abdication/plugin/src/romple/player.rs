//! One voice's Romple: the oscillator slots set to it, played for each unison
//! copy that runs. As with Spire (spire/player.rs), the Faust copy gives each
//! slot's pitch and the note-on, and the slot's controls are read from the
//! copy's DSP, where the engine has set them for this voice (modulated).

use super::{RompleOsc, RompleSettings};

/// The library's level in the voice: its loops sit at -18 dB RMS (peaks at
/// most -6 dB), so a row at 0 dB plays at -14 dB RMS, its peaks no higher
/// than -2 dB: under a Dual saw (-4.8 dB RMS, peaks at 0), as the voice's
/// saturation was built for a saw's level and recordings keep their crest
/// (ortho/player.rs's ORTHO_GAIN tells that story). Four rows at 0 dB add up.
pub const ROMPLE_GAIN: f32 = 1.6;

/// One voice's Romples: per unison copy, per slot.
pub struct RomplePlayer {
    slots: Vec<[RompleOsc; 2]>,
    rate: f32,
}

impl RomplePlayer {
    pub fn new(copies: usize) -> Self {
        Self { slots: vec![[RompleOsc::default(); 2]; copies], rate: 48_000.0 }
    }

    pub fn init(&mut self, rate: f32) {
        self.rate = rate;
        self.clear();
    }

    pub fn clear(&mut self) {
        self.slots.iter_mut().flatten().for_each(|s| *s = RompleOsc::default());
    }

    /// Play slot `s` of unison copy `copy` for one block into `mid` and
    /// `side` (replacing them): `hz` is the slot's pitch at the block's end,
    /// `note_on` whether a note started in this block. Whether it had a side
    /// (a row off centre, or on its way back).
    pub fn render(&mut self, copy: usize, s: usize, settings: &RompleSettings, hz: f32, note_on: bool,
                  mid: &mut [f32], side: &mut [f32]) -> bool {
        let osc = &mut self.slots[copy][s];
        if note_on || !osc.started() {
            osc.start();
        }
        osc.render(settings, hz, self.rate, mid, side);
        mid.iter_mut().chain(side.iter_mut()).for_each(|x| *x *= ROMPLE_GAIN);
        osc.sided()
    }
}
