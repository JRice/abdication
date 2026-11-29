//! One voice's Spire: the oscillator slots set to Spire, played for each
//! unison copy that runs. As with Windows (windows/player.rs), the Faust copy
//! gives each slot's pitch, the copy's start phase and the note-on, and the
//! slot's controls are read from the copy's DSP, where the engine has set
//! them for this voice (modulated).

use super::{SpireOsc, SpireSettings};

/// Spire's level in the mixer: its waves are full-scale, a Dual's saw's level.
pub const SPIRE_GAIN: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default)]
struct SpireSlot {
    osc: SpireOsc,
    /// Cycles per sample at the end of the last block (0 before the first).
    step: f64,
}

/// One voice's Spire oscillators: per unison copy, per slot.
pub struct SpirePlayer {
    slots: Vec<[SpireSlot; 2]>,
    rate: f32,
}

impl SpirePlayer {
    pub fn new(copies: usize) -> Self {
        Self { slots: vec![[SpireSlot::default(); 2]; copies], rate: 48_000.0 }
    }

    pub fn init(&mut self, rate: f32) {
        self.rate = rate;
        self.clear();
    }

    pub fn clear(&mut self) {
        self.slots.iter_mut().flatten().for_each(|s| *s = SpireSlot::default());
    }

    /// Play slot `s` of unison copy `copy` for one block into `out`
    /// (replacing it): `hz` is the slot's pitch at the block's end, `phase`
    /// the copy's start phase, `note_on` whether a note started in this block.
    #[allow(clippy::too_many_arguments)]
    pub fn render(&mut self, copy: usize, s: usize, settings: &SpireSettings, hz: f32, phase: f32, note_on: bool,
                  out: &mut [f32]) {
        let slot = &mut self.slots[copy][s];
        let step = (hz / self.rate) as f64;
        if note_on || !slot.osc.started() {
            slot.osc.start(phase as f64, settings);
            slot.step = 0.0;
        }
        let start = if slot.step > 0.0 { slot.step } else { step };
        slot.osc.render(settings, (start, step), self.rate as f64, out);
        out.iter_mut().for_each(|x| *x *= SPIRE_GAIN);
        slot.step = step;
    }
}
