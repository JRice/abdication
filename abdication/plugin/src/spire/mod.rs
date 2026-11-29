//! Spire (Nov 2026): three of Reveal Sound's Spire's oscillator modes, from
//! its manual's description of them (nothing taken from the plugin itself),
//! as the sixth engine for an oscillator slot, played in Rust per unison copy
//! as Ray and Windows are. Classic, FM, Noise and AMSync are left out: the
//! Dual and the noise oscillator cover them. See README ("Spire").
//!
//! Every type reads one library wave (Wave; band-limited per octave) and has
//! the same three knobs, which do what the type makes them:
//!
//! - HardFM: the wave phase-modulates itself. A is the depth (squared, up to
//!   MAX_DEPTH cycles), B steps through RATIOS for the modulator, the edges of
//!   each step a detune zone (up to DETUNE either way, beating against the
//!   note), and Wt Mix morphs to the next wave in the library an octave down
//!   (a sub), under the same modulation.
//! - SawPWM: four saws with a width, A morphing through them in turn (Gap: the
//!   ramp squeezed into the width, then silence; Twin: two saws the width
//!   apart; Hold: the ramp squeezed, then held at its top; Flip: a saw turned
//!   over past the width), B the width (latched at each cycle's start, as
//!   Windows latches its windows). Each jump and corner is corrected at its
//!   time within the sample (polyBLEP and polyBLAMP, one sample late). Wt Mix
//!   blends in the wave.
//! - Vowel: formant grains (FOF): every cycle starts a grain per formant, a
//!   sine at the formant under a short rise and an exponential fall at its
//!   bandwidth, faded out over the following cycle. A morphs A-E-I-O-U
//!   (Peterson and Barney's averages for men's voices), B is the vocal tract's
//!   size (formants an octave down to an octave up), Wt Mix blends in the wave.

pub mod player;

use std::f64::consts::TAU;

use crate::wavelib;

/// The slot modes (voice.lib's Mode menu): Spire is the plugin's.
pub const MODE_SPIRE: f32 = 5.0;

/// HardFM's modulator ratios, one per step of B (its middle, the default, ×2).
pub const RATIOS: [f64; 11] = [0.5, 0.75, 1.0, 1.25, 1.5, 2.0, 2.5, 3.0, 4.0, 6.0, 8.0];
/// The share of a step at each of its edges that detunes.
const DETUNE_ZONE: f64 = 0.2;
/// How far the detune zones take a ratio (a share of it), at a step's very edge.
pub const DETUNE: f64 = 0.02;
/// HardFM's depth at A = 1, in cycles of phase.
const MAX_DEPTH: f64 = 1.5;
/// The fastest the carrier's phase may run at its peak (cycles per sample):
/// HardFM's depth is held under it on high notes.
const MAX_STEP: f64 = 0.45;
/// HardFM runs at twice the sample rate, its modulator read from a band this
/// many times its pitch per cycle of depth darker than its own: a wave's
/// sharp edges, as a modulator, swing the carrier's pitch far past what its
/// band allows (Jeremy's synth's aliasing budget; see `steady_tones_alias_little`).
const MODULATOR_DARKEN: f64 = 12.0;
/// The halfband lowpass that brings HardFM back down to the sample rate:
/// 63 taps (Kaiser-windowed sinc, beta 6), 0.3 ms late; flat to 18 kHz,
/// -62 dB from 27 kHz. Its centre tap, then its odd taps out from it.
const HALFBAND_CENTRE: f32 = 0.500_030_44;
const HALFBAND: [f32; 16] = [
    3.174_236_9e-1, -1.034_187_7e-1, 5.926_528e-2, -3.948_736_7e-2, 2.795_564_4e-2, -2.029_181_2e-2,
    1.482_167e-2, -1.076_531e-2, 7.705_013e-3, -5.389_866_5e-3, 3.652_961_7e-3, -2.372_874e-3,
    1.454_729_2e-3, -8.206_875e-4, 4.052_021_5e-4, -1.527_296_3e-4,
];
const HALFBAND_TAPS: usize = 63;

/// Twice the rate down to the rate.
#[derive(Clone, Copy, Debug)]
struct Halfband {
    /// The last HALFBAND_TAPS inputs, written twice so a read never wraps.
    history: [f32; 2 * HALFBAND_TAPS],
    at: usize,
}

impl Default for Halfband {
    fn default() -> Self {
        Self { history: [0.0; 2 * HALFBAND_TAPS], at: 0 }
    }
}

impl Halfband {
    fn push(&mut self, x: f32) {
        self.history[self.at] = x;
        self.history[self.at + HALFBAND_TAPS] = x;
        self.at = (self.at + 1) % HALFBAND_TAPS;
    }

