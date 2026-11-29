//! Where every Peak setting lives in a patch dump, how it travels to the synth, and how the
//! panel shows it.
//!
//! Offsets and wires come from Jeremy's Peak (peak-map and peak-learn, Nov 2026): the dump
//! stores each value as sent, and the 8-bit "CC pair" controls take two bytes. Settings with
//! no known CC or NRPN travel inside a whole patch ("replace current patch").
//!
//! Choice names marked GUESS weren't read off the Peak; fix them here if the panel and the
//! Peak's screen disagree.

use std::collections::HashMap;
use std::sync::OnceLock;

/// How a change reaches the Peak.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wire {
    Cc(u8),
    /// MSB on `n`, the low bit as 0 or 64 on `n + 32`.
    Cc14(u8),
    Nrpn(u8, u8),
    /// No known message: the whole patch is sent.
    Patch,
}

/// How the panel shows a value.
#[derive(Clone, Copy, Debug)]
pub enum Look {
    Knob,
    /// A knob whose zero is `centre`, shown as a signed offset from it.
    Bipolar(u8),
    Choice(&'static [&'static str]),
    Toggle,
    /// A stepped number, shown as value + `shift`, or `zero` when the value is the minimum.
    Number { shift: i16, zero: Option<&'static str> },
}

#[derive(Clone, Debug)]
pub struct Def {
    pub key: String,
    pub label: String,
    pub offset: usize,
    /// Two bytes: value = byte[o] << 1 | byte[o + 1] >> 6.
    pub pair: bool,
    pub wire: Wire,
    pub min: u8,
    pub max: u8,
    pub look: Look,
    /// Buried in the Peak's menus (shown with a marker on the panel).
    pub menu: bool,
}

impl Def {
    pub fn clamp(&self, v: i32) -> u8 {
        v.clamp(self.min as i32, self.max as i32) as u8
    }

    pub fn span(&self) -> f32 {
        (self.max - self.min).max(1) as f32
    }

    /// Where `v` sits in the range, 0..1.
    pub fn fraction(&self, v: u8) -> f32 {
        (v.saturating_sub(self.min)) as f32 / self.span()
    }

    pub fn text(&self, v: u8) -> String {
        match self.look {
            Look::Knob => v.to_string(),
            Look::Bipolar(c) => signed(v as i32 - c as i32),
            Look::Choice(names) => names
                .get((v - self.min.min(v)) as usize)
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("#{v}")),
            Look::Toggle => (if v > self.min { "On" } else { "Off" }).into(),
            Look::Number { shift, zero } => match zero {
                Some(z) if v == self.min => z.into(),
                _ => (v as i16 + shift).to_string(),
            },
        }
    }

    /// The value a double-click returns to, if the control has a natural one.
    pub fn rest(&self) -> Option<u8> {
        match self.look {
            Look::Bipolar(c) => Some(c),
            _ => None,
        }
    }
}

fn signed(d: i32) -> String {
    if d == 0 { "0".into() } else { format!("{d:+}") }
}

// ---- choice names -----------------------------------------------------------------

