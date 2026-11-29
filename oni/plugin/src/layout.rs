//! Every Mask1EX setting Oni knows: where it lives in the voice, how a change travels to the
//! synth, and how the panel shows it.
//!
//! Fields, CC numbers and value conventions follow GEOMASK (geosynths.uk/mask1) and Kodamo's
//! manual. Most settings are stored in fewer steps than a CC's 0-127, so a value is sent as
//! the middle of its CC bucket, which lands on the right step whichever way the firmware rounds.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::voice::Field;

/// How a change reaches the Mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wire {
    /// The value itself.
    Raw(u8),
    /// Value + 64.
    Centre(u8),
    /// One of `steps` equal buckets across 0-127.
    Buckets(u8, u16),
    /// 0 or 127.
    Switch(u8),
    /// An oscillator mask: one CC per quarter of 0-511.
    Mask([u8; 4]),
    /// Arp tempo, stored as bpm / 2: CC 89 up to 274 bpm, CC 75 above.
    Tempo,
    /// No message: it reaches the Mask only when the whole voice is sent.
    Stored,
}

const CC_TEMPO_LOW: u8 = 89;
const CC_TEMPO_HIGH: u8 = 75;
/// Stored tempo values (bpm / 2) that CC 89 covers: 20 to 274 bpm.
const TEMPO_LOW: std::ops::RangeInclusive<i16> = 10..=137;

/// The CC for one change, if the setting has one.
pub fn message(wire: Wire, value: i16, channel: u8) -> Option<[u8; 3]> {
    let cc = |number: u8, v: i16| Some([0xB0 | (channel & 0x0F), number, v.clamp(0, 127) as u8]);
    match wire {
        Wire::Raw(n) => cc(n, value),
        Wire::Centre(n) => cc(n, value + 64),
        Wire::Buckets(n, steps) => cc(n, ((2 * value as i32 + 1) * 64 / steps as i32) as i16),
        Wire::Switch(n) => cc(n, if value > 0 { 127 } else { 0 }),
        Wire::Mask(quarters) => cc(quarters[(value >> 7).clamp(0, 3) as usize], value & 0x7F),
        Wire::Tempo if TEMPO_LOW.contains(&value) => cc(CC_TEMPO_LOW, value - TEMPO_LOW.start()),
        Wire::Tempo => cc(CC_TEMPO_HIGH, value - TEMPO_LOW.end() - 1),
        Wire::Stored => None,
    }
}

/// How a number is written on the panel.
#[derive(Clone, Copy, Debug)]
pub enum Format {
    Plain,
    Signed,
    /// Value + 1 (the Mask counts LFO speeds from 1).
    OneBased,
    /// Steps of 5 %.
    Percent5,
    /// Stored as bpm / 2.
    Bpm,
    /// Sixteen numbered variants per family.
    Families(&'static [&'static str]),
    /// A layer's other voice: P000-P376 or U000-U199.
    Linked,
}

/// How the panel draws a setting.
#[derive(Clone, Copy, Debug)]
pub enum Look {
    Knob,
    /// A knob whose rest position is zero.
    Bipolar,
    Choice(&'static [&'static str]),
    Toggle,
    Number,
}

#[derive(Clone, Debug)]
pub struct Def {
    pub key: String,
    pub label: &'static str,
    pub field: Field,
    pub wire: Wire,
    pub min: i16,
    pub max: i16,
    pub look: Look,
    pub format: Format,
}

impl Def {
    pub fn clamp(&self, v: i32) -> i16 {
        v.clamp(self.min as i32, self.max as i32) as i16
    }

    pub fn span(&self) -> f32 {
        (self.max - self.min).max(1) as f32
    }

    /// Where `v` sits in the range, 0..1.
    pub fn fraction(&self, v: i16) -> f32 {
        (v.clamp(self.min, self.max) - self.min) as f32 / self.span()
    }

    /// Stored with the voice only: no CC, so it needs Send.
    pub fn stored(&self) -> bool {
        self.wire == Wire::Stored
    }

    pub fn text(&self, v: i16) -> String {
        match (self.look, self.format) {
            (Look::Choice(names), _) => names.get(v.max(0) as usize).map(|s| s.to_string()).unwrap_or_else(|| format!("#{v}")),
            (Look::Toggle, _) => (if v > 0 { "On" } else { "Off" }).into(),
            (_, Format::Plain) => v.to_string(),
            (_, Format::Signed) => signed(v),
            (_, Format::OneBased) => (v + 1).to_string(),
            (_, Format::Percent5) => format!("{}%", v * 5),
            (_, Format::Bpm) => (v * 2).to_string(),
            (_, Format::Families(names)) => format!("{} {}", names.get((v / VARIANTS) as usize).copied().unwrap_or("?"), v % VARIANTS + 1),
            (_, Format::Linked) if v < 0 => format!("U{:03}", -(v + 1)),
            (_, Format::Linked) => format!("P{v:03}"),
        }
    }