    /// Two inputs in, one output.
    #[inline(always)]
    fn decimate(&mut self, a: f32, b: f32) -> f32 {
        self.push(a);
        self.push(b);
        // The oldest of the window is at `at`; its centre 31 on.
        let w = &self.history[self.at..self.at + HALFBAND_TAPS];
        let c = HALFBAND_TAPS / 2;
        let mut y = HALFBAND_CENTRE * w[c];
        for (k, h) in HALFBAND.iter().enumerate() {
            let j = 2 * k + 1;
            y += h * (w[c - j] + w[c + j]);
        }
        y
    }
}

/// SawPWM's width at B = 0 and 1.
const WIDTH: (f64, f64) = (0.02, 0.98);

/// What a Spire slot plays.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    HardFm,
    SawPwm,
    Vowel,
}

impl Kind {
    /// The Type menu (voice.lib's spireControls), in order.
    pub const ALL: [Kind; 3] = [Kind::HardFm, Kind::SawPwm, Kind::Vowel];

    fn pick(value: f32) -> Kind {
        Self::ALL[(value.max(0.0).round() as usize).min(Self::ALL.len() - 1)]
    }

    /// What its A, B and Wt Mix do, for the panel.
    pub fn labels(self) -> [&'static str; 3] {
        match self {
            Kind::HardFm => ["Depth", "Ratio", "Sub"],
            Kind::SawPwm => ["Shape", "Width", "Wave"],
            Kind::Vowel => ["Vowel", "Size", "Wave"],
        }
    }
}

/// What a slot's Spire reads (params::SPIRE_FIELDS, in that order).
#[derive(Clone, Copy, Debug, Default)]
pub struct SpireSettings {
    pub mode: f32,
    pub fader: f32,
    pub kind: Kind,
    pub wave: usize,
    pub a: f32,
    pub b: f32,
    pub wt_mix: f32,
}

impl SpireSettings {
    /// From the values of params::SPIRE_FIELDS, in order: the mode, the
    /// fader, the type, the wave, A, B and Wt Mix.
    pub fn from_values(v: [f32; 7]) -> Self {
        Self { mode: v[0], fader: v[1], kind: Kind::pick(v[2]), wave: v[3].max(0.0).round() as usize, a: v[4],
               b: v[5], wt_mix: v[6] }
    }

    /// The slot plays Spire, and sounds.
    pub fn playing(&self) -> bool {
        self.mode == MODE_SPIRE && self.fader != 0.0
    }
}

/// HardFM's modulator ratio at B (0..1): its step's ratio, and how far into
/// a detune zone B is (-1..1 of DETUNE; 0 inside the step).
pub fn ratio(b: f32) -> (f64, f64) {
    let x = (b as f64).clamp(0.0, 1.0) * RATIOS.len() as f64;
    let step = (x as usize).min(RATIOS.len() - 1);
    let u = x - step as f64;
    let zone = if u < DETUNE_ZONE { -(DETUNE_ZONE - u) / DETUNE_ZONE } else if u > 1.0 - DETUNE_ZONE {
        (u - 1.0 + DETUNE_ZONE) / DETUNE_ZONE
    } else {
        0.0
    };
    (RATIOS[step], zone)
}

/// How B reads on the panel for HardFM: "×2", "×2 +1.3 %".
pub fn ratio_text(b: f32) -> String {
    let (r, zone) = ratio(b);
    let r = if r.fract() == 0.0 { format!("×{r:.0}") } else { format!("×{r}") };
    if zone == 0.0 { r } else { format!("{r} {:+.1} %", 100.0 * zone * DETUNE) }
}

// ---- SawPWM ----------------------------------------------------------------

/// SawPWM's types, in A's order.
pub const SAW_PWM_TYPES: [&str; 4] = ["Gap", "Twin", "Hold", "Flip"];

/// The most SawPWM's level makeup lifts a shape (6 dB).
const PWM_MAKEUP_MAX: f64 = 2.0;

/// Each shape's RMS at width `w` (a saw's is 1 / sqrt 3), in A's order.
fn pwm_rms(w: f64) -> [f64; 4] {
    let dc_flip = 2.0 * w * w - 2.0 * w;
    let c = 2.0 - w;
    [
        w / 3.0,
        (w * w * w + (1.0 - w).powi(3)) / 3.0,
        (w * (1.0 / 3.0 + (1.0 - w) * (1.0 - w)) + (1.0 - w) * w * w) / (c * c),
        1.0 / 3.0 - dc_flip * dc_flip,
    ]
    .map(f64::sqrt)
}

