//! Romple (Jeremy's, Nov 2026): four rows, each a looped ROMpler wave
//! (romplelib) with its own Pitch, Gain, Pan and a plain 2-pole low-pass and
//! high-pass, the four summed before the voice's filter. A slot comes out as
//! mid and side: a centred row adds no side, so a Romple with every row
//! centred is mono (the voice turns stereo only while a row is panned). The filters are the
//! cheapest resonant kind there is (a trapezoidal state-variable filter,
//! after Andrew Simper's), resonant to whistling like the JP-8000's, with a
//! soft limit on the band state so that whistle stays bounded.
//!
//! A row reads its wave from the mip level that keeps the note's harmonics
//! under Nyquist (romplelib::levels_for), cubic-interpolated; a note starts
//! it from its beginning (the transient) and it loops from the loop start to
//! the end until the note is gone. A row at the bottom of its Gain is off
//! (not computed), and so is a filter left open (the LP at the top with no
//! resonance, the HP at the bottom with none).

pub mod player;

use crate::romplelib::{self, WAVES};

/// The slot modes (voice.lib's Mode menu): Romple is the plugin's.
pub const MODE_ROMPLE: f32 = 6.0;
pub const ROWS: usize = 4;
/// What each row reads (params::ROMPLE_FIELDS), in this order.
pub const ROW_FIELDS: usize = 8;
/// A row's Gain at the bottom of its knob is off.
pub const GAIN_OFF_DB: f32 = -48.0;
/// The cutoffs' range (Hz), and where a filter counts as open.
pub const CUT_MIN: f32 = 20.0;
pub const CUT_MAX: f32 = 20_000.0;
/// The resonance's Q at the bottom and top of its knob (exponential between):
/// a plain 2-pole (Butterworth) up to a whistle.
pub const Q_MIN: f32 = std::f32::consts::FRAC_1_SQRT_2;
pub const Q_MAX: f32 = 120.0;
/// How far the band state can swing before the soft limit holds it.
const BAND_LIMIT: f32 = 1.5;

/// One row's settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub wave: usize,
    /// The Pitch knob's travel (-1..1: pitch.rs).
    pub pitch: f32,
    pub gain_db: f32,
    pub lp_hz: f32,
    pub lp_res: f32,
    pub hp_hz: f32,
    pub hp_res: f32,
    /// -1 (left) .. 1 (right).
    pub pan: f32,
}

impl Default for Row {
    fn default() -> Self {
        Self { wave: 0, pitch: 0.0, gain_db: GAIN_OFF_DB, lp_hz: CUT_MAX, lp_res: 0.0, hp_hz: CUT_MIN, hp_res: 0.0,
               pan: 0.0 }
    }
}

impl Row {
    /// Its level (linear, with the wave's own gain), 0 when it's off.
    pub fn gain(&self) -> f32 {
        if self.gain_db <= GAIN_OFF_DB + 0.01 {
            0.0
        } else {
            10f32.powf(self.gain_db / 20.0) * WAVES[self.wave].gain
        }
    }

    /// Its level into the mid and the side: constant power across the pan
    /// (√2·cos, √2·sin, so the centre is unity on both sides and a row panned
    /// hard is +3 dB on its side), as (L + R) / 2 and (L − R) / 2.
    pub fn mid_side(&self) -> (f32, f32) {
        let gain = self.gain();
        let angle = (self.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        let (l, r) = (std::f32::consts::SQRT_2 * angle.cos(), std::f32::consts::SQRT_2 * angle.sin());
        (gain * 0.5 * (l + r), gain * 0.5 * (l - r))
    }

    /// Level-0 frames per output sample at a slot pitch of `hz`.
    pub fn step(&self, hz: f32, rate: f32) -> f64 {
        let hz = hz * (crate::pitch::semitones(self.pitch) / 12.0).exp2();
        (hz / WAVES[self.wave].root_hz * romplelib::RATE / rate) as f64
    }

    fn lp_open(&self) -> bool {
        self.lp_hz >= CUT_MAX - 1.0 && self.lp_res <= 0.0005
    }

    fn hp_open(&self) -> bool {
        self.hp_hz <= CUT_MIN + 0.01 && self.hp_res <= 0.0005
    }
}

/// What a slot's Romple reads (params::ROMPLE_FIELDS, in that order).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RompleSettings {
    pub mode: f32,
    pub fader: f32,
    pub rows: [Row; ROWS],
}