pub const SOURCES: &[&str] = &[
    "Direct", "ModWheel", "AftTouch", "ExprPED1", "BrthPED2", "Velocity", "Keyboard", "LFO1+", "LFO1±", "LFO2+", "LFO2±",
    "AmpEnv", "ModEnv1", "ModEnv2", "Animate1", "Animate2", "CV ±", "LFO3+", "LFO3±", "LFO4+", "LFO4±", "BndWhl+",
    "BndWhl−", "Noise",
];
pub const DESTINATIONS: &[&str] = &[
    "O123Ptch", "Osc1Ptch", "Osc2Ptch", "Osc3Ptch", "Osc1VSnc", "Osc2VSnc", "Osc3VSnc", "Osc1Shpe", "Osc2Shpe", "Osc3Shpe",
    "Osc1 Lev", "Osc2 Lev", "Osc3 Lev", "NoiseLev", "Ring Lev", "VcaLevel", "Filt Drv", "FiltDist", "FiltFreq", "Filt Res",
    "LFO1Rate", "LFO2Rate", "AmpEnv A", "AmpEnv D", "AmpEnv R", "ModEnv1A", "ModEnv1D", "ModEnv1R", "ModEnv2A", "ModEnv2D",
    "ModEnv2R", "FM O1>O2", "FM O2>O3", "FM O3>O1", "FM Ns>O1", "O3>FiltF", "Ns>FiltF", "Pan Posn", "O123Shpe", "AEnv Del",
    "AEnv Hld", "AEnv Sus", "MEnv1Del", "MEnv1Hld", "MEnv1Sus", "MEnv2Del", "MEnv2Hld", "MEnv2Sus",
];
const VOICE_MODES: &[&str] = &["Mono", "MonoLG", "Mono2", "Poly1", "Poly2"]; // Poly 1 = 3 is the Init value
const UNISON: &[&str] = &["Off", "2", "3", "4", "5"]; // GUESS past 2
const RANGES: &[&str] = &["16′", "8′", "4′", "2′"];
const OSC_WAVES: &[&str] = &["Sine", "Triangle", "Saw", "Square", "More"]; // GUESS
const SHAPE_SOURCES: &[&str] = &["Manual", "Env 1", "LFO 1"]; // GUESS
const SLOPES: &[&str] = &["12 dB", "24 dB"];
const FILTER_SHAPES: &[&str] = &["LP", "BP", "HP"];
const LFO_RANGES: &[&str] = &["Slow", "Fast", "Sync"]; // GUESS
const LFO_WAVES: &[&str] = &["Tri", "Sine", "Saw", "Square"]; // GUESS
const FADES: &[&str] = &["In", "Out", "Gate in", "Gate out"]; // GUESS (fade in/out, gated)
const ROUTINGS: &[&str] = &["Para", "D›R›C", "3", "4", "5", "6", "7"]; // 0 = parallel, 1 = D→R→C seen; the rest unnamed
const REVERBS: &[&str] = &["Small", "Med", "Large"]; // GUESS
const CHORUSES: &[&str] = &["Type 1", "Type 2", "Type 3"];
const CHORUS_MODES: &[&str] = &["Chorus", "Flanger"];
const DELAY_TYPES: &[&str] = &["Std", "XFeed"]; // 1 = crossfeed seen
const DELAY_OUTPUTS: &[&str] = &["Pre", "Post"]; // 1 = post-damp seen
const ARP_TYPES: &[&str] = &["Up", "Down", "Up-Down", "Up-Down 2", "Played", "Random", "Chord"]; // GUESS past Down
pub const CATEGORIES: &[&str] = &[
    "None", "Arp", "Bass", "Bell", "Classic", "Drum", "Keys", "Lead", "Motion", "Pad", "Poly", "SFX", "String", "User 1", "User 2",
]; // GUESS
pub const GENRES: &[&str] = &["None", "Classic", "D&B", "House", "Industrial", "Jazz", "R&B", "Rock", "Techno", "Dubstep"]; // GUESS

// ---- the table --------------------------------------------------------------------

struct Builder(Vec<Def>);