/// SawPWM's four shapes blended at A, at width `w`: its value and slope (per
/// cycle) in the cycle's first stretch (before the width) and its second.
/// A shape quieter than a saw (Gap's silence, Twin's fold) is lifted half way
/// there in dB, at most PWM_MAKEUP_MAX: nearer a saw's loudness, while a
/// narrow Gap's spikes stay in the range a Dual saw's overshoot reaches.
#[derive(Clone, Copy, Debug)]
struct Pwm {
    weights: [f64; 4],
    w: f64,
    gain: f64,
}

impl Pwm {
    fn new(a: f32, w: f64) -> Self {
        let t = (a as f64).clamp(0.0, 1.0) * 3.0;
        let i = (t as usize).min(2);
        let f = t - i as f64;
        let mut weights = [0.0; 4];
        weights[i] = 1.0 - f;
        weights[i + 1] = f;
        let rms: f64 = pwm_rms(w).iter().zip(weights).map(|(r, k)| r * k).sum();
        let gain = ((1.0 / 3f64.sqrt()) / rms.max(1e-6)).sqrt().clamp(1.0, PWM_MAKEUP_MAX);
        Self { weights, w, gain }
    }

    /// Value and slope at `p` in the first stretch [0, w).
    fn first(&self, p: f64) -> (f64, f64) {
        let w = self.w;
        let dc_flip = 2.0 * w * w - 2.0 * w;
        let shapes = [
            (-1.0 + 2.0 * p / w, 2.0 / w),                      // Gap
            (2.0 * p - w, 2.0),                                 // Twin
            ((-1.0 + 2.0 * p / w - (1.0 - w)) / (2.0 - w), 2.0 / (w * (2.0 - w))), // Hold (less its mean, in range)
            (2.0 * p - 1.0 - dc_flip, 2.0),                     // Flip (less its mean)
        ];
        self.blend(shapes)
    }

    /// Value and slope at `p` in the second stretch [w, 1).
    fn second(&self, p: f64) -> (f64, f64) {
        let w = self.w;
        let dc_flip = 2.0 * w * w - 2.0 * w;
        let shapes = [(0.0, 0.0), (2.0 * p - w - 1.0, 2.0), (w / (2.0 - w), 0.0), (1.0 - 2.0 * p - dc_flip, -2.0)];
        self.blend(shapes)
    }

    fn blend(&self, shapes: [(f64, f64); 4]) -> (f64, f64) {
        let (v, s) = shapes.iter().zip(self.weights).fold((0.0, 0.0), |(v, s), ((sv, ss), k)| (v + k * sv, s + k * ss));
        (v * self.gain, s * self.gain)
    }

    fn at(&self, p: f64) -> f64 {
        if p < self.w { self.first(p).0 } else { self.second(p).0 }
    }
}

/// One sample late, so a jump or corner between two samples can correct both.
#[derive(Clone, Copy, Debug, Default)]
struct Blep {
    /// The previous sample, with the corrections it has had so far.
    held: f64,
}

impl Blep {
    /// A jump of `h` and a change of slope of `s` (per sample), `d` samples
    /// before the current one (0..1): the corrections for the held sample and
    /// for the current one.
    fn event(h: f64, s: f64, d: f64) -> (f64, f64) {
        let e = 1.0 - d;
        (h * d * d / 2.0 + s * d * d * d / 6.0, -h * e * e / 2.0 + s * e * e * e / 6.0)
    }
}

// ---- Vowel -----------------------------------------------------------------