impl RompleSettings {
    /// From the mode, the fader, then each row's wave, pitch, gain, LP cut,
    /// LP res, HP cut, HP res and pan.
    pub fn from_values(v: [f32; 2 + ROWS * ROW_FIELDS]) -> Self {
        let rows = std::array::from_fn(|r| {
            let f = &v[2 + r * ROW_FIELDS..2 + (r + 1) * ROW_FIELDS];
            Row { wave: (f[0].max(0.0).round() as usize).min(WAVES.len() - 1), pitch: f[1], gain_db: f[2],
                  lp_hz: f[3], lp_res: f[4], hp_hz: f[5], hp_res: f[6], pan: f[7] }
        });
        Self { mode: v[0], fader: v[1], rows }
    }

    /// The slot plays Romple, and sounds.
    pub fn playing(&self) -> bool {
        self.mode == MODE_ROMPLE && self.fader != 0.0 && self.rows.iter().any(|r| r.gain() > 0.0)
    }

    /// It sounds with a row off centre: it has a side.
    pub fn panned(&self) -> bool {
        self.playing() && self.rows.iter().any(|r| r.gain() > 0.0 && r.pan != 0.0)
    }
}

/// A 2-pole filter's coefficients (Simper's trapezoidal SVF).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Coefs {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl Coefs {
    fn new(hz: f32, res: f32, rate: f32) -> Self {
        let g = (std::f32::consts::PI * hz.clamp(10.0, 0.45 * rate) / rate).tan();
        let q = Q_MIN * (Q_MAX / Q_MIN).powf(res.clamp(0.0, 1.0));
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        Self { k, a1, a2: g * a1, a3: g * g * a1 }
    }

    fn lerp(a: Self, b: Self, t: f32) -> Self {
        let l = |x: f32, y: f32| x + (y - x) * t;
        Self { k: l(a.k, b.k), a1: l(a.a1, b.a1), a2: l(a.a2, b.a2), a3: l(a.a3, b.a3) }
    }
}

/// A soft limit, linear in the middle (a Padé tanh, held at ±1 past ±3), at `limit`.
#[inline(always)]
fn soft(x: f32, limit: f32) -> f32 {
    let u = (x / limit).clamp(-3.0, 3.0);
    limit * u * (27.0 + u * u) / (27.0 + 9.0 * u * u)
}

/// One 2-pole filter: its state and the coefficients it ended the last block on.
#[derive(Clone, Copy, Debug, Default)]
struct Svf {
    ic1: f32,
    ic2: f32,
    coefs: Option<Coefs>,
}

impl Svf {
    /// Filter `x` in place, its coefficients moving from the last block's to
    /// `to` over it; `high` picks the high-pass output, else the low-pass.
    fn run(&mut self, to: Coefs, high: bool, x: &mut [f32]) {
        let from = self.coefs.unwrap_or(to);
        let n = x.len() as f32;
        for (j, v0) in x.iter_mut().enumerate() {
            let c = Coefs::lerp(from, to, (j as f32 + 1.0) / n);
            let v3 = *v0 - self.ic2;
            let v1 = c.a1 * self.ic1 + c.a2 * v3;
            let v2 = self.ic2 + c.a2 * self.ic1 + c.a3 * v3;
            self.ic1 = soft(2.0 * v1 - self.ic1, BAND_LIMIT);
            self.ic2 = 2.0 * v2 - self.ic2;
            *v0 = if high { *v0 - c.k * v1 - v2 } else { v2 };
        }
        self.coefs = Some(to);
    }

    /// Open: forget everything, so it starts clean when it closes again.
    fn reset(&mut self) {
        *self = Self::default();
    }
}

/// One row playing: where it is in its wave, its filters, and the step and
/// mid and side gains it ended the last block on (each ramps from there).
#[derive(Clone, Copy, Debug, Default)]
struct RowVoice {
    position: f64,
    lp: Svf,
    hp: Svf,
    step: Option<f64>,
    gains: Option<(f32, f32)>,
}