impl Builder {
    #[allow(clippy::too_many_arguments)]
    fn add(&mut self, key: &str, label: &str, offset: usize, wire: Wire, min: u8, max: u8, look: Look, menu: bool) {
        let pair = matches!(wire, Wire::Cc14(_)) || (wire == Wire::Patch && max > 127);
        self.0.push(Def { key: key.into(), label: label.into(), offset, pair, wire, min, max, look, menu });
    }
    fn knob(&mut self, key: &str, label: &str, offset: usize, wire: Wire) {
        let max = if matches!(wire, Wire::Cc14(_)) { 255 } else { 127 };
        self.add(key, label, offset, wire, 0, max, Look::Knob, false);
    }
    #[allow(clippy::too_many_arguments)]
    fn bipolar(&mut self, key: &str, label: &str, offset: usize, wire: Wire, min: u8, max: u8, centre: u8) {
        self.add(key, label, offset, wire, min, max, Look::Bipolar(centre), false);
    }
    fn choice(&mut self, key: &str, label: &str, offset: usize, wire: Wire, min: u8, names: &'static [&'static str]) {
        let max = min + names.len() as u8 - 1;
        self.add(key, label, offset, wire, min, max, Look::Choice(names), false);
    }
    fn toggle(&mut self, key: &str, label: &str, offset: usize, wire: Wire) {
        self.add(key, label, offset, wire, 0, 1, Look::Toggle, false);
    }
    #[allow(clippy::too_many_arguments)]
    fn number(&mut self, key: &str, label: &str, offset: usize, wire: Wire, min: u8, max: u8, shift: i16, zero: Option<&'static str>) {
        self.add(key, label, offset, wire, min, max, Look::Number { shift, zero }, false);
    }
    /// Marks the last `n` entries as menu-only on the Peak.
    fn menu(&mut self, n: usize) {
        let len = self.0.len();
        for d in &mut self.0[len - n..] {
            d.menu = true;
        }
    }
}

