//! Every control on Legion's panel, and the multi/poly parameter behind it (Layer A's, found
//! by title at runtime, so Korg's numbering can change under us).
//!
//! Legion's letters: envelopes A (amp), B (Filter A), C (Filter B); LFOs W (Filter A),
//! X (Filter B), Y (pulse width / morph), Z (pitch). Korg's pitch envelope and amp LFO aren't
//! on the panel.
//!
//! Choice names marked GUESS don't line up with the manual's lists (Korg's host strings for
//! them are bare numbers); fix them here when the plugin's own panel disagrees.

use std::sync::OnceLock;

/// How a control looks and moves. Values are always Korg's normalized 0..1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Look {
    Knob,
    /// A knob whose arc starts from the middle.
    Bipolar,
    Toggle,
    /// A vertical envelope fader.
    Fader,
    /// `count` evenly spaced values; `names` when Korg's own texts are only numbers.
    Choice { count: usize, names: Option<&'static [&'static str]> },
    /// `count` evenly spaced values on a knob that drags from step to step (octaves, semitones).
    Steps(usize),
}

#[derive(Clone, Debug)]
pub struct Control {
    /// Korg's parameter title without the layer prefix, e.g. "Osc 1 Level".
    pub key: String,
    pub label: &'static str,
    pub look: Look,
    /// True for Performance-level parameters (no "A: " prefix).
    pub global: bool,
    /// Choice values Korg has but doesn't use (or repeats): stepped over, left out of lists.
    pub skip: &'static [usize],
}

impl Control {
    /// Korg's full parameter title.
    pub fn title(&self) -> String {
        if self.global {
            self.key.clone()
        } else {
            format!("A: {}", self.key)
        }
    }

    /// The choice index a normalized value falls on.
    pub fn index(&self, value: f64) -> usize {
        match self.look {
            Look::Choice { count, .. } | Look::Steps(count) if count > 1 => (value * (count - 1) as f64).round() as usize,
            Look::Toggle => (value >= 0.5) as usize,
            _ => 0,
        }
    }

    /// The normalized value of a choice index.
    pub fn value_of(&self, index: usize) -> f64 {
        match self.look {
            Look::Choice { count, .. } | Look::Steps(count) if count > 1 => index.min(count - 1) as f64 / (count - 1) as f64,
            Look::Toggle => (index > 0) as u8 as f64,
            _ => 0.0,
        }
    }

    /// The choice values to offer, in order (all but the skipped ones).
    pub fn offered(&self) -> Vec<usize> {
        let count = match self.look {
            Look::Choice { count, .. } | Look::Steps(count) => count,
            Look::Toggle => 2,
            _ => 0,
        };
        (0..count).filter(|i| !self.skip.contains(i)).collect()
    }

    /// The offered value `by` steps from `index` (wrapping), for clicks and the wheel.
    pub fn stepped(&self, index: usize, by: i32) -> usize {
        let offered = self.offered();
        if offered.is_empty() {
            return index;
        }
        // From a skipped value, count from the offered value just below it.
        let at = offered.iter().rposition(|&i| i <= index).unwrap_or(0) as i32;
        offered[(at + by).rem_euclid(offered.len() as i32) as usize]
    }

    /// The choice's own name for an index, when Korg's text is a bare number.
    pub fn name(&self, index: usize) -> Option<&'static str> {
        match self.look {
            Look::Choice { names: Some(names), .. } => names.get(index).copied(),
            _ => None,
        }
    }
}

// ---- Choice lists (from the multi/poly native manual) -----------------------------------------

/// Osc Type takes 0..3 for three types: 1 is an unused slot that plays as Classic (Jeremy
/// checked), so it reads as Classic and is skipped.
pub const OSC_TYPES: &[&str] = &["Classic", "Classic", "Digital", "Waveshaper"];
pub const CLASSIC: usize = 0;
pub const DIGITAL: usize = 2;
pub const WAVESHAPER: usize = 3;
/// 12 values: the first repeats the second (both Ramp), so it's skipped. Names as Korg's
/// panel shows them (Jeremy checked).
pub const CLASSIC_WAVES: &[&str] = &[
    "Ramp", "Ramp", "Pulse", "Triangle", "Saw/Pulse", "Saw/Triangle", "Pulse/Triangle", "Square/Triangle", "Double Saw", "Detuned Saw", "Detuned Saw 2", "Shark Fin",
];
pub const DIGITAL_MODS: &[&str] = &[
    "None", "Odd Only", "Even Only", "Skip Every 3", "Odd + Clip", "Even + Clip", "Skip + Clip", "Low 20", "Low 12", "Organ-ize", "Vintage 8", "Vintage 12", "4 Steps",
    "8 Steps", "16 Steps", "Soft Clip", "Hard Clip", "Infinite Clip", "Tilt Up", "Tilt Up +", "Tilt Down", "Tilt Down +", "Low Boost", "Low Cut", "Low Cut +", "Muted",
    "Fade Out", "Reverse", "Gain +3 dB", "Gain +6 dB", "Gain -3 dB", "Gain -6 dB",
];
/// 11 values; the manual and Korg's panel show nine, so the last two are skipped.
pub const MORPH_TYPES: &[&str] = &["None", "Stretch", "Flip", "Mirror", "Mirror Stretch", "Narrow", "Narrow Stretch", "W. NarrowStretch", "Windowed Narrow", "—", "—"];
pub const SINGLE_DOUBLE: &[&str] = &["Single", "Double"];