    /// The value a double-click returns to, if the control has a natural one.
    pub fn rest(&self) -> Option<i16> {
        matches!(self.look, Look::Bipolar).then_some(0)
    }
}

fn signed(v: i16) -> String {
    if v == 0 { "0".into() } else { format!("{v:+}") }
}

// ---- choice names -----------------------------------------------------------------

pub const VARIANTS: i16 = 16;
pub const PLAY_MODES: &[&str] = &["Poly", "Mono", "Slur", "Mono porta", "Para", "Moly", "Para slur", "Mono retrig", "Poly retrig"];
pub const FILTER_MODES: &[&str] = &["LP", "HP", "BP", "Notch"];
pub const EXTRAS: &[&str] = &["12 dB", "24 dB", "LP1", "LP2", "LP3", "LP4", "LP5", "LP6", "LP7", "HP1", "HP2", "HP3", "HP4", "HP5", "HP6", "HP7"];
pub const LOOPS: &[&str] = &["Off", "On", "BiDi"];
pub const LFO_WAVES: &[&str] = &["Sin", "Sqr", "Up", "Down", "Saws", "Step", "HSin", "Rand"];
pub const LFO_DESTS: &[&str] = &[
    "Freq", "Vol", "Filt", "Mask", "Pan", "O1 Freq", "O1 Vol", "O1 Mask", "O2 Freq", "O2 Vol", "O2 Mask", "N Freq", "N Vol",
    "FX1 Typ", "FX2 Typ", "FX2 Bal",
];
pub const WHEEL_DESTS: &[&str] = &[
    "Flt", "LFO1 Amt", "LFO1 Spd", "LFO2 Amt", "LFO2 Spd", "Vol", "Mask", "Freq", "O1 Vol", "O1 Mask", "O2 Vol", "O2 Mask",
    "N Freq", "N Vol", "FX1 Bal", "FX2 Bal",
];
pub const VELOCITY_DESTS: &[&str] = &["Flt", "F EG", "Vol", "Mask", "P EG", "Atk"];
pub const ARPS: &[&str] = &[
    "None", "1Oct", "Dbl", "2Oct", "Alt", "3Oct", "Pong", "Pon2", "Pon3", "Rnd", "Rnd2", "Rnd3", "Min", "Maj", "Sus2", "Sus4",
    "7th", "Min2", "Maj2", "Su22", "Su42", "7th2", "1O", "2O", "3O", "5th", "5th2",
];
pub const LAYER_MODES: &[&str] = &["Off", "Layer", "Split"];
pub const FX1_FAMILIES: &[&str] = &["Chorus", "Distortion", "Bitcrush", "Ring mod"];
pub const FX2_FAMILIES: &[&str] = &["Delay", "Reverb", "Distortion"];
const FACTORY_VOICES: i16 = 377;
const USER_VOICES: i16 = crate::voice::USER_VOICES as i16;

// ---- the table --------------------------------------------------------------------

fn bits(offset: usize, shift: u8, width: u8) -> Field {
    Field::Bits { offset, shift, width }
}
fn low(offset: usize) -> Field {
    bits(offset, 0, 4)
}
fn high(offset: usize) -> Field {
    bits(offset, 4, 4)
}

struct Builder(Vec<Def>);