fn build() -> Vec<Def> {
    use Wire::*;
    let mut b = Builder(Vec::new());

    b.choice("patch.category", "Category", 32, Nrpn(0, 0), 0, CATEGORIES);
    b.choice("patch.genre", "Genre", 33, Nrpn(0, 1), 0, GENRES);

    // Voice
    b.choice("voice.mode", "Mode", 48, Nrpn(0, 2), 0, VOICE_MODES);
    b.choice("voice.unison", "Unison", 49, Nrpn(0, 3), 0, UNISON);
    b.knob("voice.detune", "Detune", 50, Nrpn(0, 4));
    b.knob("voice.spread", "Spread", 51, Nrpn(0, 5));
    b.menu(4);
    b.number("voice.spread_mode", "Spr mode", 157, Patch, 0, 3, 1, None);
    b.bipolar("voice.pan", "Pan", 156, Patch, 0, 127, 64);
    b.menu(2);
    b.number("voice.octave", "Octave", 52, Nrpn(0, 6), 61, 67, -64, None);
    b.knob("voice.glide", "Glide", 53, Cc(5));
    b.toggle("voice.glide_on", "Glide on", 55, Cc(35));
    b.number("voice.preglide", "Pre-glide", 54, Nrpn(0, 7), 52, 76, -64, None);
    b.menu(1);

    // Oscillator commons
    b.knob("osc.divergence", "Diverge", 57, Nrpn(0, 9));
    b.knob("osc.drift", "Drift", 58, Nrpn(0, 10));
    b.knob("noise.lpf", "Noise LP", 59, Nrpn(0, 11));
    b.knob("noise.hpf", "Noise HP", 60, Nrpn(0, 12));
    b.menu(4);

    // Oscillators: the same 19 bytes three times.
    let ccs = [[3u8, 14, 15, 9, 16, 12, 119, 33, 34], [37, 17, 18, 38, 19, 39, 40, 41, 42], [65, 20, 21, 43, 22, 71, 72, 73, 44]];
    for (i, cc) in ccs.iter().enumerate() {
        let n = i + 1;
        let o = [62, 83, 104][i];
        let nrpn = [14u8, 23, 32][i];
        let k = |s: &str| format!("osc{n}.{s}");
        b.choice(&k("wave"), "Wave", o + 8, Nrpn(0, nrpn), 0, OSC_WAVES);
        b.choice(&k("range"), "Range", o, Cc(cc[0]), 63, RANGES);
        b.number(&k("table"), "Table", o + 9, Nrpn(0, nrpn + 1), 4, 63, -3, None);
        b.choice(&k("shape_src"), "Shape src", o + 10, Nrpn(0, nrpn + 2), 0, SHAPE_SOURCES);
        b.menu(2);
        b.bipolar(&k("coarse"), "Coarse", o + 1, Cc14(cc[1]), 0, 255, 128);
        b.bipolar(&k("fine"), "Fine", o + 3, Cc14(cc[2]), 28, 228, 128);
        b.bipolar(&k("shape"), "Shape", o + 11, Cc(cc[5]), 0, 127, 64);
        b.knob(&k("vsync"), "Vsync", o + 14, Cc(cc[8]));
        b.bipolar(&k("env1_shape"), "Env1›Shp", o + 12, Cc(cc[6]), 0, 127, 64);
        b.bipolar(&k("lfo1_shape"), "LFO1›Shp", o + 13, Cc(cc[7]), 0, 127, 64);
        b.bipolar(&k("env2_pitch"), "Env2›Ptch", o + 5, Cc(cc[3]), 1, 127, 64);
        b.bipolar(&k("lfo2_pitch"), "LFO2›Ptch", o + 6, Cc14(cc[4]), 1, 255, 128);
        b.knob(&k("density"), "Density", o + 15, Nrpn(0, nrpn + 3));
        b.knob(&k("density_detune"), "Dens det", o + 16, Nrpn(0, nrpn + 4));
        b.number(&k("fixed"), "Fixed", o + 17, Nrpn(0, nrpn + 5), 0, 88, 0, Some("Off"));
        b.number(&k("bend"), "Bend", o + 18, Nrpn(0, nrpn + 6), 40, 88, -64, None);
        b.menu(4);
    }

    // Mixer
    b.knob("mix.osc1", "Osc 1", 125, Cc14(23));
    b.knob("mix.osc2", "Osc 2", 127, Cc14(24));
    b.knob("mix.osc3", "Osc 3", 129, Cc14(25));
    b.knob("mix.ring", "Ring 1·2", 131, Cc14(26));
    b.knob("mix.noise", "Noise", 133, Cc14(27));
    b.knob("mix.vca", "VCA gain", 136, Nrpn(0, 42));
    b.knob("mix.patch", "Patch lvl", 135, Nrpn(0, 41));
    b.menu(2);

    // Filter (byte 150, the panel's envelope-amount selector, is UI state)
    b.knob("filter.freq", "Frequency", 145, Cc14(29));
    b.knob("filter.res", "Resonance", 144, Cc(79));
    b.choice("filter.shape", "Shape", 142, Nrpn(0, 46), 0, FILTER_SHAPES);
    b.knob("filter.overdrive", "Overdrive", 139, Cc(80));
    b.knob("filter.postdrive", "Post drive", 140, Cc(36));
    b.choice("filter.slope", "Slope", 141, Nrpn(0, 45), 0, SLOPES);
    b.bipolar("filter.env1", "Env1›Filt", 152, Cc(78), 1, 127, 64);
    b.bipolar("filter.amp", "Amp›Filt", 151, Cc(77), 1, 127, 64);
    b.knob("filter.keytrack", "Key track", 143, Cc(75));
    b.bipolar("filter.lfo1", "LFO1›Filt", 147, Cc14(28), 1, 255, 128);
    b.knob("filter.osc3", "Osc3›Filt", 149, Cc(76));
    b.knob("filter.divergence", "Diverge", 153, Nrpn(0, 48));
    b.menu(1);

    // Envelopes (168, the panel's Mod Env selector, is UI state)
    let envs = [("amp", 160, [86u8, 87, 88, 89], 55u8, [166usize, 167, 392]), ("env1", 169, [90, 91, 92, 93], 60, [175, 176, 393]), ("env2", 177, [94, 95, 117, 103], 64, [183, 184, 394])];
    for (name, o, cc, vel, [hold, repeats, delay]) in envs {
        let k = |s: &str| format!("{name}.{s}");
        b.knob(&k("delay"), "Delay", delay, Patch);
        b.menu(1);
        b.knob(&k("attack"), "Attack", o, Cc(cc[0]));
        b.knob(&k("hold"), "Hold", hold, Patch);
        b.menu(1);
        b.knob(&k("decay"), "Decay", o + 1, Cc(cc[1]));
        b.knob(&k("sustain"), "Sustain", o + 2, Cc(cc[2]));
        b.knob(&k("release"), "Release", o + 3, Cc(cc[3]));
        b.bipolar(&k("velocity"), "Velocity", o + 4, Nrpn(0, vel), 0, 127, 64);
        b.toggle(&k("mono_trig"), "Mono", o + 5, Nrpn(0, vel + 1));
        b.number(&k("repeats"), "Repeats", repeats, Patch, 0, 127, 0, Some("Off"));
        b.menu(3);
    }

    // LFO 1 and 2
    for (n, o, rate_cc, range, sync_cc, fade_cc, nrpn) in [(1, 185, 30u8, Nrpn(0, 68), 81u8, 82u8, 69u8), (2, 199, 31, Cc(83), 84, 85, 78)] {
        let k = |s: &str| format!("lfo{n}.{s}");
        b.choice(&k("wave"), "Wave", o + 4, Nrpn(0, nrpn), 0, LFO_WAVES);
        b.choice(&k("range"), "Range", o, range, 0, LFO_RANGES);
        b.knob(&k("rate"), "Rate", o + 1, Cc14(rate_cc));
        b.number(&k("sync"), "Sync rt", o + 3, Cc(sync_cc), 0, 34, 1, None);
        b.number(&k("phase"), "Phase", o + 5, Nrpn(0, nrpn + 1), 0, 120, 0, None);
        b.knob(&k("slew"), "Slew", o + 6, Nrpn(0, nrpn + 2));
        b.menu(2);
        b.knob(&k("fade"), "Fade", o + 7, Cc(fade_cc));
        b.choice(&k("fade_mode"), "Fade md", o + 8, Nrpn(0, nrpn + 3), 0, FADES);
        b.toggle(&k("fade_sync"), "F sync", o + 9, Patch);
        b.toggle(&k("mono_trig"), "Mono", o + 10, Patch);
        b.toggle(&k("one_shot"), "1-shot", o + 11, Nrpn(0, nrpn + 6));
        b.toggle(&k("common"), "Common", o + 12, Nrpn(0, nrpn + 7));
        b.menu(5);
    }

    // LFO 3 and 4: menu-only, no known messages.
    for (n, o, o2) in [(3, 362, 400), (4, 365, 403)] {
        let k = |s: &str| format!("lfo{n}.{s}");
        b.choice(&k("wave"), "Wave", o, Patch, 0, LFO_WAVES);
        b.toggle(&k("sync_on"), "Sync", o + 2, Patch);
        b.knob(&k("rate"), "Rate", o + 1, Patch);
        b.number(&k("phase"), "Phase", o2, Patch, 0, 120, 0, None);
        b.knob(&k("slew"), "Slew", o2 + 1, Patch);
        b.knob(&k("fade"), "Fade", o2 + 2, Patch);
        b.menu(6);
    }

    // Effects
    b.choice("fx.routing", "Routing", 216, Nrpn(0, 89), 0, ROUTINGS);
    b.toggle("fx.bypass", "Bypass", 215, Nrpn(0, 88));
    b.knob("fx.dry", "Dry", 137, Nrpn(0, 43));
    b.knob("fx.wet", "Wet", 138, Nrpn(0, 44));
    b.menu(4);
    b.knob("fx.distortion", "Dist", 213, Cc(104));

    b.choice("chorus.type", "Type", 244, Nrpn(0, 111), 0, CHORUSES);
    b.choice("chorus.mode", "Mode", 250, Patch, 0, CHORUS_MODES);
    b.menu(2);
    b.knob("chorus.level", "Level", 243, Cc(105));
    b.knob("chorus.rate", "Rate", 245, Cc(118));
    b.knob("chorus.depth", "Depth", 246, Nrpn(0, 112));
    b.menu(1);
    b.bipolar("chorus.feedback", "Feedback", 247, Cc(107), 0, 127, 64);
    b.knob("chorus.lp", "LP", 248, Nrpn(0, 113));
    b.knob("chorus.hp", "HP", 249, Nrpn(0, 114));
    b.menu(2);

    b.toggle("delay.sync_on", "Sync", 222, Nrpn(0, 93));
    b.number("delay.sync", "Division", 223, Nrpn(0, 94), 0, 18, 1, None);
    b.choice("delay.type", "Type", 406, Patch, 0, DELAY_TYPES);
    b.menu(3);
    b.knob("delay.level", "Level", 218, Cc(108));
    b.knob("delay.time", "Time", 219, Cc(109));
    b.knob("delay.feedback", "Fdbk", 224, Cc(110));
    b.knob("delay.width", "Width", 221, Nrpn(0, 92));
    b.knob("delay.lp", "LP damp", 225, Nrpn(0, 95));
    b.knob("delay.hp", "HP damp", 226, Nrpn(0, 96));
    b.knob("delay.slew", "Slew", 227, Nrpn(0, 97));
    b.number("delay.ratio", "L/R", 220, Patch, 0, 15, 1, None);
    b.number("delay.time_mode", "T mode", 228, Patch, 0, 3, 1, None);
    b.choice("delay.output", "Output", 407, Patch, 0, DELAY_OUTPUTS);
    b.menu(7);

    b.choice("reverb.type", "Type", 232, Nrpn(0, 101), 0, REVERBS);
    b.menu(1);
    b.knob("reverb.level", "Level", 231, Cc(112));
    b.knob("reverb.time", "Time", 233, Cc(113));
    b.knob("reverb.size", "Size", 236, Nrpn(0, 104));
    b.knob("reverb.predelay", "Pre-dly", 241, Nrpn(0, 109));
    b.knob("reverb.mod", "Mod", 237, Nrpn(0, 105));
    b.knob("reverb.mod_rate", "Mod rate", 238, Nrpn(0, 106));
    b.knob("reverb.lp_damp", "LP damp", 234, Nrpn(0, 102));
    b.knob("reverb.hp_damp", "HP damp", 235, Nrpn(0, 103));
    b.knob("reverb.lp", "LP", 239, Nrpn(0, 107));
    b.knob("reverb.hp", "HP", 240, Nrpn(0, 108));
    b.menu(8);

    // Arp and clock
    b.toggle("arp.on", "Arp on", 259, Nrpn(0, 121));
    b.choice("arp.type", "Type", 254, Nrpn(0, 117), 0, ARP_TYPES);
    b.number("arp.rhythm", "Rhythm", 255, Nrpn(0, 118), 0, 32, 1, None);
    b.number("arp.octaves", "Octaves", 256, Nrpn(0, 119), 0, 5, 1, None);
    b.knob("arp.gate", "Gate", 257, Cc(116));
    b.number("arp.swing", "Swing", 258, Nrpn(0, 120), 20, 80, 0, None);
    b.number("arp.chance", "Chance", 395, Patch, 0, 100, 0, None);
    b.number("arp.sync", "Sync rate", 253, Nrpn(0, 116), 0, 18, 1, None);
    b.toggle("arp.latch", "Latch", 260, Nrpn(0, 122));
    b.toggle("arp.key_sync", "Key sync", 261, Nrpn(0, 123));
    b.number("clock.bpm", "Tempo", 251, Patch, 40, 240, 0, None);
    b.menu(10);
    // Which envelopes the Animate buttons speed up (attack, release); the values' meanings are unknown.
    b.number("animate1.attack", "A1 attack", 396, Patch, 0, 7, 0, Some("Off"));
    b.number("animate1.release", "A1 release", 397, Patch, 0, 7, 0, Some("Off"));
    b.number("animate2.attack", "A2 attack", 398, Patch, 0, 7, 0, Some("Off"));
    b.number("animate2.release", "A2 release", 399, Patch, 0, 7, 0, Some("Off"));
    b.menu(4);

    // Mod matrix: 16 slots of four bytes, slot n's NRPNs at MSB n.
    for slot in 1..=16u8 {
        let o = 266 + 4 * (slot as usize - 1);
        let k = |s: &str| format!("mod{slot}.{s}");
        b.choice(&k("src_a"), "Source A", o, Nrpn(slot, 0), 0, SOURCES);
        b.choice(&k("src_b"), "Source B", o + 1, Nrpn(slot, 1), 0, SOURCES);
        b.bipolar(&k("depth"), "Depth", o + 2, Nrpn(slot, 2), 0, 127, 64);
        b.choice(&k("dest"), "Destination", o + 3, Nrpn(slot, 3), 0, DESTINATIONS);
        b.menu(4);
    }
    // FX matrix: 4 slots after it, same layout, no known messages or names.
    for slot in 1..=4usize {
        let o = 330 + 4 * (slot - 1);
        let k = |s: &str| format!("fxmod{slot}.{s}");
        b.number(&k("src_a"), "Source A", o, Patch, 0, 23, 0, Some("—"));
        b.number(&k("src_b"), "Source B", o + 1, Patch, 0, 23, 0, Some("—"));
        b.bipolar(&k("depth"), "Depth", o + 2, Patch, 0, 127, 64);
        b.number(&k("dest"), "Destination", o + 3, Patch, 0, 31, 0, Some("—"));
        b.menu(4);
    }
    b.0
}