/// The formants per grain train: F1-F3 from the vowel, F4 fixed.
const FORMANTS: usize = 4;
/// Grains per formant alive at once (each lives two cycles, so three cover a
/// pitch that rises).
const GRAINS: usize = 3;
/// The vowels, in A's order: F1-F3 (Hz) and their levels (dB). Formant
/// frequencies are Peterson and Barney's (1952) averages for men's voices.
const VOWELS: [([f64; 3], [f64; 3]); 5] = [
    ([730.0, 1090.0, 2440.0], [0.0, -4.0, -24.0]),  // A, as in "father"
    ([530.0, 1840.0, 2480.0], [0.0, -10.0, -20.0]), // E, as in "bed"
    ([270.0, 2290.0, 3010.0], [0.0, -18.0, -22.0]), // I, as in "beet"
    ([570.0, 840.0, 2410.0], [0.0, -4.0, -26.0]),   // O, as in "bought"
    ([300.0, 870.0, 2240.0], [0.0, -14.0, -32.0]),  // U, as in "boot"
];
/// F4 (Hz, dB), above every vowel's F3.
const F4: (f64, f64) = (3500.0, -28.0);
/// The formants' bandwidths (Hz), F1-F4, at Size's middle.
const BANDWIDTHS: [f64; FORMANTS] = [70.0, 100.0, 140.0, 200.0];
/// A grain's rise (seconds), shortened to a quarter of the cycle on high
/// notes and to a third of its own fall's time constant in wide formants.
const GRAIN_RISE_S: f64 = 0.001;
/// Vowel's RMS: a saw's (1/sqrt 3). Its crest is higher (its peaks a couple
/// of dB over a saw's), as a voice's is.
const VOWEL_RMS: f64 = 0.577;
/// What the model above misses, measured (`vowel_level_grid`): Vowel creeps
/// up about 0.7 dB an octave up the keyboard. Its gain leans the other way.
const VOWEL_TILT: f64 = -0.12;
/// Vowel's DC blocker (Hz): a decaying sine doesn't average to zero, so a
/// train of grains carries an offset, which the voice's saturation (before
/// the mixer's own blocker) would hear.
const VOWEL_DC_HZ: f64 = 8.0;
/// The harmonics Vowel's level counts (to 12 kHz).
const VOWEL_TOP_HZ: f64 = 12_000.0;

/// One formant's target: frequency (Hz), level (linear) and bandwidth (Hz).
#[derive(Clone, Copy, Debug, Default)]
struct Formant {
    hz: f64,
    level: f64,
    bandwidth: f64,
}

/// The formants at A (vowel, 0..1) and B (size, 0..1).
fn formants(a: f32, b: f32) -> [Formant; FORMANTS] {
    let t = (a as f64).clamp(0.0, 1.0) * (VOWELS.len() - 1) as f64;
    let i = (t as usize).min(VOWELS.len() - 2);
    let f = t - i as f64;
    let (lo, hi) = (VOWELS[i], VOWELS[i + 1]);
    let size = ((b as f64).clamp(0.0, 1.0) * 2.0 - 1.0).exp2();
    std::array::from_fn(|k| {
        let (hz, db) = if k < 3 {
            ((lo.0[k].ln() * (1.0 - f) + hi.0[k].ln() * f).exp(), lo.1[k] * (1.0 - f) + hi.1[k] * f)
        } else {
            F4
        };
        Formant { hz: hz * size, level: 10f64.powf(db / 20.0), bandwidth: BANDWIDTHS[k] * size }
    })
}

/// A grain's effective decay rate (per second) at `f0`: one over the area
/// under its envelope, its own fall cut short by the fade over the next cycle
/// (the fade's area, e^(-alpha t) under 1 - smooth over a cycle, taken as
/// half a cycle at the fall's level a fifth of the way in... close enough).
fn grain_alpha(f: &Formant, f0: f64) -> f64 {
    let alpha = std::f64::consts::PI * f.bandwidth;
    let period = 1.0 / f0;
    let fall = (-alpha * period).exp();
    let area = (1.0 - fall) / alpha + 0.5 * period * fall * (-0.4 * alpha * period).exp();
    1.0 / area
}

/// The gain on every grain that brings a train of them at `f0` to VOWEL_RMS,
/// from each harmonic's amplitude: a grain e^(-alpha t) sin(w t) is
/// w / |(alpha + iW)^2 + w^2| at W (both its poles, so a formant under the
/// fundamental counts too), and a train at f0 puts 2 f0 times that on each
/// harmonic.
fn vowel_gain(formants: &[Formant; FORMANTS], f0: f64) -> f64 {
    let harmonics = (VOWEL_TOP_HZ / f0).floor().max(1.0) as usize;
    let mut power = 0.0;
    for k in 1..=harmonics {
        let w = TAU * k as f64 * f0;
        // The formants' shares of a harmonic, at unrelated phases: their powers add.
        power += formants.iter().map(|f| {
            let (alpha, wf) = (grain_alpha(f, f0), TAU * f.hz);
            let amplitude = 2.0 * f0 * f.level * wf / (alpha * alpha + wf * wf - w * w).hypot(2.0 * alpha * w);
            0.5 * amplitude * amplitude
        }).sum::<f64>();
    }
    if power > 0.0 { VOWEL_RMS / power.sqrt() * (f0 / 110.0).powf(VOWEL_TILT) } else { 0.0 }
}

/// Formants never under the fundamental: a singer tunes F1 up to follow a
/// high note (and a grain shorter than its own cycle is a click, not a
/// formant). Any formant `f0` passes is lifted to it.
fn tuned(mut formants: [Formant; FORMANTS], f0: f64) -> [Formant; FORMANTS] {
    for f in &mut formants {
        f.hz = f.hz.max(f0);
    }
    formants
}