impl Builder {
    #[allow(clippy::too_many_arguments)]
    fn add(&mut self, key: &str, label: &'static str, field: Field, wire: Wire, min: i16, max: i16, look: Look, format: Format) {
        self.0.push(Def { key: key.into(), label, field, wire, min, max, look, format });
    }
    /// A knob over 0..=max, sent as one of max + 1 buckets.
    fn stepped(&mut self, key: &str, label: &'static str, field: Field, cc: u8, max: i16) {
        self.add(key, label, field, Wire::Buckets(cc, max as u16 + 1), 0, max, Look::Knob, Format::Plain);
    }
    /// A knob centred on zero, sent as value + 64.
    fn centred(&mut self, key: &str, label: &'static str, field: Field, cc: u8, reach: i16) {
        self.add(key, label, field, Wire::Centre(cc), -reach, reach, Look::Bipolar, Format::Signed);
    }
    /// A named choice; the firmware splits the CC into `steps` buckets (sometimes more than there are names).
    fn choice(&mut self, key: &str, label: &'static str, field: Field, cc: u8, steps: u16, names: &'static [&'static str]) {
        self.add(key, label, field, Wire::Buckets(cc, steps), 0, names.len() as i16 - 1, Look::Choice(names), Format::Plain);
    }
    fn toggle(&mut self, key: &str, label: &'static str, field: Field, cc: u8) {
        self.add(key, label, field, Wire::Switch(cc), 0, 1, Look::Toggle, Format::Plain);
    }
    fn percent(&mut self, key: &str, label: &'static str, offset: usize, cc: u8) {
        self.add(key, label, bits(offset, 0, 5), Wire::Buckets(cc, 21), 0, 20, Look::Knob, Format::Percent5);
    }

    /// Attack, decay, sustain, release, level and loop: three bytes from `base`.
    fn envelope(&mut self, prefix: &str, base: usize, n: u8) {
        let key = |s: &str| format!("{prefix}.{s}");
        self.stepped(&key("attack"), "Attack", low(base), 103 + n, 15);
        self.stepped(&key("decay"), "Decay", high(base), 107 + n, 15);
        self.stepped(&key("sustain"), "Sustain", low(base + 1), 111 + n, 15);
        self.stepped(&key("release"), "Release", high(base + 1), 115 + n, 15);
        if prefix == "filter" {
            self.add(&key("level"), "Env amt", Field::Signed7(base + 2), Wire::Centre(25 + n), -20, 63, Look::Bipolar, Format::Signed);
        } else {
            self.stepped(&key("level"), "Level", bits(base + 2, 0, 7), 25 + n, 63);
        }
        self.toggle(&key("loop"), "Loop", bits(base + 2, 7, 1), 58 + n);
    }

    /// Mask, pitch and mask envelope: five bytes from `base`; `n` is 0 or 1.
    fn oscillator(&mut self, n: u8, base: usize) {
        let key = |s: &str| format!("osc{}.{s}", n + 1);
        let quarters = [23 + n, 94 + n, 46 + n, 48 + n];
        self.add(&key("mask"), "Mask", Field::Mask(base), Wire::Mask(quarters), 0, 511, Look::Number, Format::Plain);
        self.centred(&key("semi"), "Semi", Field::Signed(base + 1), 29 + n, 60);
        self.centred(&key("tune"), "Fine", Field::Signed(base + 2), 14 + n, 40);
        self.centred(&key("mask_start"), "M start", Field::Signed(base + 3), 52 + n, 40);
        self.stepped(&key("mask_speed"), "M speed", bits(base + 4, 0, 6), 54 + n, 40);
        self.choice(&key("mask_loop"), "M loop", bits(61, 4 + 2 * n, 2), 56 + n, 4, LOOPS);
    }

    /// Speed and wave, amount and destination, delay and decay: three bytes from `base`.
    fn lfo(&mut self, n: u8, base: usize) {
        let key = |s: &str| format!("lfo{}.{s}", n + 1);
        self.add(&key("speed"), "Speed", low(base), Wire::Buckets(87 + n, 16), 0, 15, Look::Number, Format::OneBased);
        self.choice(&key("wave"), "Wave", high(base), 35 + n, 8, LFO_WAVES);
        self.stepped(&key("amount"), "Amount", low(base + 1), 85 + n, 15);
        self.choice(&key("dest"), "Dest", high(base + 1), 33 + n, 16, LFO_DESTS);
        self.add(&key("delay"), "Delay", low(base + 2), Wire::Buckets(37 + n, 16), 0, 15, Look::Number, Format::Plain);
        self.add(&key("decay"), "Decay", high(base + 2), Wire::Buckets(39 + n, 16), 0, 15, Look::Number, Format::Plain);
    }

    /// A destination and an amount sharing one byte. GEOMASK lists CCs for these, but on
    /// Jeremy's Mask they only take effect once the voice is sent, so they travel with it.
    fn route(&mut self, prefix: &str, offset: usize, names: &'static [&'static str]) {
        let last = names.len() as i16 - 1;
        self.add(&format!("{prefix}.dest"), "Dest", low(offset), Wire::Stored, 0, last, Look::Choice(names), Format::Plain);
        self.add(&format!("{prefix}.amount"), "Amount", high(offset), Wire::Stored, 0, 15, Look::Knob, Format::Plain);
    }