// ---- The table -----------------------------------------------------------------------------------

fn c(key: impl Into<String>, label: &'static str, look: Look) -> Control {
    Control { key: key.into(), label, look, global: false, skip: &[] }
}

/// A choice with values to step over.
fn skipping(key: impl Into<String>, label: &'static str, names: &'static [&'static str], skip: &'static [usize]) -> Control {
    Control { skip, ..c(key, label, named(names)) }
}

fn choice(count: usize) -> Look {
    Look::Choice { count, names: None }
}

fn named(names: &'static [&'static str]) -> Look {
    Look::Choice { count: names.len(), names: Some(names) }
}

/// The envelopes in panel order, as (Legion's letter, Korg's prefix, job).
pub const ENVELOPES: [(char, &str, &str); 3] = [('A', "Amp Env", "Amp"), ('B', "Filter A Env", "Filter A"), ('C', "Filter B Env", "Filter B")];
/// The LFOs in panel order, as (Legion's letter, Korg's prefix, job).
pub const LFOS: [(char, &str, &str); 4] = [('W', "Filter A LFO", "Filter A"), ('X', "Filter B LFO", "Filter B"), ('Y', "PW/M LFO", "PW/Morph"), ('Z', "Pitch LFO", "Pitch")];
pub const FADERS: [(&str, &str); 6] = [("Delay Time", "Dly"), ("Attack %", "Atk"), ("Hold Time", "Hold"), ("Decay %", "Dec"), ("Sustain", "Sus"), ("Release %", "Rel")];