impl RowVoice {
    /// Add this row's block to `mid` and `side`; whether it had any side.
    fn render(&mut self, row: &Row, hz: f32, rate: f32, scratch: &mut [f32], mid: &mut [f32], side: &mut [f32]) -> bool {
        let gains = row.mid_side();
        let was = self.gains.unwrap_or(gains);
        self.gains = Some(gains);
        if gains.0 == 0.0 && was.0 == 0.0 {
            return false;
        }
        let wave = &WAVES[row.wave];
        let (start, end) = (wave.loop_start as f64, wave.frames as f64);
        let step = row.step(hz, rate);
        let from = self.step.unwrap_or(step);
        self.step = Some(step);
        let n = mid.len();
        let x = &mut scratch[..n];
        let (level, blend) = romplelib::levels_for(step);
        for (j, v) in x.iter_mut().enumerate() {
            let p = self.position;
            *v = match blend {
                b if b <= 0.0 => romplelib::read(row.wave, level, p),
                b if b >= 1.0 => romplelib::read(row.wave, level + 1, p),
                b => {
                    let (lo, hi) = (romplelib::read(row.wave, level, p), romplelib::read(row.wave, level + 1, p));
                    lo + (hi - lo) * b
                }
            };
            self.position += from + (step - from) * (j as f64 + 1.0) / n as f64;
            while self.position >= end {
                self.position -= end - start;
            }
        }
        if row.lp_open() {
            self.lp.reset();
        } else {
            self.lp.run(Coefs::new(row.lp_hz, row.lp_res, rate), false, x);
        }
        if row.hp_open() {
            self.hp.reset();
        } else {
            self.hp.run(Coefs::new(row.hp_hz, row.hp_res, rate), true, x);
        }
        let ramp = |a: f32, b: f32, j: usize| a + (b - a) * (j as f32 + 1.0) / n as f32;
        for (j, (m, v)) in mid.iter_mut().zip(x.iter()).enumerate() {
            *m += v * ramp(was.0, gains.0, j);
        }
        let sided = was.1 != 0.0 || gains.1 != 0.0;
        if sided {
            for (j, (s, v)) in side.iter_mut().zip(x.iter()).enumerate() {
                *s += v * ramp(was.1, gains.1, j);
            }
        }
        sided
    }
}

/// One slot's Romple, for one unison copy: its four rows.
#[derive(Clone, Copy, Debug, Default)]
pub struct RompleOsc {
    rows: [RowVoice; ROWS],
    started: bool,
    sided: bool,
}

impl RompleOsc {
    pub fn started(&self) -> bool {
        self.started
    }

    /// The last block had a side (a row off centre, or coming back to it).
    pub fn sided(&self) -> bool {
        self.sided
    }

    /// A note: every row from the start of its wave, its filters clean.
    pub fn start(&mut self) {
        *self = Self { started: true, ..Self::default() };
    }