    fn effect(&mut self, n: u8, base: usize, families: &'static [&'static str]) {
        let key = |s: &str| format!("fx{}.{s}", n + 1);
        let last = families.len() as i16 * VARIANTS - 1;
        self.percent(&key("mix"), "Mix", base, 90 + n);
        self.add(&key("type"), "Type", bits(base + 1, 0, 6), Wire::Buckets(92 + n, 64), 0, last, Look::Number, Format::Families(families));
    }

    fn stored(&mut self, key: &str, label: &'static str, field: Field, min: i16, max: i16, format: Format) {
        self.add(key, label, field, Wire::Stored, min, max, Look::Number, format);
    }
}

fn build() -> Vec<Def> {
    let mut b = Builder(Vec::new());

    b.stepped("voice.volume", "Volume", bits(44, 0, 5), 7, 31);
    b.centred("voice.transpose", "Transpose", Field::Signed(43), 9, 36);
    b.add("voice.porta", "Porta", Field::Reversed { offset: 51, shift: 0, width: 4, top: 15 }, Wire::Buckets(84, 14), 0, 13, Look::Knob, Format::Plain);
    b.stepped("voice.spread", "Spread", high(51), 3, 15);
    b.stepped("voice.rate", "Env rate", low(63), 45, 15);
    b.choice("voice.mode", "Play mode", low(61), 44, 16, PLAY_MODES);

    b.oscillator(0, 23);
    b.oscillator(1, 28);
    b.envelope("osc1", 11, 0);
    b.envelope("osc2", 14, 1);
    b.envelope("filter", 17, 2);
    b.envelope("noise", 20, 3);

    b.add("noise.freq", "Freq", Field::Reversed { offset: 42, shift: 0, width: 7, top: 128 }, Wire::Raw(31), 1, 127, Look::Knob, Format::Plain);
    b.percent("noise.track", "Track", 45, 50);

    b.centred("pitch.start", "Start", Field::Signed(39), 41, 60);
    b.stepped("pitch.speed", "Speed", bits(40, 0, 8), 42, 40);
    b.centred("pitch.end", "End", Field::Signed(52), 43, 60);

    b.choice("filter.mode", "Mode", bits(0, 0, 2), 22, 4, FILTER_MODES);
    b.add("filter.cutoff", "Cutoff", bits(9, 0, 7), Wire::Raw(20), 0, 127, Look::Knob, Format::Plain);
    b.stepped("filter.reso", "Reso", bits(10, 0, 5), 21, 30);
    b.percent("filter.track", "Track", 57, 19);
    b.choice("filter.extra", "Second", high(63), 51, 16, EXTRAS);

    b.lfo(0, 33);
    b.lfo(1, 36);
    b.route("velocity", 62, VELOCITY_DESTS);
    b.route("wheel", 56, WHEEL_DESTS);
    b.route("touch", 55, WHEEL_DESTS);

    b.effect(0, 46, FX1_FAMILIES);
    b.effect(1, 48, FX2_FAMILIES);

    b.choice("arp.type", "Pattern", bits(50, 0, 5), 119, 27, ARPS);
    b.add("arp.tempo", "Tempo", bits(41, 0, 8), Wire::Tempo, 10, 200, Look::Number, Format::Bpm);
    b.toggle("arp.hold", "Hold", bits(44, 5, 1), 76);
    b.toggle("arp.retrig", "Retrig", bits(44, 6, 1), 77);

    b.add("layer.mode", "Mode", bits(50, 6, 2), Wire::Stored, 0, 2, Look::Choice(LAYER_MODES), Format::Plain);
    b.stored("layer.voice", "Other voice", Field::Linked(53), -USER_VOICES, FACTORY_VOICES - 1, Format::Linked);
    b.stored("layer.semi", "Semi", Field::Signed(58), -32, 32, Format::Signed);
    b.stored("layer.tune", "Tune", Field::Signed(59), -50, 50, Format::Signed);
    b.stored("layer.balance", "Balance", Field::Biased { offset: 60, shift: 4, bias: 6 }, -6, 6, Format::Signed);
    b.stored("layer.pan", "Pan", Field::Biased { offset: 60, shift: 0, bias: 7 }, -7, 7, Format::Signed);
    b.0
}

pub struct Table {
    pub defs: Vec<Def>,
    by_key: HashMap<String, usize>,
}

impl Table {
    pub fn id(&self, key: &str) -> usize {
        *self.by_key.get(key).unwrap_or_else(|| panic!("no setting called {key}"))
    }