pub struct Table {
    pub defs: Vec<Def>,
    by_key: HashMap<String, usize>,
}

impl Table {
    pub fn id(&self, key: &str) -> usize {
        *self.by_key.get(key).unwrap_or_else(|| panic!("no Peak setting called {key}"))
    }
}

pub fn table() -> &'static Table {
    static TABLE: OnceLock<Table> = OnceLock::new();
    TABLE.get_or_init(|| {
        let defs = build();
        let by_key = defs.iter().enumerate().map(|(i, d)| (d.key.clone(), i)).collect();
        Table { defs, by_key }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::patch::{DATA_END, NAME};

    #[test]
    fn keys_are_unique_and_bytes_dont_overlap() {
        let t = table();
        assert_eq!(t.by_key.len(), t.defs.len());
        let mut owner: Vec<Option<usize>> = vec![None; 527];
        for (i, d) in t.defs.iter().enumerate() {
            let width = if d.pair { 2 } else { 1 };
            for o in d.offset..d.offset + width {
                assert!(o >= NAME.end && o < DATA_END, "{} at {o} is outside the data", d.key);
                if let Some(j) = owner[o] {
                    panic!("{} and {} both claim byte {o}", t.defs[j].key, d.key);
                }
                owner[o] = Some(i);
            }
        }
    }

    #[test]
    fn ranges_hold_their_choices() {
        for d in &table().defs {
            assert!(d.min <= d.max, "{}", d.key);
            if let Look::Choice(names) = d.look {
                assert_eq!(names.len(), (d.max - d.min) as usize + 1, "{}", d.key);
            }
            if let Look::Bipolar(c) = d.look {
                assert!(c > d.min && c < d.max, "{}", d.key);
            }
            if !d.pair {
                assert!(d.max <= 127, "{} doesn't fit one byte", d.key);
            }
        }
    }

    #[test]
    fn matches_the_mapped_offsets() {
        let t = table();
        let at = |k: &str| t.defs[t.id(k)].offset;
        assert_eq!(at("osc1.coarse"), 63);
        assert_eq!(at("osc3.bend"), 122);
        assert_eq!(at("filter.freq"), 145);
        assert_eq!(at("env2.release"), 180);
        assert_eq!(at("lfo2.common"), 211);
        assert_eq!(at("reverb.predelay"), 241);
        assert_eq!(at("mod16.dest"), 329);
        assert_eq!(at("clock.bpm"), 251);
        assert!(t.defs[t.id("clock.bpm")].pair);
    }

    #[test]
    fn text() {
        let t = table();
        let d = |k: &str| &t.defs[t.id(k)];
        assert_eq!(d("osc1.coarse").text(128), "0");
        assert_eq!(d("osc1.coarse").text(203), "+75");
        assert_eq!(d("voice.octave").text(61), "-3");
        assert_eq!(d("osc1.fixed").text(0), "Off");
        assert_eq!(d("voice.mode").text(3), "Poly1");
        assert_eq!(d("osc1.range").text(64), "8′");
        assert_eq!(d("mod1.dest").text(18), "FiltFreq");
    }
}