    /// Play one block into `mid` and `side` (replacing them) at `hz`, the slot's pitch.
    pub fn render(&mut self, settings: &RompleSettings, hz: f32, rate: f32, mid: &mut [f32], side: &mut [f32]) {
        mid.fill(0.0);
        side.fill(0.0);
        let mut scratch = [0.0f32; crate::voice::MAX_BLOCK];
        let mut sided = false;
        for (voice, row) in self.rows.iter_mut().zip(&settings.rows) {
            sided |= voice.render(row, hz, rate, &mut scratch, mid, side);
        }
        self.sided = sided;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;

    fn row(wave: &str) -> Row {
        Row { wave: WAVES.iter().position(|w| w.name == wave).unwrap(), gain_db: 0.0, ..Row::default() }
    }

    /// The mid and the side.
    fn play_ms(rows: [Row; ROWS], hz: f32, blocks: usize) -> (Vec<f32>, Vec<f32>) {
        let settings = RompleSettings { mode: MODE_ROMPLE, fader: 1.0, rows };
        let mut osc = RompleOsc::default();
        osc.start();
        let (mut mid, mut side) = (Vec::new(), Vec::new());
        let (mut m, mut s) = ([0.0; 64], [0.0; 64]);
        for _ in 0..blocks {
            osc.render(&settings, hz, RATE, &mut m, &mut s);
            mid.extend_from_slice(&m);
            side.extend_from_slice(&s);
        }
        (mid, side)
    }

    fn play(rows: [Row; ROWS], hz: f32, blocks: usize) -> Vec<f32> {
        play_ms(rows, hz, blocks).0
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    /// The frequency with the most energy in `x` (a plain DFT scan, `step` Hz apart).
    fn loudest(x: &[f32], from: f32, to: f32, step: f32) -> f32 {
        let mut best = (0.0, from);
        let mut f = from;
        while f < to {
            let w = 2.0 * std::f32::consts::PI * f / RATE;
            let (mut re, mut im) = (0.0f32, 0.0f32);
            for (j, v) in x.iter().enumerate() {
                re += v * (w * j as f32).cos();
                im += v * (w * j as f32).sin();
            }
            let e = re * re + im * im;
            if e > best.0 {
                best = (e, f);
            }
            f += step;
        }
        best.1
    }

    #[test]
    fn rows_off_and_on() {
        let off = RompleSettings { mode: MODE_ROMPLE, fader: 1.0, rows: [Row::default(); ROWS] };
        assert!(!off.playing());
        let mut rows = [Row::default(); ROWS];
        rows[2] = row("Jade Syn Saw 1");
        assert!(RompleSettings { mode: MODE_ROMPLE, fader: 1.0, rows }.playing());
        assert!(!RompleSettings { mode: 5.0, fader: 1.0, rows }.playing());
        // Played, every wave sounds at its library level and stays in range,
        // through the loop (5 s) at a few pitches.
        for w in 0..WAVES.len() {
            for hz in [65.406, 261.6, 1046.5] {
                let mut rows = [Row::default(); ROWS];
                rows[0] = Row { wave: w, gain_db: 0.0, ..Row::default() };
                let x = play(rows, hz, (5.0 * RATE / 64.0) as usize);
                assert!(x.iter().all(|v| v.is_finite()), "{}", WAVES[w].name);
                let r = 20.0 * rms(&x[x.len() / 2..]).log10();
                let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
                assert!(r > -30.0 && r < -12.0, "{} at {hz}: {r} dB RMS", WAVES[w].name);
                assert!(peak < 1.0, "{} at {hz}: peak {peak}", WAVES[w].name);
            }
        }
    }

    /// A row plays its wave at the note, moved by its Pitch: the Sine at C1,
    /// played at A3 and a fifth up, sounds at those pitches.
    #[test]
    fn pitch_follows_the_note_and_the_knob() {
        let mut rows = [Row::default(); ROWS];
        rows[0] = row("Triton Sine-JP");
        let x = play(rows, 220.0, 200);
        assert!((loudest(&x[6000..], 200.0, 240.0, 0.5) - 220.0).abs() < 1.0);
        rows[0].pitch = crate::pitch::position(7.0);
        let x = play(rows, 220.0, 200);
        let fifth = 220.0 * (7.0f32 / 12.0).exp2();
        assert!((loudest(&x[6000..], 310.0, 350.0, 0.5) - fifth).abs() < 1.0);
    }

    /// Energy between the harmonics of `f0` (more than a quarter of the way to
    /// the next), where folded harmonics land, as a share of the whole: a
    /// Hann-windowed DFT on a grid an eighth of `f0` apart, up to 20 kHz.
    fn inharmonic_share(x: &[f32], f0: f32) -> f32 {
        let n = x.len();
        let w: Vec<f32> = (0..n)
            .map(|j| x[j] * (0.5 - 0.5 * (2.0 * std::f32::consts::PI * j as f32 / n as f32).cos()))
            .collect();
        let (mut between, mut total) = (0.0f32, 0.0f32);
        let mut k = 1;
        while k as f32 * f0 / 8.0 < 20_000.0 {
            let f = k as f32 * f0 / 8.0;
            let step = 2.0 * std::f32::consts::PI * f / RATE;
            let (mut re, mut im) = (0.0f32, 0.0f32);
            for (j, v) in w.iter().enumerate() {
                re += v * (step * j as f32).cos();
                im += v * (step * j as f32).sin();
            }
            let e = re * re + im * im;
            total += e;
            if (k % 8).min(8 - k % 8) >= 2 {
                between += e;
            }
            k += 1;
        }
        between / total
    }

    /// High notes don't alias: a saw played four and a half octaves above its
    /// root (between two levels, the worst case) keeps its energy on its
    /// harmonics; read from level 0 alone, it wouldn't.
    #[test]
    fn high_notes_stay_clean() {
        let mut rows = [Row::default(); ROWS];
        rows[0] = row("Jade Syn Saw 1");
        let hz = 65.406 * 16.0 * 1.4;
        let x = play(rows, hz, 300);
        let share = inharmonic_share(&x[8000..16192], hz);
        assert!(share < 0.003, "{share}");
        // The same note from level 0: harmonics fold all over.
        let w = rows[0].wave;
        let step = rows[0].step(hz, RATE);
        let start = WAVES[w].loop_start as f64;
        let raw: Vec<f32> = (0..8192).map(|j| romplelib::read(w, 0, start + j as f64 * step % 20_000.0)).collect();
        assert!(inharmonic_share(&raw, hz) > 10.0 * share);
    }

    /// The low-pass takes the top off; full resonance whistles at its cutoff
    /// and stays bounded; the high-pass takes the bottom off.
    #[test]
    fn filters_cut_and_whistle() {
        let mut rows = [Row::default(); ROWS];
        rows[0] = row("Jade Syn Saw 1");
        let open = play(rows, 110.0, 300);
        rows[0].lp_hz = 400.0;
        let closed = play(rows, 110.0, 300);
        // Its slope (where the highs are) falls far more than its level.
        let slope = |x: &[f32]| rms(&x.windows(2).map(|p| p[1] - p[0]).collect::<Vec<_>>());
        assert!(slope(&closed[8000..]) < 0.25 * slope(&open[8000..]));
        assert!(rms(&closed[8000..]) > 0.5 * rms(&open[8000..]));
        rows[0].lp_res = 1.0;
        rows[0].lp_hz = 1500.0;
        let whistle = play(rows, 110.0, 300);
        assert!(whistle.iter().all(|v| v.is_finite() && v.abs() < 4.0));
        assert!((loudest(&whistle[8000..], 1000.0, 2000.0, 5.0) - 1500.0).abs() < 60.0);
        let mut rows = [Row::default(); ROWS];
        rows[0] = row("Jade Syn Saw 1");
        rows[0].hp_hz = 2000.0;
        let thin = play(rows, 110.0, 300);
        assert!((loudest(&thin[8000..], 100.0, 4000.0, 10.0)) > 1500.0);
    }

    /// Centred rows have no side; a row panned hard is all one side, as loud
    /// (in power) as centred; two rows panned apart come out on their sides.
    #[test]
    fn pan_is_constant_power() {
        let mut rows = [Row::default(); ROWS];
        rows[0] = row("Jade Fat Square");
        let (mid, side) = play_ms(rows, 110.0, 100);
        assert!(side.iter().all(|s| *s == 0.0));
        let centre: f32 = mid.iter().map(|m| 2.0 * m * m).sum();
        rows[0].pan = -1.0;
        let (mid, side) = play_ms(rows, 110.0, 100);
        let (l, r): (Vec<f32>, Vec<f32>) = mid.iter().zip(&side).map(|(m, s)| (m + s, m - s)).unzip();
        assert!(r.iter().all(|v| v.abs() < 1e-6));
        let hard: f32 = l.iter().map(|v| v * v).sum();
        assert!((hard / centre - 1.0).abs() < 1e-3, "{}", hard / centre);
        rows[0].pan = 0.3;
        rows[1] = Row { pan: -0.3, ..rows[0] };
        rows[1].wave = row("Triton Sine-JP").wave;
        let (_, side) = play_ms(rows, 110.0, 100);
        assert!(rms(&side[3000..]) > 0.01);
        assert!(RompleSettings { mode: MODE_ROMPLE, fader: 1.0, rows }.panned());
    }

    /// The four rows add, each at its own gain.
    #[test]
    fn rows_add() {
        let mut one = [Row::default(); ROWS];
        one[0] = row("Jade Fat Square");
        let a = play(one, 110.0, 200);
        let mut two = one;
        two[3] = one[0];
        let b = play(two, 110.0, 200);
        for (x, y) in a.iter().zip(&b).skip(100) {
            assert!((2.0 * x - y).abs() < 1e-4);
        }
    }
}