fn build() -> Vec<Control> {
    let mut t = Vec::new();
    for n in 1..=4 {
        let o = |k: &str| format!("Osc {n} {k}");
        t.extend([
            c(o("Enable"), "On", Look::Toggle),
            skipping(o("Osc Type"), "Type", OSC_TYPES, &[1]),
            skipping(o("Classic Waveform"), "Wave", CLASSIC_WAVES, &[0]),
            c(o("Classic Wave Blend"), "Blend", Look::Knob),
            c(o("Classic PW/Morph"), "PW/Morph", Look::Knob),
            c(o("Classic PW LFO"), "PW LFO", Look::Bipolar),
            c(o("Classic 2nd Saw Lvl"), "2nd Saw", Look::Knob),
            c(o("Classic Detune"), "Detune", Look::Knob),
            c(o("Classic Detune LFO"), "Det LFO", Look::Bipolar),
            c(o("Digital Mod"), "Mod", named(DIGITAL_MODS)),
            c(o("Digital Position"), "Position", Look::Knob),
            c(o("Digital Xfade Width"), "Xfade", Look::Knob),
            skipping(o("Digital Morph Type"), "Morph type", MORPH_TYPES, &[9, 10]),
            c(o("Digital Morph"), "Morph", Look::Knob),
            c(o("Digital Morph LFO"), "Morph LFO", Look::Bipolar),
            c(o("Waveshaper Shaper"), "Shaper", choice(100)),
            c(o("Waveshaper Input"), "Input", choice(2)),
            c(o("Waveshaper Gain"), "Gain", Look::Knob),
            c(o("Waveshaper Offset"), "Offset", Look::Bipolar),
            c(o("Waveshaper Pre LPF"), "Pre LPF", Look::Bipolar),
            c(o("Waveshaper PW LFO"), "PW LFO", Look::Bipolar),
            c(o("Octave"), "Octave", Look::Steps(5)),
            c(o("Transpose"), "Semi", Look::Steps(25)),
            c(o("Tune"), "Tune", Look::Bipolar),
            c(o("Level"), "Level", Look::Knob),
            c(o("Pan"), "Pan", Look::Bipolar),
            c(o("Filter A/B"), "A↔B", Look::Knob),
        ]);
    }
    t.extend([
        c("Noise Enable", "On", Look::Toggle),
        c("Noise Source", "Source", choice(2)),
        c("Noise Level", "Level", Look::Knob),
        c("Noise Cutoff", "Cutoff", Look::Knob),
        c("Noise Speckle", "Speckle", Look::Knob),
        c("Noise Pan", "Pan", Look::Bipolar),
        c("Noise Filter A/B", "A↔B", Look::Knob),
        c("Sync Enable", "Sync", Look::Toggle),
        c("Sync Mode", "Mode", named(SINGLE_DOUBLE)),
        c("Sync 1->2", "1→2", Look::Toggle),
        c("Sync 3->4", "3→4", Look::Toggle),
        c("Ring Mod Enable", "Ring", Look::Toggle),
        c("Ring Mod Level", "Ring", Look::Knob),
        c("X-Mod Enable", "X-Mod", Look::Toggle),
        c("X-Mod 1->2 Amount", "X 1→2", Look::Knob),
        c("X-Mod 3->4 Amount", "X 3→4", Look::Knob),
    ]);
    // Each filter's envelope and LFO depths are its built-in routes from B/C and W/X.
    for (f, env, lfo) in [("A", "B Env", "LFO W"), ("B", "C Env", "LFO X")] {
        let k = |s: &str| format!("Filter {f} {s}");
        t.extend([
            c(k("Enable"), "On", Look::Toggle),
            c(k("Cutoff"), "Cutoff", Look::Knob),
            c(k("Resonance"), "Res", Look::Knob),
            c(k("Envelope"), env, Look::Bipolar),
            c(k("Vel->Env"), "Vel→Env", Look::Bipolar),
            c(k("Key Track %"), "Key", Look::Knob),
            c(k("LFO"), lfo, Look::Bipolar),
            c(k("Resonance Type"), "Res type", choice(2)),
            c(k("Bandpass"), "BP", Look::Toggle),
        ]);
    }
    t.extend([
        c("Filter Routing", "Routing", choice(2)),
        c("Amp Level", "Level", Look::Knob),
        c("Amp Velocity", "Velocity", Look::Knob),
        c("Amp Drive", "Drive", Look::Knob),
        c("Amp Key Track", "Key", Look::Knob),
        c("Amp VCA Type", "VCA", choice(6)),
    ]);
    for (_, prefix, _) in ENVELOPES {
        for (k, label) in FADERS {
            t.push(c(format!("{prefix} {k}"), label, Look::Fader));
        }
        t.push(c(format!("{prefix} Loop"), "Loop", Look::Toggle));
        t.push(c(format!("{prefix} Preset"), "Curves", choice(9)));
    }
    for (_, prefix, _) in LFOS {
        let k = |s: &str| format!("{prefix} {s}");
        t.extend([
            c(k("Waveform"), "Wave", choice(19)),
            c(k("Frequency %"), "Rate", Look::Knob),
            c(k("Note Length"), "Rate", choice(24)),
            c(k("Tempo Sync"), "Sync", Look::Toggle),
            c(k("Curve"), "Curve", Look::Bipolar),
            c(k("Fade"), "Fade", Look::Knob),
            c(k("Delay"), "Delay", Look::Knob),
            c(k("Sync Notes Mode"), "Phase", choice(2)),
        ]);
    }
    t.extend([
        c("CommonTune LFO %", "Depth", Look::Knob),
        c("CommonTune LFO Mod Wheel", "MW", Look::Bipolar),
        c("Prog Voice Assign Mode", "Voice", choice(2)),
        c("Prog Unison Voices", "Unison", choice(16)),
        c("Prog Unison Detune", "Detune", Look::Knob),
        c("Prog Unison Stereo Spread", "Spread", Look::Knob),
        c("CommonPortamento", "Glide", Look::Toggle),
        c("CommonPortamento Type", "Glide type", choice(5)),
        c("CommonPortamento Time %", "Glide time", Look::Knob),
        c("Voice Variation Scale All", "Vintage", Look::Knob),
        c("Prog Volume %", "Volume", Look::Knob),
    ]);
    t
}

pub fn table() -> &'static [Control] {
    static TABLE: OnceLock<Vec<Control>> = OnceLock::new();
    TABLE.get_or_init(build)
}

/// The index of the control with this key. Panics on a typo, which the tests catch.
pub fn id(key: &str) -> usize {
    table().iter().position(|c| c.key == key).unwrap_or_else(|| panic!("no control \"{key}\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_unique() {
        let t = table();
        for (i, a) in t.iter().enumerate() {
            assert!(t[i + 1..].iter().all(|b| b.key != a.key), "{} twice", a.key);
        }
    }

    #[test]
    fn choices_round_trip() {
        let wave = &table()[id("Osc 1 Classic Waveform")];
        for i in 0..12 {
            assert_eq!(wave.index(wave.value_of(i)), i);
        }
        assert_eq!(wave.name(11), Some("Shark Fin"));
    }

    #[test]
    fn stepping_skips_the_unused_values() {
        let ty = &table()[id("Osc 1 Osc Type")];
        assert_eq!(ty.offered(), vec![0, 2, 3]);
        assert_eq!(ty.stepped(0, 1), 2);
        assert_eq!(ty.stepped(3, 1), 0);
        assert_eq!(ty.stepped(1, 1), 2, "a preset on the unused slot steps on as Classic");
        let wave = &table()[id("Osc 1 Classic Waveform")];
        assert_eq!(wave.stepped(1, -1), 11);
    }

    /// Every title Legion asks for, checked against the probe's parameter list when it's there.
    #[test]
    fn titles_exist_in_korg_list() {
        let Ok(csv) = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../multipoly-probe/multipoly-params.csv")) else { return };
        for c in table() {
            let title = c.title();
            assert!(csv.contains(&format!(",{title},")) || csv.contains(&format!(",\"{title}\",")), "Korg has no \"{title}\"");
        }
    }
}