/// A smooth rise from 0 to 1 over u in 0..1 (cheaper than a raised cosine).
#[inline(always)]
fn smooth(u: f32) -> f32 {
    u * u * (3.0 - 2.0 * u)
}

/// One formant grain: a sine (a rotating phasor) under its envelope.
#[derive(Clone, Copy, Debug, Default)]
struct Grain {
    alive: bool,
    re: f32,
    im: f32,
    /// The phasor's turn per sample.
    cr: f32,
    ci: f32,
    env: f32,
    decay: f32,
    amp: f32,
    /// Samples since it started, its rise and its cycle (it fades over the next).
    age: f32,
    rise: f32,
    period: f32,
}

impl Grain {
    /// Start at `age` samples in (the cycle began between samples).
    fn start(formant: &Formant, gain: f64, period: f64, age: f64, rate: f64) -> Self {
        let w = TAU * formant.hz / rate;
        let alpha = std::f64::consts::PI * formant.bandwidth / rate;
        Self {
            alive: true,
            re: (w * age).cos() as f32,
            im: (w * age).sin() as f32,
            cr: w.cos() as f32,
            ci: w.sin() as f32,
            env: (-alpha * age).exp() as f32,
            decay: (-alpha).exp() as f32,
            amp: (formant.level * gain) as f32,
            age: age as f32,
            rise: (GRAIN_RISE_S * rate).min(0.25 * period).min(1.0 / (3.0 * alpha)).max(1.0) as f32,
            period: period as f32,
        }
    }

    #[inline(always)]
    fn tick(&mut self) -> f32 {
        if !self.alive {
            return 0.0;
        }
        let a = self.age;
        let mut y = self.im * self.env * self.amp;
        if a < self.rise {
            y *= smooth(a / self.rise);
        }
        if a > self.period {
            let u = (a - self.period) / self.period;
            if u >= 1.0 || self.env < 1e-5 {
                self.alive = false;
                return 0.0;
            }
            y *= 1.0 - smooth(u);
        }
        let (re, im) = (self.re * self.cr - self.im * self.ci, self.re * self.ci + self.im * self.cr);
        (self.re, self.im) = (re, im);
        self.env *= self.decay;
        self.age += 1.0;
        y
    }
}

// ---- The oscillator --------------------------------------------------------

/// One unison copy's Spire, for one slot.
#[derive(Clone, Copy, Debug, Default)]
pub struct SpireOsc {
    started: bool,
    /// The carrier's phase, the modulator's (HardFM) and the sub's (cycles).
    phase: f64,
    modulator: f64,
    sub: f64,
    /// A, B and Wt Mix at the end of the last block (each block ramps from them).
    knobs: [f32; 3],
    /// HardFM's way down from twice the rate.
    halfband: Halfband,
    /// SawPWM's width for this cycle, and its late sample.
    width: f64,
    blep: Blep,
    /// Vowel's grains, per formant, and which to start next.
    grains: [[Grain; GRAINS]; FORMANTS],
    next: usize,
    /// Vowel's DC blocker: its last input and output.
    dc: (f32, f32),
}

impl SpireOsc {
    pub fn started(&self) -> bool {
        self.started
    }