    pub fn def(&self, key: &str) -> &Def {
        &self.defs[self.id(key)]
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
    use crate::voice::Voice;

    #[test]
    fn reads_the_init_voice() {
        let (t, v) = (table(), Voice::default());
        let get = |k: &str| v.get(t.def(k).field);
        assert_eq!(get("osc1.mask"), 7);
        assert_eq!(get("osc1.semi"), -24);
        assert_eq!(get("osc1.decay"), 6);
        assert_eq!(get("osc1.sustain"), 15);
        assert_eq!(get("osc1.level"), 20);
        assert_eq!(get("filter.cutoff"), 127);
        assert_eq!(get("noise.freq"), 127);
        assert_eq!(get("arp.tempo"), 60);
        assert_eq!(get("arp.retrig"), 1);
        assert_eq!(get("wheel.dest"), 1);
        assert_eq!(get("wheel.amount"), 5);
        assert_eq!(get("lfo1.speed"), 10);
        assert_eq!(get("layer.pan"), 0);
    }

    #[test]
    fn every_setting_round_trips_without_touching_another() {
        let t = table();
        for (i, d) in t.defs.iter().enumerate() {
            for value in [d.min, (d.min + d.max) / 2, d.max] {
                let mut v = Voice::default();
                v.set(d.field, value);
                assert_eq!(v.get(d.field), value, "{}", d.key);
                for (j, other) in t.defs.iter().enumerate().filter(|(j, _)| *j != i) {
                    assert_eq!(v.get(other.field), Voice::default().get(other.field), "{} changed {} (#{j})", d.key, other.key);
                }
            }
        }
    }

    #[test]
    fn keys_are_unique_and_ranges_sane() {
        let t = table();
        assert_eq!(t.by_key.len(), t.defs.len());
        for d in &t.defs {
            assert!(d.min < d.max, "{}", d.key);
            if let Look::Bipolar = d.look {
                assert!(d.min < 0 && d.max > 0, "{}", d.key);
            }
            if let Wire::Buckets(_, steps) = d.wire {
                assert!(steps as i16 > d.max, "{} has more values than buckets", d.key);
            }
        }
    }

    #[test]
    fn values_travel_as_geomask_and_the_manual_say() {
        let t = table();
        let cc = |k: &str, v: i16| message(t.def(k).wire, v, 0).map(|m| (m[1], m[2]));
        assert_eq!(cc("filter.cutoff", 71), Some((20, 71)));
        assert_eq!(cc("osc1.semi", -12), Some((29, 52)));
        assert_eq!(cc("osc2.mask", 137), Some((95, 9)), "second quarter");
        assert_eq!(cc("osc1.mask", 511), Some((48, 127)));
        assert_eq!(cc("filter.mode", 1), Some((22, 48)), "inside GEOMASK's 42 bucket (32-63)");
        assert_eq!(cc("voice.mode", 2), Some((44, 20)), "GEOMASK sends 16");
        assert_eq!(cc("osc1.attack", 15), Some((103, 124)));
        assert_eq!(cc("noise.loop", 1), Some((61, 127)));
        assert_eq!(cc("arp.tempo", 60), Some((89, 50)), "120 bpm");
        assert_eq!(cc("arp.tempo", 150), Some((75, 12)), "300 bpm");
        assert_eq!(cc("fx2.type", 18), Some((93, 37)), "Reverb 3");
        assert_eq!(cc("layer.semi", 12), None);
        assert_eq!(cc("velocity.amount", 9), None, "routes travel with the voice");
        assert_eq!(message(Wire::Raw(20), 5, 3), Some([0xB3, 20, 5]));
    }

    #[test]
    fn every_bucket_value_lands_in_its_own_bucket() {
        for d in &table().defs {
            if let Wire::Buckets(_, steps) = d.wire {
                for v in d.min..=d.max {
                    let sent = message(d.wire, v, 0).unwrap()[2] as i32;
                    assert_eq!(sent * steps as i32 / 128, v as i32, "{} = {v}", d.key);
                }
            }
        }
    }

    #[test]
    fn text() {
        let t = table();
        assert_eq!(t.def("osc1.semi").text(-12), "-12");
        assert_eq!(t.def("lfo1.speed").text(0), "1");
        assert_eq!(t.def("fx1.mix").text(7), "35%");
        assert_eq!(t.def("arp.tempo").text(66), "132");
        assert_eq!(t.def("fx1.type").text(42), "Bitcrush 11");
        assert_eq!(t.def("fx2.type").text(18), "Reverb 3");
        assert_eq!(t.def("layer.voice").text(214), "P214");
        assert_eq!(t.def("layer.voice").text(-9), "U008");
        assert_eq!(t.def("voice.mode").text(2), "Slur");
        assert_eq!(t.def("filter.extra").text(4), "LP3");
    }
}