    /// A note starts at `phase` (the unison copy's start phase).
    pub fn start(&mut self, phase: f64, s: &SpireSettings) {
        *self = Self {
            started: true,
            phase: phase.rem_euclid(1.0),
            modulator: (phase * ratio(s.b).0).rem_euclid(1.0),
            sub: (phase / 2.0).rem_euclid(1.0),
            knobs: [s.a, s.b, s.wt_mix],
            width: width(s.b),
            ..Default::default()
        };
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// One block into `out`, the pitch running from `steps.0` to `steps.1`
    /// cycles per sample and the knobs from where the last block left them.
    pub fn render(&mut self, s: &SpireSettings, steps: (f64, f64), rate: f64, out: &mut [f32]) {
        let n = out.len();
        if n == 0 {
            return;
        }
        let from = self.knobs;
        let to = [s.a, s.b, s.wt_mix];
        self.knobs = to;
        let at = |j: usize, k: usize| from[k] + (to[k] - from[k]) * (j + 1) as f32 / n as f32;
        let step = |j: usize| steps.0 + (steps.1 - steps.0) * (j + 1) as f64 / n as f64;
        let hz = steps.1 * rate;
        let wave_level = wavelib::level(hz as f32, rate as f32);
        match s.kind {
            Kind::HardFm => {
                // Bands chosen once a block, for the block's end: the
                // modulator's darker the deeper it goes; the carrier's (and
                // the sub's) for its peak pitch under the modulation, from how
                // steep the modulator gets.
                let (base, zone) = ratio(to[1]);
                let r_end = base * (1.0 + zone * DETUNE);
                let depth_end = depth(to[0], r_end, steps.1);
                let modulator = wavelib::level((hz * r_end * (1.0 + MODULATOR_DARKEN * depth_end)) as f32, rate as f32);
                let swing = 1.0 + depth_end * r_end * wavelib::steepest(s.wave, modulator) as f64;
                let carrier = wavelib::level((hz * swing) as f32, rate as f32);
                let sub = wavelib::level((0.5 * hz * swing) as f32, rate as f32);
                let next = (s.wave + 1) % wavelib::WAVE_COUNT;
                for (j, y) in out.iter_mut().enumerate() {
                    let half = 0.5 * step(j);
                    let (base, zone) = ratio(at(j, 1));
                    let r = base * (1.0 + zone * DETUNE);
                    let d = depth(at(j, 0), r, 2.0 * half);
                    let mix = at(j, 2);
                    let mut pair = [0.0; 2];
                    for x in &mut pair {
                        let m = d * wavelib::read(s.wave, modulator, self.modulator as f32) as f64;
                        *x = wavelib::read(s.wave, carrier, (self.phase + m) as f32);
                        if mix > 0.0 {
                            let low = wavelib::read(next, sub, (self.sub + m) as f32);
                            *x += (low - *x) * mix;
                        }
                        self.phase = (self.phase + half).fract();
                        self.modulator = (self.modulator + half * r).fract();
                        self.sub = (self.sub + 0.5 * half).fract();
                    }
                    *y = self.halfband.decimate(pair[0], pair[1]);
                }
            }
            Kind::SawPwm => {
                for (j, y) in out.iter_mut().enumerate() {
                    let dt = step(j);
                    let shape = at(j, 0);
                    let old = Pwm::new(shape, self.width);
                    let before = self.phase;
                    let mut p = before + dt;
                    let mut held = 0.0;
                    let mut now = 0.0;
                    let mut add = |(a, b): (f64, f64)| {
                        held += a;
                        now += b;
                    };
                    // The width, crossed in this cycle.
                    if before < old.w && p >= old.w && dt > 0.0 {
                        let ((v1, s1), (v2, s2)) = (old.first(old.w), old.second(old.w));
                        add(Blep::event(v2 - v1, (s2 - s1) * dt, (p - old.w) / dt));
                    }
                    let mut pwm = old;
                    if p >= 1.0 {
                        // A new cycle, at this sample's width.
                        p -= 1.0;
                        self.width = width(at(j, 1));
                        pwm = Pwm::new(shape, self.width);
                        let ((v1, s1), (v2, s2)) = (old.second(1.0), pwm.first(0.0));
                        add(Blep::event(v2 - v1, (s2 - s1) * dt, p / dt));
                        // And its width, crossed already.
                        if p >= pwm.w {
                            let ((v1, s1), (v2, s2)) = (pwm.first(pwm.w), pwm.second(pwm.w));
                            add(Blep::event(v2 - v1, (s2 - s1) * dt, (p - pwm.w) / dt));
                        }
                    }
                    self.phase = p;
                    let x = pwm.at(p);
                    let out_now = self.blep.held + held;
                    self.blep.held = x + now;
                    let mix = at(j, 2) as f64;
                    let wave = if mix > 0.0 { wavelib::read(s.wave, wave_level, self.phase as f32) as f64 } else { 0.0 };
                    *y = (out_now + (wave - out_now) * mix) as f32;
                }
            }
            Kind::Vowel => {
                let targets = tuned(formants(to[0], to[1]), hz);
                let gain = vowel_gain(&targets, hz.max(1.0));
                let pole = (1.0 - TAU * VOWEL_DC_HZ / rate) as f32;
                for (j, y) in out.iter_mut().enumerate() {
                    let dt = step(j);
                    self.phase += dt;
                    if self.phase >= 1.0 {
                        self.phase -= 1.0;
                        if dt > 0.0 {
                            let age = self.phase / dt;
                            let slot = self.next;
                            self.next = (self.next + 1) % GRAINS;
                            for (k, f) in targets.iter().enumerate().filter(|(_, f)| f.hz < MAX_STEP * rate) {
                                self.grains[k][slot] = Grain::start(f, gain, 1.0 / dt, age, rate);
                            }
                        }
                    }
                    let mut grains = 0.0;
                    for grain in self.grains.iter_mut().flatten() {
                        grains += grain.tick();
                    }
                    let mut x = grains - self.dc.0 + pole * self.dc.1;
                    self.dc = (grains, x);
                    let mix = at(j, 2);
                    if mix > 0.0 {
                        let wave = wavelib::read(s.wave, wave_level, self.phase as f32);
                        x += (wave - x) * mix;
                    }
                    *y = x;
                }
            }
        }
    }
}

/// SawPWM's width at B.
fn width(b: f32) -> f64 {
    WIDTH.0 + (WIDTH.1 - WIDTH.0) * (b as f64).clamp(0.0, 1.0)
}

/// HardFM's depth (cycles) at A, held so the carrier's peak pitch stays under
/// MAX_STEP at `step` cycles per sample with the modulator at ratio `r`.
fn depth(a: f32, r: f64, step: f64) -> f64 {
    let a = (a as f64).clamp(0.0, 1.0);
    let wanted = a * a * MAX_DEPTH;
    if step <= 0.0 {
        return wanted;
    }
    let room = ((MAX_STEP / step - 1.0) / (TAU * r)).max(0.0);
    wanted.min(room)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::windows::player::tests::alias_db;

    const RATE: f64 = 48_000.0;
    /// B at HardFM's ×1.
    const X1: f32 = 2.5 / RATIOS.len() as f32;

    fn settings(kind: Kind, wave: usize, a: f32, b: f32, wt_mix: f32) -> SpireSettings {
        SpireSettings { mode: MODE_SPIRE, fader: 1.0, kind, wave, a, b, wt_mix }
    }

    fn play(s: &SpireSettings, hz: f64, seconds: f64) -> Vec<f32> {
        let mut osc = SpireOsc::default();
        osc.start(0.0, s);
        let step = hz / RATE;
        let mut out = vec![0.0; (seconds * RATE) as usize];
        for block in out.chunks_mut(64) {
            osc.render(s, (step, step), RATE, block);
        }
        out
    }

    fn rms(x: &[f32]) -> f64 {
        (x.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / x.len() as f64).sqrt()
    }

    #[test]
    fn ratios_step_with_detune_zones_at_their_edges() {
        let centre = |k: usize| (k as f32 + 0.5) / RATIOS.len() as f32;
        assert_eq!(ratio(0.0).0, 0.5);
        assert_eq!(ratio(1.0).0, 8.0);
        assert_eq!(ratio(0.5), (2.0, 0.0));
        assert_eq!(ratio(centre(2)), (1.0, 0.0));
        let edge = 3.0 / RATIOS.len() as f32;
        assert!(ratio(edge + 0.001).1 < -0.9 && ratio(edge - 0.001).1 > 0.9);
        assert_eq!(ratio_text(centre(2)), "×1");
        assert_eq!(ratio_text(centre(0)), "×0.5");
        assert!(ratio_text(edge - 0.001).starts_with("×1 +"));
    }

    #[test]
    fn saw_pwm_shapes_have_no_dc_and_stay_in_range() {
        for a in [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 0.5] {
            for w in [0.02, 0.3, 0.5, 0.8, 0.98] {
                let pwm = Pwm::new(a, w);
                let n = 20_000;
                let values: Vec<f64> = (0..n).map(|i| pwm.at((i as f64 + 0.5) / n as f64) / pwm.gain).collect();
                let mean = values.iter().sum::<f64>() / n as f64;
                let peak = values.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                assert!(mean.abs() < 1e-3, "a {a} w {w}: mean {mean}");
                assert!(peak <= 1.0 + 1e-9, "a {a} w {w}: peak {peak}");
                // The level model, for the pure shapes.
                if a.fract() * 3.0 % 1.0 < 1e-6 {
                    let rms = (values.iter().map(|v| v * v).sum::<f64>() / n as f64).sqrt();
                    let model = pwm_rms(w)[(a * 3.0).round() as usize];
                    assert!((rms - model).abs() < 1e-3, "a {a} w {w}: rms {rms} against {model}");
                }
            }
        }
    }

    #[test]
    fn every_type_sounds_steadily() {
        for kind in Kind::ALL {
            for (a, b) in [(0.0, 0.0), (0.4, 0.5), (1.0, 1.0)] {
                let x = play(&settings(kind, 2, a, b, 0.0), 110.0, 0.5);
                let level = rms(&x[4_800..]);
                assert!(x.iter().all(|v| v.is_finite()));
                assert!(level > 0.05 && level < 1.5, "{kind:?} a {a} b {b}: rms {level}");
            }
        }
    }

    #[test]
    fn steady_tones_alias_little() {
        let cases = [
            ("HardFM saw, modest", settings(Kind::HardFm, 2, 0.3, X1, 0.0), 220.0, -40.0),
            ("HardFM sine, deep", settings(Kind::HardFm, 0, 0.8, 0.5, 0.0), 220.0, -40.0),
            ("HardFM saw, high", settings(Kind::HardFm, 2, 0.5, X1, 0.0), 1760.0, -30.0),
            ("HardFM A8 05, deep", settings(Kind::HardFm, 8, 0.7, X1, 0.0), 220.0, -35.0),
            ("HardFM M8 10, sub", settings(Kind::HardFm, 45, 0.5, 0.5, 0.5), 220.0, -35.0),
            ("Vowel A", settings(Kind::Vowel, 2, 0.0, 0.5, 0.0), 220.0, -45.0),
            ("Vowel I small", settings(Kind::Vowel, 2, 0.5, 1.0, 0.0), 880.0, -45.0),
        ];
        let mut failed = Vec::new();
        for (name, s, hz, limit) in cases {
            let x = play(&s, hz, 0.8);
            // The sub (Wt Mix on HardFM) plays an octave down.
            let fundamental = if s.kind == Kind::HardFm && s.wt_mix > 0.0 { hz / 2.0 } else { hz };
            let db = alias_db(&x[RATE as usize / 10..], fundamental, RATE);
            println!("{name}: {db:.1} dB");
            if db >= limit {
                failed.push(format!("{name}: aliasing {db:.1} dB (limit {limit})"));
            }
        }
        assert!(failed.is_empty(), "{failed:?}");
    }

    /// SawPWM's corrections, as Windows' (the same technique): every shape,
    /// low and high, at least 15 dB under the plain wave, sampled.
    #[test]
    fn saw_pwm_is_band_limited() {
        for hz in [220.0, 880.0, 1760.0] {
            for (a, b) in [(0.0, 0.3), (1.0 / 3.0, 0.3), (2.0 / 3.0, 0.3), (1.0, 0.7), (0.5, 0.9)] {
                let x = play(&settings(Kind::SawPwm, 2, a, b, 0.0), hz, 0.8);
                let pwm = Pwm::new(a, width(b));
                let plain: Vec<f32> = (0..x.len()).map(|i| pwm.at((i as f64 * hz / RATE).fract()) as f32).collect();
                let (corrected, plain) = (alias_db(&x[4_800..], hz, RATE), alias_db(&plain[4_800..], hz, RATE));
                println!("SawPWM {hz} Hz, A {a:.2}: {corrected:.1} dB, plain {plain:.1} dB");
                assert!(corrected < plain - 15.0, "{hz} Hz, A {a}: {corrected:.1} dB against {plain:.1} dB plain");
            }
        }
    }

    #[test]
    fn vowel_formants_move_with_the_vowel_and_the_size() {
        let f = formants(0.0, 0.5);
        assert!((f[0].hz - 730.0).abs() < 1e-6 && (f[1].hz - 1090.0).abs() < 1e-6);
        let i = formants(0.5, 0.5);
        assert!((i[0].hz - 270.0).abs() < 1e-6);
        let big = formants(0.0, 0.0);
        assert!((big[0].hz - 365.0).abs() < 1e-6);
    }

    #[test]
    #[ignore]
    fn vowel_level_grid() {
        for (v, a) in [("A", 0.0), ("E", 0.25), ("I", 0.5), ("O", 0.75), ("U", 1.0)] {
            for b in [0.0, 0.5, 1.0] {
                let row: Vec<String> = [55.0, 110.0, 220.0, 440.0, 880.0, 1760.0].iter()
                    .map(|hz| format!("{:.2}", rms(&play(&settings(Kind::Vowel, 2, a, b, 0.0), *hz, 0.5)[4_800..]) / VOWEL_RMS))
                    .collect();
                println!("{v} size {b}: {}", row.join(" "));
            }
        }
    }

    #[test]
    fn vowel_holds_its_level_across_the_keyboard() {
        let levels: Vec<f64> = [55.0, 110.0, 220.0, 440.0, 880.0]
            .iter()
            .map(|hz| rms(&play(&settings(Kind::Vowel, 2, 0.0, 0.5, 0.0), *hz, 0.5)[4_800..]))
            .collect();
        let (lo, hi) = levels.iter().fold((f64::MAX, 0.0f64), |(l, h), v| (l.min(*v), h.max(*v)));
        println!("vowel levels {levels:?}");
        assert!(20.0 * (hi / lo).log10() < 3.0, "{levels:?}");
        assert!(levels.iter().all(|l| (l / VOWEL_RMS - 1.0).abs() < 0.3), "{levels:?}");
    }
}

