//! The polyphonic engine: eight copies of the Faust voice, note
//! allocation, the modulators (modulation.rs: each voice runs its own
//! envelopes and LFOs and moves each knob its own way, once a block; and
//! the wavetables' paths and LFO Z's vibrato), and mixing. No nih-plug
//! types here, so it can be tested (and later reused) on its own.

use std::sync::Arc;


use crate::modulation::{self, EnvState, Fields, LfoState, NoteClock, PathState, SourceValues, SOURCE_COUNT, TARGETS};
use crate::params::{SynthParams, Targets, VoiceSlots};
use crate::scope::{LiveBlock, LiveScope, MOVING, OUTPUTS, RIGHT};
pub use crate::voice::MAX_BLOCK;
use crate::voice::{Unison, VoiceUnit};

pub const NUM_VOICES: usize = 8;
/// The voice mono mode plays.
const MONO: usize = 0;

/// Notes held in mono mode, newest last (last-note priority). Fixed size,
/// so the audio thread never allocates; the oldest note drops off if
/// more than this many are held.
#[derive(Default)]
struct NoteStack {
    notes: [u8; 16],
    len: usize,
}

impl NoteStack {
    fn push(&mut self, note: u8) {
        self.remove(note);
        if self.len == self.notes.len() {
            self.notes.copy_within(1.., 0);
            self.len -= 1;
        }
        self.notes[self.len] = note;
        self.len += 1;
    }
    fn remove(&mut self, note: u8) {
        if let Some(i) = self.notes[..self.len].iter().position(|&n| n == note) {
            self.notes.copy_within(i + 1..self.len, i);
            self.len -= 1;
        }
    }
    fn last(&self) -> Option<u8> {
        self.notes[..self.len].last().copied()
    }
    fn clear(&mut self) {
        self.len = 0;
    }
}

/// Equal-tempered pitch of a MIDI note (A4 = 440 Hz).
pub fn note_freq(note: u8) -> f32 {
    440.0 * 2f32.powf((note as f32 - 69.0) / 12.0)
}

/// A released voice whose output stays below this for `FREE_AFTER` blocks
/// is considered finished and stops being computed.
const SILENCE: f32 = 1e-5;
const FREE_AFTER: u32 = 32;

/// The mod wheel and aftertouch, as the modulators see them, follow their
/// controllers over this long, so their 128 steps don't zip.
const CONTROLLER_S: f32 = 0.012;

struct Voice {
    dsp: VoiceUnit,
    channel: u8,
    note: u8,
    freq: f32,
    started: u64,
    gated: bool,
    active: bool,
    quiet_blocks: u32,
    /// Its envelopes (A, B, C), LFOs (X, Y, Z) and wavetable paths (I, II),
    /// the sources' values last block, and where they put each knob (its
    /// travel, for the panel; and its plain value).
    envs: [EnvState; 3],
    lfos: [LfoState; 3],
    paths: [PathState; 2],
    sources: SourceValues,
    moved: [f32; modulation::COUNT],
    plain: [f32; modulation::COUNT],
    clock: NoteClock,
    velocity: f32,
    /// Polyphonic pressure on this voice's key, and the aftertouch it feels (smoothed).
    poly_pressure: f32,
    touch: f32,
    /// The key in semitones (gliding with the portamento), for key tracking.
    key: f32,
    key_target: f32,
    /// The note started since the last block (see `render`).
    fresh: bool,
}

pub struct Engine {
    voices: Vec<Voice>,
    slots: VoiceSlots,
    clock: u64,
    rng: u32,
    /// Last channel pressure, the starting aftertouch for new notes.
    pressure: f32,
    /// Every output of the voice being computed: the voice, then the
    /// panel's taps and moving values.
    outputs: [[f32; MAX_BLOCK]; OUTPUTS],
    /// The newest voice's taps and moving values go here, for the editor.
    live: Option<Arc<LiveScope>>,
    scope_voice: Option<usize>,
    sample_rate: f32,
    /// Portamento seconds; 0 = polyphonic.
    glide: f32,
    held: NoteStack,
    /// The song position in beats, for the synced LFO: the host's while
    /// it plays, otherwise counted on at the tempo.
    beat_clock: f64,
    /// How far each source moves each knob, each knob's own (plain) value,
    /// and the modulators' settings.
    depths: Box<[[f32; SOURCE_COUNT]; modulation::COUNT]>,
    base: [f32; modulation::COUNT],
    fields: Fields,
    /// The mod wheel as the modulators see it (smoothed), and where it's going.
    wheel: f32,
    wheel_target: f32,
    tempo: f64,
}

impl Engine {
    pub fn new(slots: VoiceSlots) -> Self {
        let voices = (0..NUM_VOICES)
            .map(|i| Voice {
                dsp: VoiceUnit::default(),
                channel: 0,
                note: 0,
                freq: 0.0,
                started: 0,
                gated: false,
                active: false,
                quiet_blocks: 0,
                envs: Default::default(),
                lfos: std::array::from_fn(|l| LfoState::new(1 + 97 * i as u32 + 7919 * l as u32)),
                paths: Default::default(),
                sources: [0.0; SOURCE_COUNT],
                moved: [0.0; modulation::COUNT],
                plain: [0.0; modulation::COUNT],
                clock: NoteClock::default(),
                velocity: 0.0,
                poly_pressure: 0.0,
                touch: 0.0,
                key: 60.0,
                key_target: 60.0,
                fresh: false,
            })
            .collect();
        let base = std::array::from_fn(|t| slots.mod_travel[t].min);
        let depths = Box::new(std::array::from_fn(|t| std::array::from_fn(|s| modulation::default_depth(t, s))));
        Self { voices, slots, clock: 0, rng: 0x9E37_79B9, pressure: 0.0,
               outputs: [[0.0; MAX_BLOCK]; OUTPUTS], live: None, scope_voice: None, sample_rate: 48_000.0,
               glide: 0.0, held: NoteStack::default(), beat_clock: 0.0,
               depths, base, fields: Fields::default(),
               wheel: 0.0, wheel_target: 0.0, tempo: 120.0 }
    }

    /// Every parameter as `params` has it: the Faust controls (the
    /// modulators' own among them) and the depths (the plugin does this
    /// each block; tests once).
    pub fn load(&mut self, params: &SynthParams) {
        for (index, value) in params.faust_values() {
            self.set_param(index, value);
        }
        for t in 0..modulation::COUNT {
            for s in 0..SOURCE_COUNT {
                self.depths[t][s] = params.depth(t, s);
            }
        }
    }

    /// Source `s`'s depth on knob `t` (modulation::TARGETS, SOURCES).
    pub fn set_depth(&mut self, t: usize, s: usize, depth: f32) {
        self.depths[t][s] = depth;
    }

    /// Set one parameter by id, in plain units: a Faust control (menus by
    /// index, switches 0/1), or a depth ("mod.filter_cutoff.x"). For tests
    /// and tools; the plugin goes through `load`.
    pub fn set_by_id(&mut self, params: &SynthParams, id: &str, value: f32) {
        if let Some((t, s)) = modulation::parse_depth_id(id) {
            return self.set_depth(t, s, value);
        }
        let targets = params.faust_index(id).unwrap_or_else(|| panic!("no parameter '{id}'"));
        self.set_param(targets, value);
        // Envelope B's depth on the cutoff is a Faust control (its fader).
        if id == modulation::ENV_B_DEPTH {
            self.depths[modulation::CUTOFF][modulation::ENV_B] = value;
        }
    }

    /// Where the newest voice's taps and moving values are copied (for the
    /// editor's live screens).
    pub fn set_live_scope(&mut self, live: Arc<LiveScope>) {
        self.live = Some(live);
    }

    pub fn init(&mut self, sample_rate: f32) {
        self.sample_rate = sample_rate;
        let slot = self.slots.slot;
        for (i, v) in self.voices.iter_mut().enumerate() {
            v.dsp.init(sample_rate, &self.slots);
            // Each voice's identity for Vintage's per-voice offsets.
            v.dsp.set(slot, (i + 1) as f32);
            v.active = false;
            v.gated = false;
        }
    }

    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.dsp.instance_clear();
            v.dsp.set(self.slots.gate, 0.0);
            v.active = false;
            v.gated = false;
        }
    }

    /// Set a shared (non-voice) Faust control on every voice. A modulatable
    /// knob's value is its modulators' starting point; playing voices get it
    /// moved, in `render`.
    pub fn set_param(&mut self, param: Targets, value: f32) {
        if let Some(t) = param.modulated {
            self.base[t as usize] = value;
        }
        if let Some(f) = param.field {
            self.fields.0[f as usize] = value;
        }
        let unison = (param == self.slots.unison).then(|| Unison::from_value(value));
        for v in &mut self.voices {
            v.dsp.set(param, value);
            if let Some(mode) = unison {
                v.dsp.unison = mode;
            }
        }
    }

    /// Portamento time in seconds (from the plugin's parameter, every
    /// block). 0 = polyphonic; above 0 = mono (one voice, last-note
    /// priority) with SH-101-style auto glide: only overlapping (legato)
    /// notes glide, over that time; detached notes start on pitch.
    pub fn set_portamento(&mut self, seconds: f32) {
        if (seconds > 0.0) != self.is_mono() {
            self.held.clear();
        }
        self.glide = seconds;
    }

    /// The host's tempo and, while it plays, its position in beats, for
    /// the synced LFO; call before rendering each block of `samples`.
    /// Stopped (or without a position), the clock counts on at the tempo,
    /// so a synced LFO keeps moving.
    pub fn set_transport(&mut self, tempo: f64, playing_at: Option<f64>, samples: usize) {
        let tempo = if tempo > 0.0 { tempo } else { 120.0 };
        self.beat_clock = match playing_at {
            Some(beats) => beats,
            None => self.beat_clock + samples as f64 * tempo / 60.0 / self.sample_rate as f64,
        };
        self.tempo = tempo;
    }

    fn is_mono(&self) -> bool {
        self.glide > 0.0
    }

    pub fn note_on(&mut self, channel: u8, note: u8, velocity: f32) {
        if !self.is_mono() {
            let i = self.pick_voice();
            return self.start_voice(i, channel, note, velocity, 0.0);
        }
        self.held.push(note);
        if self.voices[MONO].gated {
            // Legato: glide to the new note without restarting anything.
            self.retune_mono(channel, note);
        } else {
            // Auto glide (SH-101 style): a detached note starts on pitch.
            self.start_voice(MONO, channel, note, velocity, 0.0);
        }
    }

    /// Start voice `i` on a note: a fresh gate edge restarts the envelopes.
    fn start_voice(&mut self, i: usize, channel: u8, note: u8, velocity: f32, glide: f32) {
        self.clock += 1;
        let slots = self.slots;
        let freq = self.freq(note);
        let seed = self.random();
        let fields = self.fields;
        let v = &mut self.voices[i];
        // The envelopes start from wherever they are (a stolen voice's), the
        // LFOs restart unless they're free, the wavetables' paths start over.
        for (e, env) in v.envs.iter_mut().enumerate() {
            env.note_on(&fields.env(e), &v.clock);
        }
        for (l, lfo) in v.lfos.iter_mut().enumerate() {
            lfo.note_on(&fields.lfo(l));
        }
        v.paths.iter_mut().for_each(PathState::note_on);
        v.clock = NoteClock { gated: true, t_on: 0.0, t_off: 0.0 };
        v.velocity = velocity;
        v.poly_pressure = 0.0;
        v.key_target = note as f32;
        v.key = note as f32;
        v.fresh = true;

        // The envelope starts on a rising gate edge. A voice that's still
        // gated (stolen) needs one sample of gate-off first.
        if v.gated {
            v.dsp.set(slots.gate, 0.0);
            let mut one = [[0.0f32; 1]; OUTPUTS];
            v.dsp.compute(&mut one.each_mut().map(|o| &mut o[..]));
        }
        v.dsp.set(slots.glide, glide);
        v.dsp.set(slots.freq, freq);
        v.freq = freq;
        v.dsp.set(slots.gain, velocity);
        v.dsp.set(slots.seed, seed);
        v.dsp.set(slots.gate, 1.0);
        v.channel = channel;
        v.note = note;
        v.started = self.clock;
        v.gated = true;
        v.active = true;
        v.quiet_blocks = 0;
        self.scope_voice = Some(i);
    }

    /// Mono: move the sounding voice to `note`, gliding, gate untouched.
    fn retune_mono(&mut self, channel: u8, note: u8) {
        let (glide, freq) = (self.glide, self.freq(note));
        let slots = self.slots;
        let v = &mut self.voices[MONO];
        v.dsp.set(slots.glide, glide);
        v.dsp.set(slots.freq, freq);
        v.freq = freq;
        v.key_target = note as f32;
        v.channel = channel;
        v.note = note;
        self.scope_voice = Some(MONO);
    }

    pub fn note_off(&mut self, channel: u8, note: u8) {
        let slots = self.slots;
        if self.is_mono() {
            self.held.remove(note);
            let mono = &self.voices[MONO];
            if mono.gated && mono.note == note {
                match self.held.last() {
                    // Back to the most recent note still held.
                    Some(previous) => self.retune_mono(channel, previous),
                    None => {
                        let fields = self.fields;
                        let mono = &mut self.voices[MONO];
                        mono.dsp.set(slots.gate, 0.0);
                        mono.gated = false;
                        release(mono, &fields);
                    }
                }
            }
        }
        // Poly voices (and any still held from before switching to mono).
        let skip = if self.is_mono() { Some(MONO) } else { None };
        let fields = self.fields;
        for (_, v) in self.voices.iter_mut().enumerate()
            .filter(|(i, v)| Some(*i) != skip && v.gated && v.channel == channel && v.note == note)
        {
            v.dsp.set(slots.gate, 0.0);
            v.gated = false;
            release(v, &fields);
        }
    }

    /// Bend position -1..1; what it does is the voice's Bend Mode.
    pub fn pitch_bend(&mut self, amount: f32) {
        self.set_param(self.slots.bend, amount.clamp(-1.0, 1.0));
    }

    /// Mod wheel position 0..1: the Mod Wheel source.
    pub fn mod_wheel(&mut self, amount: f32) {
        self.wheel_target = amount.clamp(0.0, 1.0);
    }

    /// Channel pressure 0..1: every voice.
    pub fn channel_pressure(&mut self, amount: f32) {
        self.pressure = amount.clamp(0.0, 1.0);
    }

    /// Polyphonic pressure 0..1: only the voice(s) playing that note.
    pub fn poly_pressure(&mut self, channel: u8, note: u8, amount: f32) {
        for v in self.voices.iter_mut().filter(|v| v.gated && v.channel == channel && v.note == note) {
            v.poly_pressure = amount.clamp(0.0, 1.0);
        }
    }

    /// Run voice `i`'s modulators for the `n` samples about to be rendered,
    /// and move its knobs: each advances to the block's end, and the voice
    /// draws a line there over the block. Then its wavetables' paths and
    /// LFO Z's vibrato.
    fn modulate(&mut self, i: usize, n: usize) {
        let dt = n as f32 / self.sample_rate;
        let follow = 1.0 - (-dt / CONTROLLER_S).exp();
        let (glide, tempo, beats, wheel) = (self.glide, self.tempo, self.beat_clock, self.wheel);
        let (slots, depths, base, pressure, fields) = (&self.slots, &self.depths, &self.base, self.pressure, &self.fields);
        let v = &mut self.voices[i];
        if v.clock.gated {
            v.clock.t_on += dt;
        } else {
            v.clock.t_off += dt;
        }
        // The key glides as the pitch does (voice.lib: a third of the glide time per e-fold).
        v.key = if glide > 0.0 { v.key + (v.key_target - v.key) * (1.0 - (-3.0 * dt / glide).exp()) } else { v.key_target };
        v.touch += (pressure.max(v.poly_pressure) - v.touch) * follow;

        // The sources. The LFOs' rates are knobs the sources move too: by
        // last block's values (so an LFO can move its own rate).
        let mut src = v.sources;
        for e in 0..3 {
            src[modulation::ENV_A + e] = v.envs[e].level(&fields.env(e), &v.clock);
        }
        src[modulation::WHEEL] = wheel;
        src[modulation::TOUCH] = v.touch;
        src[modulation::KEY] = (v.key - 60.0) / 60.0;
        src[modulation::VELOCITY] = v.velocity;
        let moved = |t: usize, src: &SourceValues| {
            let (travel, octaves) = modulation::shift(&TARGETS[t], &depths[t], src);
            modulation::apply(&TARGETS[t], &slots.mod_travel[t], base[t], travel, octaves)
        };
        // A synced rate steps through the divisions as far as the sources
        // move the knob: (cycles a second, the cycle's beats when synced).
        let rate = |t: usize, hz: f32, sync: Option<usize>, src: &SourceValues| -> (f64, Option<f64>) {
            let (plain, travel) = moved(t, src);
            match sync {
                Some(d) => {
                    let shift = travel - slots.mod_travel[t].normalize(base[t]);
                    let beats = modulation::DIVISIONS[modulation::shifted_division(d, shift)].0;
                    (tempo / 60.0 / beats, Some(beats))
                }
                None if depths[t].iter().all(|d| *d == 0.0) => (hz as f64, None),
                None => (plain as f64, None),
            }
        };
        for l in 0..3 {
            let s = fields.lfo(l);
            let (cycles, beats_long) = rate(modulation::LFO_RATES[l], s.hz, s.sync.then_some(s.division), &v.sources);
            let locked = beats_long.filter(|_| s.free).map(|len| (beats, len));
            src[modulation::LFO_X + l] = v.lfos[l].step(s.shape, cycles, dt, locked);
        }
        v.sources = src;

        for t in 0..modulation::COUNT {
            let (plain, travel) = moved(t, &src);
            v.dsp.set(slots.mod_targets[t], plain);
            v.moved[t] = travel;
            v.plain[t] = plain;
        }

        // Each wavetable's path follows envelope A, bouncing at its Speed.
        let stage = fields.env(modulation::ENV_A).stage(&v.clock);
        for slot in 0..2 {
            let t = modulation::WT_SPEEDS[slot];
            let (round_trips, _) = rate(t, v.plain[t], fields.speed_sync(slot), &src);
            let path = v.paths[slot].step(stage, round_trips, dt);
            v.dsp.set(slots.paths[slot][0], path.morph);
            v.dsp.set(slots.paths[slot][1], path.fade);
        }
        // LFO Z on both oscillators' pitch, as far as its Mode lets it.
        let (cents, mode) = fields.vibrato();
        let amount = match mode {
            0 => 1.0,
            1 => wheel,
            _ => v.touch,
        };
        v.dsp.set(slots.vibrato, src[modulation::LFO_Z] * cents * amount / 100.0);
    }

    /// Render up to MAX_BLOCK samples of the voices' mix, both sides averaged
    /// (the tests' measure; the same as either side unless unison spreads),
    /// into `out` (overwritten).
    pub fn render(&mut self, out: &mut [f32]) {
        let mut right = [0.0; MAX_BLOCK];
        let n = out.len().min(MAX_BLOCK);
        self.render_stereo(out, &mut right[..n]);
        out[..n].iter_mut().zip(&right[..n]).for_each(|(l, r)| *l = 0.5 * (*l + r));
    }

    /// Render up to MAX_BLOCK samples of the voices' mix into `left` and
    /// `right` (overwritten, not summed; the same length).
    pub fn render_stereo(&mut self, out: &mut [f32], right: &mut [f32]) {
        let n = out.len().min(MAX_BLOCK);
        out[..n].fill(0.0);
        right[..n].fill(0.0);
        if n == 0 {
            return;
        }
        self.wheel += (self.wheel_target - self.wheel) * (1.0 - (-(n as f32) / self.sample_rate / CONTROLLER_S).exp());
        // The Orthogonals' sets are decoded as soon as they're chosen, before any note.
        self.voices[0].dsp.want_samples();
        for i in 0..NUM_VOICES {
            if !self.voices[i].active {
                continue;
            }
            // A new note's first sample plays at its modulators' starting
            // point (the knobs jump there on note-on), and the line to the
            // block's end starts from it. Otherwise the note would start a
            // block into its envelopes.
            let from = if std::mem::take(&mut self.voices[i].fresh) {
                self.modulate(i, 0);
                self.voices[i].dsp.compute(&mut self.outputs.each_mut().map(|o| &mut o[..1]));
                1
            } else {
                0
            };
            if from < n {
                self.modulate(i, n - from);
                self.voices[i].dsp.compute(&mut self.outputs.each_mut().map(|o| &mut o[from..n]));
            }
            let v = &mut self.voices[i];
            let [buf, osc1, osc2, moving @ ..] = &self.outputs;
            if let (Some(live), Some(true)) = (&self.live, self.scope_voice.map(|s| s == i)) {
                let moving: [f32; MOVING] = std::array::from_fn(|k| moving[k][n - 1]);
                live.push(LiveBlock { osc1: &osc1[..n], osc2: &osc2[..n], moving, moved: v.moved,
                                      ortho: v.dsp.ortho_positions(), sources: v.sources,
                                      paths: v.paths.map(|p| p.now()), note_hz: v.freq, sample_rate: self.sample_rate });
            }
            let mut peak = 0.0f32;
            for (o, s) in out[..n].iter_mut().zip(buf[..n].iter()) {
                *o += *s;
                peak = peak.max(s.abs());
            }
            for (o, s) in right[..n].iter_mut().zip(self.outputs[RIGHT][..n].iter()) {
                *o += *s;
                peak = peak.max(s.abs());
            }
            if !v.gated && peak < SILENCE {
                v.quiet_blocks += 1;
                if v.quiet_blocks >= FREE_AFTER {
                    v.active = false;
                }
            } else {
                v.quiet_blocks = 0;
            }
        }
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// Uniform 0..1 from a xorshift generator (per-note randomness).
    fn random(&mut self) -> f32 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.rng = x;
        (x >> 8) as f32 / (1u32 << 24) as f32
    }

    fn freq(&self, note: u8) -> f32 {
        note_freq(note)
    }

    /// Free voice first, then the oldest released one, then the oldest.
    fn pick_voice(&self) -> usize {
        let oldest = |pred: &dyn Fn(&Voice) -> bool| {
            self.voices
                .iter()
                .enumerate()
                .filter(|(_, v)| pred(v))
                .min_by_key(|(_, v)| v.started)
                .map(|(i, _)| i)
        };
        oldest(&|v| !v.active)
            .or_else(|| oldest(&|v| !v.gated))
            .or_else(|| oldest(&|_| true))
            .expect("at least one voice")
    }
}

/// A voice's note ends: its envelopes start their release.
fn release(v: &mut Voice, fields: &Fields) {
    for (e, env) in v.envs.iter_mut().enumerate() {
        env.note_off(&fields.env(e), &v.clock);
    }
    v.clock.gated = false;
    v.clock.t_off = 0.0;
}

/// Basic peak limiter for the master output: instant attack, exponential
/// release. The envelope never falls below the current sample's level, so
/// the output can't exceed the ceiling.
pub struct Limiter {
    ceiling: f32,
    release: f32,
    env: f32,
}

impl Default for Limiter {
    fn default() -> Self {
        Self::new()
    }
}

impl Limiter {
    pub const CEILING_DB: f32 = -1.5;
    pub const RELEASE_S: f32 = 0.05;

    pub fn new() -> Self {
        Self { ceiling: 10f32.powf(Self::CEILING_DB / 20.0), release: 0.0, env: 0.0 }
    }

    pub fn init(&mut self, sample_rate: f32) {
        self.release = (-1.0 / (Self::RELEASE_S * sample_rate)).exp();
        self.env = 0.0;
    }

    /// A stereo pair, reduced together so that the image holds.
    pub fn process_stereo(&mut self, left: f32, right: f32) -> (f32, f32) {
        if !left.is_finite() || !right.is_finite() {
            return (0.0, 0.0);
        }
        self.env = left.abs().max(right.abs()).max(self.env * self.release);
        if self.env > self.ceiling {
            let scale = self.ceiling / self.env;
            (left * scale, right * scale)
        } else {
            (left, right)
        }
    }

    pub fn process(&mut self, x: f32) -> f32 {
        // A NaN or infinity would poison the envelope (and the output)
        // for good; drop it instead.
        if !x.is_finite() {
            return 0.0;
        }
        self.env = x.abs().max(self.env * self.release);
        if self.env > self.ceiling {
            x * self.ceiling / self.env
        } else {
            x
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::SynthParams;

    fn engine() -> (Engine, SynthParams) {
        let params = SynthParams::from_faust();
        let mut e = Engine::new(params.slots());
        e.init(48_000.0);
        e.load(&params);
        (e, params)
    }

    fn run(e: &mut Engine, blocks: usize) -> (f32, f32, bool) {
        let (mut peak, mut energy, mut bad) = (0.0f32, 0.0f32, false);
        let mut buf = [0.0; MAX_BLOCK];
        for _ in 0..blocks {
            e.render(&mut buf);
            for s in buf {
                bad |= !s.is_finite();
                peak = peak.max(s.abs());
                energy += s * s;
            }
        }
        (peak, (energy / (blocks * MAX_BLOCK) as f32).sqrt(), bad)
    }

    #[test]
    fn silent_until_played() {
        let (mut e, _) = engine();
        let (peak, _, bad) = run(&mut e, 100);
        assert!(!bad);
        assert_eq!(peak, 0.0);
    }

    #[test]
    fn chord_sounds_and_releases() {
        let (mut e, _) = engine();
        for n in [48, 52, 55, 59] {
            e.note_on(0, n, 0.8);
        }
        let (peak, rms, bad) = run(&mut e, 750); // 1 s
        assert!(!bad);
        assert!(rms > 0.01 && peak < 4.0, "rms {rms}, peak {peak}");
        assert_eq!(e.active_voices(), 4);

        for n in [48, 52, 55, 59] {
            e.note_off(0, n);
        }
        run(&mut e, 3000); // 4 s, well past the release
        assert_eq!(e.active_voices(), 0, "released voices should be freed");
    }

    #[test]
    fn unison_keeps_level_and_randomizes_phase() {
        let (mut e, params) = engine();
        let on = params.faust_index("unison.mode").unwrap();
        let random = params.faust_index("unison.random_phase").unwrap();
        // Both oscillators: II defaults to silent.
        e.set_param(params.faust_index("mix.balance").unwrap(), 0.5);

        let level = |e: &mut Engine, unison: f32| {
            e.set_param(on, unison);
            e.note_on(0, 45, 0.8);
            let (_, rms, bad) = run(e, 375);
            e.note_off(0, 45);
            run(e, 3000);
            assert!(!bad);
            rms
        };
        let single = level(&mut e, 0.0);
        for (mode, name) in [(1.0, "U5"), (2.0, "U7")] {
            let ratio_db = 20.0 * (level(&mut e, mode) / single).log10();
            assert!(ratio_db.abs() < 4.0, "{name} changed level by {ratio_db:.1} dB");
        }

        // With random phase on, two hits of the same note start differently.
        e.set_param(random, 1.0);
        let mut first = [0.0; MAX_BLOCK];
        let mut second = [0.0; MAX_BLOCK];
        e.note_on(0, 45, 0.8);
        e.render(&mut first);
        e.note_off(0, 45);
        run(&mut e, 3000);
        e.note_on(0, 45, 0.8);
        e.render(&mut second);
        assert_ne!(first, second);
    }

    /// `blocks` blocks of both sides.
    fn run_stereo(e: &mut Engine, blocks: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut left, mut right) = (Vec::new(), Vec::new());
        for _ in 0..blocks {
            let (mut l, mut r) = ([0.0; MAX_BLOCK], [0.0; MAX_BLOCK]);
            e.render_stereo(&mut l, &mut r);
            left.extend_from_slice(&l);
            right.extend_from_slice(&r);
        }
        (left, right)
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|s| s * s).sum::<f32>() / x.len() as f32).sqrt()
    }

    /// The correlation of the two sides (1: the same, 0: unrelated).
    fn correlation(l: &[f32], r: &[f32]) -> f32 {
        let lr: f32 = l.iter().zip(r).map(|(a, b)| a * b).sum();
        lr / (rms(l) * rms(r) * l.len() as f32)
    }

    /// A held note on a bright saw (filter open), Unison as given.
    fn unison_note(mode: f32, spread: f32, eco: bool) -> (Vec<f32>, Vec<f32>) {
        let (mut e, params) = open_engine();
        set(&mut e, &params, "unison.mode", mode);
        set(&mut e, &params, "unison.spread", spread);
        set(&mut e, &params, "unison.detune", 96.0);
        set(&mut e, &params, "unison.eco", eco as i32 as f32);
        e.note_on(0, 45, 0.8);
        run_stereo(&mut e, 1500)
    }

    #[test]
    fn unison_spreads_into_stereo() {
        for (mode, spread, stereo) in [(0.0, 127.0, false), (2.0, 0.0, false), (1.0, 64.0, true), (2.0, 127.0, true)] {
            let (l, r) = unison_note(mode, spread, false);
            let (l, r) = (&l[24_000..], &r[24_000..]);
            let c = correlation(l, r);
            assert!(l.iter().all(|s| s.is_finite()) && rms(l) > 0.01);
            match stereo {
                false => assert_eq!(l, r, "mode {mode}, spread {spread} should be mono"),
                true => assert!(c < 0.9, "mode {mode}, spread {spread}: correlation {c:.2}"),
            }
            // Spreading keeps the level within a few dB of one copy alone.
            let one = rms(&unison_note(0.0, 0.0, false).0[24_000..]);
            let db = 20.0 * ((rms(l) + rms(r)) / 2.0 / one).log10();
            println!("mode {mode}, spread {spread}: correlation {c:.2}, {db:+.1} dB against no unison");
            assert!(db.abs() < 4.0, "mode {mode}, spread {spread}: {db:.1} dB");
        }
    }

    /// The right side starts from the left's state when the copies first
    /// spread, so a voice's two sides don't part with a click.
    #[test]
    fn spreading_mid_note_carries_on() {
        let (mut e, params) = open_engine();
        set(&mut e, &params, "unison.mode", 2.0);
        set(&mut e, &params, "unison.spread", 0.0);
        e.note_on(0, 45, 0.8);
        let (l, r) = run_stereo(&mut e, 300);
        assert_eq!(l, r);
        set(&mut e, &params, "unison.spread", 1.0);
        let (l, r) = run_stereo(&mut e, 1);
        let apart = l.iter().zip(&r).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        println!("first spread block: sides {apart:.5} apart (rms {:.3})", rms(&l));
        assert!(apart < 0.02 * rms(&l) * 4.0, "the sides jump apart by {apart}");
    }

    /// Eco's side copies, played from snapshots of the centre, sound like the
    /// copies themselves: as loud, as wide, still detuned against the centre.
    #[test]
    fn eco_sounds_like_unison() {
        let (l, r) = unison_note(2.0, 64.0, false);
        let (el, er) = unison_note(2.0, 64.0, true);
        let late = |x: &[f32]| x[24_000..].to_vec();
        let (l, r, el, er) = (late(&l), late(&r), late(&el), late(&er));
        assert!(el.iter().chain(&er).all(|s| s.is_finite()));
        for (a, b, side) in [(&l, &el, "left"), (&r, &er, "right")] {
            let db = 20.0 * (rms(b) / rms(a)).log10();
            assert!(db.abs() < 1.5, "Eco's {side} is {db:.1} dB from the copies'");
        }
        let (c, ec) = (correlation(&l, &r), correlation(&el, &er));
        println!("Eco: left {:+.2} dB, right {:+.2} dB; correlation {c:.2} -> {ec:.2}",
                 20.0 * (rms(&el) / rms(&l)).log10(), 20.0 * (rms(&er) / rms(&r)).log10());
        assert!((c - ec).abs() < 0.2, "correlation {c:.2} without Eco, {ec:.2} with");
        // Still beating: the level moves as it does without Eco (one wide
        // copy would hold it steady).
        let wobble = |x: &[f32]| {
            let w: Vec<f32> = x.chunks(960).map(rms).collect();
            let mean = w.iter().sum::<f32>() / w.len() as f32;
            (w.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / w.len() as f32).sqrt() / mean
        };
        let (wo, we) = (wobble(&l), wobble(&el));
        println!("beating: {wo:.3} without Eco, {we:.3} with");
        assert!(we > 0.3 * wo, "Eco's beating ({we:.3}) is far below the copies' ({wo:.3})");
    }

    /// Worst case: 8 notes, unison on. Run with
    /// `cargo test --release -- --ignored --nocapture cpu`.
    #[test]
    #[ignore]
    fn cpu_worst_case() {
        let (mut e, params) = engine();
        // ABD_UNISON=0 measures without unison, ABD_UNISON=5 with U5.
        let copies = match std::env::var("ABD_UNISON").as_deref() {
            Ok("0") => 1,
            Ok("5") => 5,
            _ => 7,
        };
        let mode = match copies { 1 => 0.0, 5 => 1.0, _ => 2.0 };
        e.set_param(params.faust_index("unison.mode").unwrap(), mode);
        // ABD_SPREAD=<0..127> sets the Spread (default 64: stereo); ABD_ECO=1 plays Eco.
        let spread = std::env::var("ABD_SPREAD").ok().and_then(|s| s.parse().ok()).unwrap_or(64.0);
        e.set_param(params.faust_index("unison.spread").unwrap(), spread);
        let eco = std::env::var("ABD_ECO").as_deref() == Ok("1");
        e.set_param(params.faust_index("unison.eco").unwrap(), eco as i32 as f32);
        e.set_param(params.faust_index("mix.balance").unwrap(), 0.5);
        // ABD_OSC2=0 plays a Dual in Osc 2 as well; ABD_OSC1=1 a Wavetable in Osc 1.
        if std::env::var("ABD_OSC2").as_deref() == Ok("0") {
            e.set_param(params.faust_index("osc_2.mode").unwrap(), 0.0);
        }
        if std::env::var("ABD_OSC1").as_deref() == Ok("1") {
            e.set_param(params.faust_index("osc_1.mode").unwrap(), 1.0);
        }
        // ABD_ORTHO=1 plays an Orthogonal in Osc 1, ABD_ORTHO=2 in both slots.
        if let Ok(slots) = std::env::var("ABD_ORTHO") {
            let bank = crate::ortho::bank::shared();
            for s in 1..=slots.parse::<usize>().unwrap_or(1) {
                e.set_param(params.faust_index(&format!("osc_{s}.mode")).unwrap(), 3.0);
                for id in ["top", "bottom"] {
                    let k = (unsafe { params.ptr(&format!("ortho_{s}.{id}")).unwrap().default_plain_value() }) as usize;
                    assert!(bank.wait_for(k, std::time::Duration::from_secs(20)));
                }
            }
        }
        // ABD_DUAL_ALGO=<index> measures a particular Dual algorithm.
        if let Some(algo) = std::env::var("ABD_DUAL_ALGO").ok().and_then(|a| a.parse::<f32>().ok()) {
            e.set_param(params.faust_index("dual_1.algorithm").unwrap(), algo);
            e.set_param(params.faust_index("dual_2.algorithm").unwrap(), algo);
        }
        // ABD_MODS=1: every knob moved by an LFO (Brown), envelope C and the
        // played sources.
        if std::env::var("ABD_MODS").is_ok() {
            e.set_by_id(&params, "lfo_x.shape", 5.0);
            for t in 0..modulation::COUNT {
                for s in [modulation::LFO_X, modulation::ENV_C, modulation::VELOCITY, modulation::TOUCH, modulation::WHEEL] {
                    e.set_depth(t, s, 0.05);
                }
            }
        }
        for n in 48..56 {
            e.note_on(0, n, 0.8);
        }
        let seconds: f32 = std::env::var("ABD_SECONDS").ok().and_then(|s| s.parse().ok()).unwrap_or(10.0);
        let blocks = (48_000.0 * seconds) as usize / MAX_BLOCK;
        let t = std::time::Instant::now();
        run(&mut e, blocks);
        let used = t.elapsed().as_secs_f32();
        println!("8 voices x {copies} unison (Spread {spread}{}): {:.1}% of one core in real time",
                 if eco { ", Eco" } else { "" }, 100.0 * used / seconds);
    }

    /// A sustained, filter-open chord on a saw; each `take` renders it afresh.
    fn open_engine() -> (Engine, SynthParams) {
        let (mut e, params) = engine();
        for (id, v) in [("mix.noise", 0.0), ("filter.cutoff", 8000.0), ("filter.env_b", 0.0),
                        ("drive.amount", 0.0), ("env_a.sustain", 1.0), ("env_a.sustain", 1.0)] {
            e.set_by_id(&params, id, v);
        }
        (e, params)
    }

    fn set(e: &mut Engine, params: &SynthParams, id: &str, v: f32) {
        e.set_by_id(&params, id, v);
    }

    #[test]
    fn stereo_limiter_holds_the_ceiling_and_the_image() {
        let mut l = Limiter::new();
        l.init(48_000.0);
        let ceiling = 10f32.powf(Limiter::CEILING_DB / 20.0);
        for i in 0..48_000 {
            let x = 4.0 * (i as f32 * 0.05).sin();
            let (a, b) = l.process_stereo(x, x * 0.5);
            assert!(a.abs() <= ceiling + 1e-6 && b.abs() <= ceiling + 1e-6);
            assert!((b - a * 0.5).abs() < 1e-5);
        }
    }

    /// One held note's output, as a sustained sine through an open filter.
    fn vintage_sine(e: &mut Engine, params: &SynthParams, vintage: f32, note: u8, blocks: usize) -> Vec<f32> {
        set(e, params, "vintage.amount", vintage);
        set(e, params, "dual_1.a", 0.0);
        set(e, params, "filter.cutoff", 18000.0);
        e.note_on(0, note, 0.8);
        run(e, 750); // past the attack
        let mut out = Vec::with_capacity(blocks * MAX_BLOCK);
        let mut buf = [0.0; MAX_BLOCK];
        for _ in 0..blocks {
            e.render(&mut buf);
            out.extend_from_slice(&buf);
        }
        out
    }

    /// Short-window level of a sine, in dB, one value per `window` samples.
    fn levels_db(x: &[f32], window: usize) -> Vec<f32> {
        x.chunks_exact(window)
            .map(|c| 10.0 * (c.iter().map(|s| s * s).sum::<f32>() / window as f32).log10())
            .collect()
    }

    /// Vintage's noise on level: none at 0, a little at the top, and each
    /// voice's its own. Its noise on pitch is measured from dumps: see below.
    #[test]
    fn vintage_noise_moves_level_per_voice() {
        let spread = |x: &[f32]| {
            let mean = x.iter().sum::<f32>() / x.len() as f32;
            (x.iter().map(|v| (v - mean) * (v - mean)).sum::<f32>() / x.len() as f32).sqrt()
        };
        let (mut e, params) = open_engine();
        let window = 960; // 20 ms: 4.4 cycles of the note, which is held still enough
        let still = levels_db(&vintage_sine(&mut e, &params, 0.0, 69, 750 * 4), window);
        let (mut e, params) = open_engine();
        let moved = levels_db(&vintage_sine(&mut e, &params, 1.0, 69, 750 * 4), window);
        println!("level spread: Vintage 0 {:.3} dB, Vintage 1 {:.3} dB", spread(&still), spread(&moved));
        assert!(spread(&still) < 0.1);
        assert!(spread(&moved) > 0.2 && spread(&moved) < 1.2);
    }

    /// Diagnostic: dumps sines at Vintage 0 and 1, two voices at once, for
    /// pitch and level analysis. `ABD_DUMP=<dir> cargo test --release -- --ignored dump_vintage`
    #[test]
    #[ignore]
    fn dump_vintage_noise() {
        let dir = std::env::var("ABD_DUMP").expect("set ABD_DUMP");
        for (name, note, vintage) in [("v0_a2", 45u8, 0.0), ("v1_a2", 45, 1.0), ("v03_a2", 45, 0.3), ("v1_a5", 81, 1.0)] {
            let (mut e, params) = open_engine();
            let out = vintage_sine(&mut e, &params, vintage, note, 750 * 30);
            let bytes: Vec<u8> = out.iter().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(format!("{dir}/{name}.f32"), bytes).unwrap();
        }
        // Each voice alone, on one note: voices 0 and 1 of the same engine.
        let (mut e, params) = open_engine();
        set(&mut e, &params, "vintage.amount", 1.0);
        set(&mut e, &params, "dual_1.a", 0.0);
        set(&mut e, &params, "filter.cutoff", 18000.0);
        for (v, name) in [(0usize, "voice0"), (1, "voice1")] {
            e.voices[v].dsp.set(e.slots.freq, 440.0);
            e.voices[v].dsp.set(e.slots.gain, 0.8);
            e.voices[v].dsp.set(e.slots.gate, 1.0);
            let mut out = Vec::new();
            let mut buf = [[0.0f32; MAX_BLOCK]; OUTPUTS];
            for _ in 0..750 * 30 {
                e.voices[v].dsp.compute(&mut buf.each_mut().map(|o| &mut o[..]));
                out.extend_from_slice(&buf[0]);
            }
            let bytes: Vec<u8> = out.iter().flat_map(|s| s.to_le_bytes()).collect();
            std::fs::write(format!("{dir}/{name}.f32"), bytes).unwrap();
        }
    }

    #[test]
    fn limiter_holds_the_ceiling() {
        let mut l = Limiter::new();
        l.init(48_000.0);
        let ceiling = 10f32.powf(Limiter::CEILING_DB / 20.0);
        let mut peak = 0.0f32;
        for i in 0..48_000 {
            let x = 4.0 * (i as f32 * 0.05).sin();
            peak = peak.max(l.process(x).abs());
        }
        assert!(peak <= ceiling + 1e-6, "peak {peak} over ceiling {ceiling}");
        // Quiet signals pass untouched once the release has recovered.
        for _ in 0..48_000 {
            l.process(0.0);
        }
        assert_eq!(l.process(0.25), 0.25);
    }

    #[test]
    fn mod_wheel_and_bend_change_the_sound() {
        let (mut e, _) = engine();
        let take = |e: &mut Engine| {
            e.note_on(0, 57, 0.8);
            run(e, 100);
            let mut buf = [0.0; MAX_BLOCK];
            e.render(&mut buf);
            e.note_off(0, 57);
            run(e, 3000);
            buf
        };
        let plain = take(&mut e);
        e.pitch_bend(1.0);
        let bent = take(&mut e);
        e.pitch_bend(0.0);
        e.mod_wheel(1.0);
        let wheeled = take(&mut e);
        assert_ne!(plain, bent);
        assert_ne!(plain, wheeled);
    }

    /// Out of the box, the mod wheel brings in vibrato: LFO Z (5 Hz, on the
    /// wheel) deepens to its 50 cents with the wheel at the top, and sits
    /// still with it down.
    #[test]
    fn mod_wheel_brings_in_vibrato() {
        let swing = |wheel: f32| {
            let (mut e, _) = engine();
            e.mod_wheel(wheel);
            e.note_on(0, 60, 1.0);
            let vibrato = e.slots.vibrato;
            let mut buf = [0.0; MAX_BLOCK];
            let cents: Vec<f32> = (0..750).map(|_| {
                e.render(&mut buf);
                let i = e.scope_voice.unwrap();
                100.0 * e.voices[i].dsp.value(vibrato)
            }).collect();
            let (lo, hi) = cents[100..].iter().fold((f32::MAX, f32::MIN), |(lo, hi), c| (lo.min(*c), hi.max(*c)));
            // Upward zero crossings in the last second: the rate.
            let crossings = cents.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
            (lo, hi, crossings)
        };
        let (lo, hi, _) = swing(0.0);
        assert!(lo.abs() < 0.01 && hi.abs() < 0.01, "pitch moves with the wheel down: {lo}..{hi} cents");
        let (lo, hi, crossings) = swing(1.0);
        assert!((hi - 50.0).abs() < 2.0 && (lo + 50.0).abs() < 2.0, "vibrato {lo}..{hi} cents");
        assert!((4..=6).contains(&crossings), "{crossings} cycles a second");
    }

    /// Velocity, aftertouch, the mod wheel and the key each move a knob by
    /// their own amount, per voice: the cutoff here.
    #[test]
    fn played_sources_move_their_knobs() {
        use crate::scope::Moving;
        let cutoff_after = |sets: &[(&str, f32)], play: &dyn Fn(&mut Engine)| {
            let (mut e, params) = engine();
            e.set_by_id(&params, "filter.env_b", 0.0);
            e.set_by_id(&params, "mod.filter_cutoff.key", 0.0);
            for (id, v) in sets {
                e.set_by_id(&params, id, *v);
            }
            let live = Arc::new(LiveScope::default());
            e.set_live_scope(live.clone());
            play(&mut e);
            run(&mut e, 40);
            live.snapshot_since(0).unwrap().get(Moving::Cutoff)
        };
        let plain = cutoff_after(&[], &|e| e.note_on(0, 60, 1.0));
        assert!((plain / 1200.0 - 1.0).abs() < 0.01, "{plain}");
        let soft = cutoff_after(&[("mod.filter_cutoff.vel", 0.3)], &|e| e.note_on(0, 60, 0.2));
        let hard = cutoff_after(&[("mod.filter_cutoff.vel", 0.3)], &|e| e.note_on(0, 60, 1.0));
        assert!(hard > soft * 2.0 && soft > plain, "velocity: {soft} .. {hard}");
        let pressed = cutoff_after(&[("mod.filter_cutoff.at", -0.3)], &|e| { e.channel_pressure(1.0); e.note_on(0, 60, 1.0) });
        assert!(pressed < plain * 0.5, "aftertouch: {pressed}");
        let wheeled = cutoff_after(&[("mod.filter_cutoff.mw", 0.3)], &|e| { e.mod_wheel(1.0); e.note_on(0, 60, 1.0) });
        assert!(wheeled > plain * 2.0, "mod wheel: {wheeled}");
        // The cutoff's key tracking is in octaves: one per octave at 100 %.
        let up = cutoff_after(&[("mod.filter_cutoff.key", 1.0)], &|e| e.note_on(0, 72, 1.0));
        assert!((up / plain - 2.0).abs() < 0.02, "key: {up}");
    }

    /// Diagnostic: renders wavetable-only notes to raw f32 files for
    /// analysis. `ABD_DUMP=<dir> cargo test --release -- --ignored dump`
    #[test]
    #[ignore]
    fn dump_wavetable_notes() {
        let dir = std::env::var("ABD_DUMP").expect("set ABD_DUMP");
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        set(&mut e, "mix.balance", 1.0);
        set(&mut e, "mix.noise", 0.0);
        set(&mut e, "filter.cutoff", 18000.0);
        set(&mut e, "filter.env_b", 0.0);
        set(&mut e, "drive.amount", 0.0);
        set(&mut e, "env_a.sustain", 1.0);
        // One wave per take, in all four slots.
        for (name, note, wave) in [("c2_a8_002", 36, 1.0), ("c5_a8_002", 72, 1.0), ("c7_a8_002", 96, 1.0),
                                   ("c3_m8_03", 48, 120.0), ("c3_m16_31", 48, 200.0)] {
            for slot in ["wt_2.wave_1", "wt_2.wave_2", "wt_2.wave_3", "wt_2.wave_4", "wt_2.wave_5"] {
                set(&mut e, slot, wave);
            }
            run(&mut e, 2000);
            e.note_on(0, note, 1.0);
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..1500 {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            e.note_off(0, note);
            run(&mut e, 4000);
            let bytes: Vec<u8> = out.iter().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(format!("{dir}/{name}.f32"), bytes).unwrap();
        }
    }

    /// Every Dual algorithm with every pair of waves renders finite, audible
    /// output, and A, B and the waves each change the sound. Prints levels
    /// with `--nocapture`.
    #[test]
    fn dual_algorithms_behave() {
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        for (id, v) in [("mix.noise", 0.0),
                        ("filter.cutoff", 18000.0), ("filter.env_b", 0.0), ("drive.amount", 0.0),
                        ("env_a.sustain", 1.0)] {
            set(&mut e, id, v);
        }
        let render = |e: &mut Engine, algo: usize, (w1, w2): (usize, usize), a: f32, b: f32| {
            set(e, "dual_1.algorithm", algo as f32);
            set(e, "dual_1.wave_1", w1 as f32);
            set(e, "dual_1.wave_2", w2 as f32);
            set(e, "dual_1.a", a);
            set(e, "dual_1.b", b);
            e.reset();
            run(e, 300);
            e.note_on(0, 48, 1.0);
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..150 {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            e.note_off(0, 48);
            run(e, 3000);
            out
        };
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let differs = |x: &[f32], y: &[f32]| {
            let d: Vec<f32> = x.iter().zip(y).map(|(p, q)| p - q).collect();
            rms(&d) > 0.02 * rms(y).max(1e-6)
        };
        let names = ["VA Sweep", "Spread", "PWM", "Sync", "Fractal", "Window Amp Sync", "Metal", "Ring Mod",
                     "FM", "Noise AM", "Chaos", "Folding"];
        for (algo, name) in names.iter().enumerate() {
            let mut levels = Vec::new();
            for pair in (0..16).map(|k| (k / 4, k % 4)) {
                let out = render(&mut e, algo, pair, 0.5, 0.5);
                assert!(out.iter().all(|v| v.is_finite()), "{name} {pair:?}: non-finite");
                assert!(rms(&out) > 0.01, "{name} {pair:?}: silent ({})", rms(&out));
                levels.push(format!("{:.2}", rms(&out)));
            }
            println!("{name:16} rms by wave pair: {}", levels.join(" "));
            let base = render(&mut e, algo, (2, 2), 0.5, 0.5);
            assert!(differs(&render(&mut e, algo, (2, 2), 0.95, 0.5), &base), "{name}: A does nothing");
            assert!(differs(&render(&mut e, algo, (2, 2), 0.5, 0.95), &base), "{name}: B does nothing");
            let (first, second) = (differs(&render(&mut e, algo, (0, 2), 0.5, 0.5), &base),
                                   differs(&render(&mut e, algo, (2, 0), 0.5, 0.5), &base));
            println!("{name:16} wave 1 {}, wave 2 {}", if first { "used" } else { "unused" },
                     if second { "used" } else { "unused" });
            assert!(first || second, "{name}: the waves do nothing");
        }
    }

    /// The wavetable follows its path: wave 1 at the start of a long
    /// attack; with the attack and decay over at once, wave 3 as the sustain
    /// begins, half way to 4 a quarter of a round trip in; and, released,
    /// wave 5 once the release is through.
    #[test]
    fn wavetable_follows_its_path() {
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        for (id, v) in [("mix.balance", 1.0), ("mix.noise", 0.0), ("filter.cutoff", 18000.0), ("filter.env_b", 0.0),
                        ("drive.amount", 0.0), ("env_a.sustain", 1.0), ("mod.filter_cutoff.key", 0.0),
                        ("vintage.amount", 0.0)] {
            set(&mut e, id, v);
        }
        let basic = |k: usize| (crate::wavelib::BASIC_BASE + k) as f32;
        // Sine, Triangle, Square, Saw, then Sine again.
        let path = [basic(0), basic(1), basic(3), basic(2), basic(0)];
        // 0.1 s of a held note `from` seconds in (released at `off`, if given).
        let take = |e: &mut Engine, waves: [f32; 5], times: (f32, f32, f32), from: f32, off: Option<f32>| {
            for (k, w) in waves.iter().enumerate() {
                set(e, &format!("wt_2.wave_{}", k + 1), *w);
            }
            let (attack, decay, release) = times;
            set(e, "env_a.attack", attack);
            set(e, "env_a.decay", decay);
            set(e, "env_a.release", release);
            e.reset();
            e.note_on(0, 48, 1.0);
            let blocks = |s: f32| (s * 48_000.0 / MAX_BLOCK as f32) as usize;
            match off {
                Some(at) => {
                    run(e, blocks(at));
                    e.note_off(0, 48);
                    run(e, blocks(from - at));
                }
                None => {
                    run(e, blocks(from));
                }
            }
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..blocks(0.1) {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            out
        };
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let diff = |a: &[f32], b: &[f32]| {
            let d: Vec<f32> = a.iter().zip(b).map(|(x, y)| x - y).collect();
            rms(&d) / rms(b).max(1e-9)
        };
        let quick = (0.001, 0.001, 10.0);
        let alone = |e: &mut Engine, k: usize, times, from, off| take(e, [path[k]; 5], times, from, off);
        // A slow sustain bounce, so 0.1 s barely moves.
        set(&mut e, "wt_2.speed", 0.02);
        let d = diff(&take(&mut e, path, (10.0, 1.0, 1.0), 0.0, None), &alone(&mut e, 0, (10.0, 1.0, 1.0), 0.0, None));
        assert!(d < 0.05, "a long attack doesn't start on wave 1 ({d:.3})");
        let d = diff(&take(&mut e, path, quick, 0.05, None), &alone(&mut e, 2, quick, 0.05, None));
        assert!(d < 0.05, "the sustain doesn't start on wave 3 ({d:.3})");
        // Released after a short note, a short release ends on wave 5.
        let short = (0.001, 0.001, 0.05);
        let d = diff(&take(&mut e, path, short, 0.3, Some(0.1)), &alone(&mut e, 4, short, 0.3, Some(0.1)));
        assert!(d < 0.05, "the release doesn't end on wave 5 ({d:.3})");
        // Bouncing at 2.5 round trips a second: a tenth of a second in, it's
        // half way from 3 to 4 (between them, like neither).
        set(&mut e, "wt_2.speed", 2.5);
        let between = take(&mut e, path, quick, 0.1, None);
        let (three, four) = (alone(&mut e, 2, quick, 0.1, None), alone(&mut e, 3, quick, 0.1, None));
        assert!(diff(&between, &three) > 0.1 && diff(&between, &four) > 0.1, "it doesn't bounce toward wave 4");
    }

    /// Drive's I and II switches take an oscillator around the drive, and the
    /// ladders' A (pole spread) and B (the noise on the cutoff, even with
    /// the noise's fader down) change what they play.
    #[test]
    fn drive_switches_and_filter_ab_do_something() {
        let take = |sets: &[(&str, f32)]| {
            let (mut e, params) = engine();
            for (id, v) in sets {
                e.set_by_id(&params, id, *v);
            }
            e.note_on(0, 45, 1.0);
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..300 {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            out
        };
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let differ = |a: &[f32], b: &[f32]| {
            let d: Vec<f32> = a.iter().zip(b).map(|(x, y)| x - y).collect();
            rms(&d) / rms(b).max(1e-9)
        };
        let base = [("mix.balance", 1.0), ("mix.noise", 0.0), ("drive.amount", 0.8), ("settings.drive_grit", 0.0)];
        let driven = take(&base);
        let clean = take(&[base[0], base[1], base[2], base[3], ("drive.osc_ii", 0.0)]);
        assert!(differ(&clean, &driven) > 0.1, "switching II off didn't take it round the drive");
        assert!(rms(&clean) > 0.01, "II went silent");
        let ladder = [("filter.type", 1.0), ("filter.cutoff", 600.0), ("filter.resonance", 4.0)];
        let plain = take(&ladder);
        let spread = take(&[ladder[0], ladder[1], ladder[2], ("filter.a", 1.0)]);
        let noisy = take(&[ladder[0], ladder[1], ladder[2], ("filter.b", 0.5)]);
        assert!(differ(&spread, &plain) > 0.02, "A didn't spread the poles: {}", differ(&spread, &plain));
        assert!(differ(&noisy, &plain) > 0.05, "B didn't move the cutoff by the noise");
        assert!(noisy.iter().all(|x| x.is_finite()));
    }

    /// The Peak type (core.lib's peakFilter) as measured on Jeremy's Peak:
    /// at the top of Resonance it sings at the cutoff over the saw, its
    /// Overdrive (B) pulls the song back against the body and drives the
    /// voice harder, its Shape (A) at the top is a high-pass, and 4-Pole is steeper.
    #[test]
    fn peak_filter_sings_drives_and_shapes() {
        let take = |sets: &[(&str, f32)]| {
            let (mut e, params) = engine();
            for (id, v) in [("mix.balance", 1.0), ("mix.noise", 0.0), ("drive.amount", 0.0), ("filter.env_b", 0.0),
                            ("env_a.sustain", 1.0), ("settings.drive_grit", 0.0), ("mod.filter_cutoff.key", 0.0), ("filter.type", 3.0),
                            ("filter.cutoff", 1000.0)].iter().chain(sets) {
                e.set_by_id(&params, id, *v);
            }
            e.note_on(0, 33, 1.0); // A1, 55 Hz
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..400 {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            out.split_off(out.len() / 2)
        };
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        // Level near `hz` (a Hann-windowed DFT bin over the take, the strongest
        // within ±3 %; the window keeps the low harmonics from leaking up).
        let near = |x: &[f32], hz: f32| {
            let len = x.len() as f32;
            (0..13).map(|i| {
                let f = hz * (0.97 + 0.005 * i as f32);
                let (mut re, mut im) = (0.0f32, 0.0f32);
                for (n, v) in x.iter().enumerate() {
                    let w = 0.5 - 0.5 * (std::f32::consts::TAU * n as f32 / len).cos();
                    let ph = std::f32::consts::TAU * f * n as f32 / 48_000.0;
                    re += w * v * ph.cos();
                    im += w * v * ph.sin();
                }
                (re * re + im * im).sqrt() / x.len() as f32
            }).fold(0.0, f32::max)
        };
        let plain = take(&[("filter.resonance", 0.5)]);
        let singing = take(&[("filter.resonance", 6.0)]);
        let driven = take(&[("filter.resonance", 6.0), ("filter.b", 1.0)]);
        let song = |x: &[f32]| near(x, 1000.0) / near(x, 55.0);
        assert!(song(&singing) > 4.0 * song(&plain), "no song at the cutoff: {} vs {}", song(&singing), song(&plain));
        assert!(song(&driven) < 0.7 * song(&singing), "Overdrive didn't pull the song back");
        let level_db = 20.0 * (rms(&take(&[("filter.resonance", 0.5), ("filter.b", 1.0)])) / rms(&plain)).log10();
        assert!(level_db > 3.0, "Overdrive didn't drive the voice: {level_db:.1} dB");
        let high = take(&[("filter.resonance", 0.5), ("filter.a", 1.0)]);
        assert!(near(&high, 55.0) < 0.1 * near(&plain, 55.0), "Shape at the top isn't a high-pass");
        let steep = take(&[("filter.resonance", 0.5), ("filter.4_pole", 1.0)]);
        assert!(near(&steep, 2200.0) < 0.3 * near(&plain, 2200.0), "4-Pole isn't steeper");
        assert!(driven.iter().chain(&singing).all(|x| x.is_finite()));
    }

    /// The multidrive sweeps soft -> hard -> tube -> fold without jumps:
    /// neighbouring settings sound close, the level stays in a sane range,
    /// and each quarter of the knob sounds different from the others.
    #[test]
    fn multidrive_sweeps_smoothly() {
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        for (id, v) in [("filter.cutoff", 18000.0), ("filter.env_b", 0.0), ("env_a.sustain", 1.0),
                        ("mix.noise", 0.0)] {
            set(&mut e, id, v);
        }
        let take = |e: &mut Engine, drive: f32| {
            set(e, "drive.amount", drive);
            e.reset();
            run(e, 300);
            e.note_on(0, 45, 1.0);
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..150 {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            e.note_off(0, 45);
            run(e, 3000);
            out[MAX_BLOCK * 50..].to_vec()
        };
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let db = |x: f32| 20.0 * x.log10();
        let takes: Vec<Vec<f32>> = (0..=40).map(|i| take(&mut e, i as f32 / 40.0)).collect();
        let reference = rms(&takes[0]);
        for (i, pair) in takes.windows(2).enumerate() {
            assert!(pair[1].iter().all(|v| v.is_finite()));
            let step = (db(rms(&pair[1])) - db(rms(&pair[0]))).abs();
            // The fold's onset is steep on a bright saw (about 1.2 dB per
            // 1/80 of the knob there, halving with the step: a slope, not a
            // jump; the mixer's push puts more into it).
            assert!(step < 2.6, "level jumps {step:.2} dB between {} and {}", i, i + 1);
            let level = db(rms(&pair[1])) - db(reference);
            assert!(level.abs() < 8.0, "drive {} is {level:.1} dB off", i + 1);
        }
        let shape_diff = |a: &[f32], b: &[f32]| {
            let d: Vec<f32> = a.iter().zip(b).map(|(x, y)| x / rms(a) - y / rms(b)).collect();
            rms(&d)
        };
        // Quarter centres (soft, hard, tube, fold) differ in shape.
        for (a, b) in [(5, 15), (15, 25), (25, 35)] {
            assert!(shape_diff(&takes[a], &takes[b]) > 0.05, "settings {a} and {b} sound alike");
        }
    }

    /// The newest voice's Osc 2 (a Wavetable) output reaches the live scope while it
    /// plays, and stops arriving once the voice has finished.
    #[test]
    fn live_scope_follows_the_newest_voice() {
        let (mut e, params) = engine();
        e.set_param(params.faust_index("mix.balance").unwrap(), 1.0); // at 0 it isn't computed
        let live = Arc::new(LiveScope::default());
        e.set_live_scope(live.clone());
        assert!(live.snapshot_since(0).is_none(), "nothing before a note");
        e.note_on(0, 45, 1.0);
        run(&mut e, 200);
        let snapshot = live.snapshot_since(0).expect("live samples while playing");
        assert!((snapshot.note_hz - 110.0).abs() < 0.01);
        let trace = snapshot.trace(crate::scope::Tap::Osc2, 110.0, 1.0);
        assert!(trace.iter().fold(0.0f32, |m, v| m.max(v.abs())) > 0.05, "live trace is silent");
        e.note_off(0, 45);
        run(&mut e, 20_000);                     // release, then the voice is freed
        let seen = live.snapshot_since(0).unwrap().written;
        run(&mut e, 100);
        assert!(live.snapshot_since(seen).is_none(), "a finished voice still feeds the scope");
    }

    /// Portamento above 0: one voice, legato notes glide (no retrigger),
    /// releasing the top note glides back to the one still held, a detached
    /// note starts on pitch; at 0 the engine is polyphonic again.
    #[test]
    fn mono_mode_glides_on_one_voice() {
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        for (id, v) in [("dual_1.a", 0.0), ("mix.noise", 0.0), ("filter.cutoff", 18000.0),
                        ("filter.env_b", 0.0), ("env_a.sustain", 1.0), ("drive.amount", 0.0)] {
            set(&mut e, id, v);
        }
        let take = |e: &mut Engine, seconds: f32| {
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..(seconds * 48_000.0 / MAX_BLOCK as f32) as usize {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            out
        };
        // Average pitch from the spacing of rising zero crossings (the mix
        // is a lone sine).
        let pitch = |x: &[f32]| {
            let at: Vec<usize> = x.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, _)| i).collect();
            (at.len() - 1) as f32 / ((at[at.len() - 1] - at[0]) as f32 / 48_000.0)
        };

        e.set_portamento(0.1);
        e.note_on(0, 45, 1.0);                                       // A2, 110 Hz
        let first = take(&mut e, 0.3);
        assert!((pitch(&first[4800..]) - 110.0).abs() < 4.0, "first note doesn't glide in from nowhere");
        e.note_on(0, 57, 1.0);                                       // A3, legato
        let gliding = take(&mut e, 0.05);
        let arrived = take(&mut e, 0.3);
        assert_eq!(e.active_voices(), 1, "mono uses one voice");
        let mid = pitch(&gliding);
        assert!(mid > 115.0 && mid < 210.0, "no glide: {mid:.0} Hz on average over the first 50 ms");
        assert!((pitch(&arrived[4800..]) - 220.0).abs() < 4.0, "didn't reach the new note");
        e.note_off(0, 57);                                           // back to the held A2
        let back = take(&mut e, 0.3);
        assert!((pitch(&back[4800..]) - 110.0).abs() < 4.0, "didn't return to the held note");
        e.note_off(0, 45);
        take(&mut e, 0.1);

        // A detached note (played after letting go) starts on pitch.
        e.note_on(0, 69, 1.0);                                       // A4, 440 Hz
        // (Its first 10 ms skipped: the HPF, off at 10 Hz, lets the restart's
        // step through, which bends the first zero crossings.)
        let detached = take(&mut e, 0.05);
        let detached = &detached[480..];
        assert!((pitch(detached) - 440.0).abs() < 8.0, "a detached note glided: {:.0} Hz", pitch(detached));
        e.note_off(0, 69);
        take(&mut e, 2.0);

        e.set_portamento(0.0);
        for n in [48, 52, 55] {
            e.note_on(0, n, 1.0);
        }
        take(&mut e, 0.05);
        assert_eq!(e.active_voices(), 3, "Portamento off should be polyphonic");
    }

    /// Vintage 0: every voice exactly in tune. Vintage 1: voices spread
    /// (per-voice offsets and drift), but by cents, not semitones.
    #[test]
    fn vintage_spreads_the_voices() {
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        for (id, v) in [("dual_1.a", 0.0), ("mix.noise", 0.0), ("filter.cutoff", 18000.0),
                        ("filter.env_b", 0.0), ("env_a.sustain", 1.0), ("drive.amount", 0.0)] {
            set(&mut e, id, v);
        }
        let pitch = |x: &[f32]| {
            let at: Vec<usize> = x.windows(2).enumerate().filter(|(_, w)| w[0] <= 0.0 && w[1] > 0.0).map(|(i, _)| i).collect();
            (at.len() - 1) as f32 / ((at[at.len() - 1] - at[0]) as f32 / 48_000.0)
        };
        // Each voice in turn plays A2 alone; returns its pitch in cents off 110 Hz.
        let spread = |e: &mut Engine| -> Vec<f32> {
            (0..NUM_VOICES)
                .map(|_| {
                    e.note_on(0, 45, 1.0);
                    let mut out = Vec::new();
                    let mut buf = [0.0f32; MAX_BLOCK];
                    for _ in 0..375 {                                // 0.5 s
                        e.render(&mut buf);
                        out.extend_from_slice(&buf);
                    }
                    e.note_off(0, 45);
                    run(e, 3000);
                    1200.0 * (pitch(&out[4800..]) / 110.0).log2()
                })
                .collect()
        };
        let range = |c: &[f32]| c.iter().fold((f32::MAX, f32::MIN), |(lo, hi), &x| (lo.min(x), hi.max(x)));
        set(&mut e, "vintage.amount", 0.0);
        let clean = spread(&mut e);
        let (lo, hi) = range(&clean);
        assert!(hi - lo < 0.1 && lo.abs() < 1.0, "Vintage 0 isn't in tune: {clean:?}");
        set(&mut e, "vintage.amount", 1.0);
        let worn = spread(&mut e);
        let (lo, hi) = range(&worn);
        println!("cents per voice at Vintage 1: {worn:.1?}");
        assert!(hi - lo > 3.0, "Vintage 1 barely spreads the voices ({:.1} cents)", hi - lo);
        assert!(lo > -60.0 && hi < 60.0, "Vintage 1 goes too far: {lo:.1}..{hi:.1} cents");
    }

    /// Every OscMod renders finite audio; at depth 1 it changes the sound.
    /// Prints a table with `--nocapture`.
    #[test]
    fn osc_mods_behave() {
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        for (id, v) in [("mix.balance", 1.0), ("mix.noise", 0.0),
                        ("filter.cutoff", 18000.0), ("filter.env_b", 0.0), ("drive.amount", 0.0),
                        ("env_a.sustain", 1.0), ("wt_2.wave_1", 1.0)] {
            set(&mut e, id, v);
        }
        // Reset before each render so every take starts from identical voice
        // state (the drive's noise would otherwise differ between voices).
        let render = |e: &mut Engine, kind: f32, depth: f32| {
            set(e, "wt_2.oscmod", kind);
            set(e, "wt_2.oscmod_depth", depth);
            e.reset();
            run(e, 300);
            e.note_on(0, 48, 1.0);
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..200 {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            e.note_off(0, 48);
            run(e, 3000);
            out
        };
        let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
        let diff = |a: &[f32], b: &[f32]| {
            let d: Vec<f32> = a.iter().zip(b).map(|(x, y)| x - y).collect();
            rms(&d) / rms(b).max(1e-9)
        };
        let dry = render(&mut e, 0.0, 0.0);
        let names = ["Off", "Bits 4", "SR 11k", "SR 8k", "SR 4k", "Simplify 6k",
                     "Simplify 1.5k", "Simplify 800", "Rectify", "Tri Fold", "Sine Fold", "Squish",
                     "Ring", "Mirror", "Sign Swap"];
        for (k, name) in names.iter().enumerate().skip(1) {
            let zero = render(&mut e, k as f32, 0.0);
            let full = render(&mut e, k as f32, 1.0);
            assert!(full.iter().all(|v| v.is_finite()), "{name} produced non-finite samples");
            let (d0, d1) = (diff(&zero, &dry), diff(&full, &dry));
            println!("{name:14} depth 0 differs from dry by {:5.1}%, depth 1 by {:6.1}%, level {:.3}",
                     100.0 * d0, 100.0 * d1, rms(&full));
            assert!(d1 > 0.002, "{name} at depth 1 barely changes the sound ({d1})");
            // Simplify's low-pass starts near Nyquist: a little phase shift remains.
            let allowed = if name.starts_with("Simplify") { 0.05 } else { 0.02 };
            assert!(d0 < allowed, "{name} at depth 0 should be (nearly) dry, differs by {d0}");
        }
    }

    /// Synthesized and sampled transients sound, stay finite, carry no DC,
    /// and Pitch changes every type.
    #[test]
    fn transients_play() {
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        set(&mut e, "transient.post_filter", 1.0);
        set(&mut e, "transient.decay", 200.0);
        let take = |e: &mut Engine, kind: f32, level: f32, pitch: f32| {
            set(e, "transient.type", kind);
            set(e, "transient.level", level);
            set(e, "transient.pitch", pitch);
            e.reset();
            run(e, 2000);                       // let the level smoother settle
            e.note_on(0, 48, 1.0);
            let mut out = Vec::new();
            let mut buf = [0.0f32; MAX_BLOCK];
            for _ in 0..120 {
                e.render(&mut buf);
                out.extend_from_slice(&buf);
            }
            e.note_off(0, 48);
            run(e, 3000);
            out
        };
        let last = (crate::translib::LENS.len() + 4) as f32;
        // Click (0) is 1.5 ms long: it only survives if smoothers snap on note-on.
        for kind in [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, last] {
            let without = take(&mut e, kind, 0.0, 0.0);
            let with = take(&mut e, kind, 1.0, 0.0);
            let layer: Vec<f32> = with.iter().zip(&without).map(|(a, b)| a - b).collect();
            assert!(with.iter().all(|v| v.is_finite()), "type {kind}: non-finite output");
            let peak = layer.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let mean = layer.iter().sum::<f32>() / layer.len() as f32;
            println!("type {kind:3}: peak {peak:.3}, mean {mean:+.5}");
            assert!(peak > 0.05, "type {kind}: transient inaudible (peak {peak})");
            assert!(mean.abs() < 0.01, "type {kind}: DC offset {mean}");
            if kind != 1.0 {
                let up = take(&mut e, kind, 1.0, 12.0);
                assert_ne!(with, up, "type {kind}: Pitch had no effect");
            }
        }
    }

    /// The FM transient: a sine that's gone by the end of its decay, whose
    /// Depth brightens the strike and whose Ratio moves its partials.
    #[test]
    fn fm_transient() {
        const SR: f32 = 48_000.0;
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        set(&mut e, "transient.type", crate::translib::FM as f32);
        set(&mut e, "transient.post_filter", 1.0);
        set(&mut e, "transient.decay", 50.0);
        // The strike alone: the voice with it, less the voice without it.
        let take = |e: &mut Engine, depth: f32, ratio: f32| {
            let mut layer = Vec::new();
            for (k, level) in [1.0, 0.0].into_iter().enumerate() {
                set(e, "transient.level", level);
                set(e, "transient.depth", depth);
                set(e, "transient.ratio", ratio);
                e.reset();
                run(e, 2000);
                e.note_on(0, 60, 1.0);
                let mut out = Vec::new();
                let mut buf = [0.0f32; MAX_BLOCK];
                for _ in 0..(SR as usize / 5 / MAX_BLOCK) {
                    e.render(&mut buf);
                    out.extend_from_slice(&buf);
                }
                e.note_off(0, 60);
                run(e, 3000);
                if k == 0 { layer = out } else { layer.iter_mut().zip(&out).for_each(|(a, b)| *a -= b) }
            }
            layer
        };
        // Brightness: the mean frequency of the strike's first 20 ms, by
        // its rate of change against its level.
        let brightness = |x: &[f32]| {
            let n = (SR * 0.02) as usize;
            let slope: f32 = x[1..n].iter().zip(&x[..n - 1]).map(|(a, b)| (a - b).powi(2)).sum();
            let level: f32 = x[..n].iter().map(|v| v * v).sum();
            (slope / level).sqrt() * SR / (2.0 * std::f32::consts::PI)
        };
        let soft = take(&mut e, 0.0, 6.0);
        let hard = take(&mut e, 1.0, 6.0);
        let middle = take(&mut e, 0.5, 6.0);
        let (b0, b5, b1) = (brightness(&soft), brightness(&middle), brightness(&hard));
        println!("brightness: depth 0 {b0:.0} Hz, 0.5 {b5:.0} Hz, 1 {b1:.0} Hz");
        // At the floor it's close to the carrier (C4, 262 Hz); full depth is far brighter.
        assert!(b0 > 200.0 && b0 < 600.0, "depth 0: {b0} Hz");
        assert!(b5 > b0 * 1.3 && b1 > b5 * 1.5, "depth doesn't brighten: {b0} {b5} {b1}");
        for x in [&soft, &middle, &hard] {
            assert!(x.iter().all(|v| v.is_finite()));
            let peak = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            // Gone by the end of its ring (twice the 50 ms decay; the DC blocker's tail aside).
            let after = x[(SR * 0.105) as usize..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
            assert!(peak > 0.1, "inaudible: {peak}");
            assert!(after < 0.01 * peak, "still sounding after its decay: {after} of {peak}");
        }
        assert_ne!(hard, take(&mut e, 1.0, 12.0), "Ratio had no effect");
    }

    #[test]
    fn voice_stealing_keeps_working() {
        let (mut e, _) = engine();
        for n in 40..60 {
            e.note_on(0, n, 1.0);
            let (_, _, bad) = run(&mut e, 10);
            assert!(!bad);
        }
        assert_eq!(e.active_voices(), NUM_VOICES);
    }

    /// Play a note and collect one moving value at the end of every block.
    fn moving_over(e: &mut Engine, value: crate::scope::Moving, blocks: usize) -> Vec<f32> {
        let live = Arc::new(LiveScope::default());
        e.set_live_scope(live.clone());
        e.note_on(0, 57, 1.0);
        let mut buf = [0.0; MAX_BLOCK];
        (0..blocks)
            .map(|_| {
                e.render(&mut buf);
                live.snapshot_since(0).unwrap().get(value)
            })
            .collect()
    }

    /// A slot on Ray sounds with every element (Chaos too), stays finite and
    /// centred, and a later note on the same voice starts clean.
    #[test]
    fn ray_slots_sound() {
        for element in 0..7 {
            let (mut e, params) = engine();
            let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
            set(&mut e, "osc_1.mode", 2.0);
            set(&mut e, "ray_1.element", element as f32);
            set(&mut e, "ray_1.center", 0.4);
            set(&mut e, "ray_1.orbit", 0.2);
            for note in [57, 64] {
                e.note_on(0, note, 1.0);
                let (peak, rms, bad) = run(&mut e, 300);
                assert!(!bad, "element {element}: not finite");
                assert!(peak > 0.01 && peak < 1.5, "element {element}: peak {peak}");
                assert!(rms > 0.003, "element {element}: rms {rms}");
                e.note_off(0, note);
                run(&mut e, 600);
            }
        }
    }

    /// A slot on Windows sounds on every base, alone and with all three
    /// interrupts open (a window past the cycle's end, modulation moving X),
    /// stays finite and in range, and a later note on the same voice starts clean.
    #[test]
    fn windows_slots_sound() {
        for base in 0..6 {
            for open in [false, true] {
                let (mut e, params) = engine();
                let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
                set(&mut e, "osc_1.mode", 4.0);
                set(&mut e, "windows_1.base", base as f32);
                for (i, (x, phase, len)) in [(0.1, 0.0, 0.2), (0.45, 90.0, 0.3), (0.9, 270.0, 0.4)].into_iter().enumerate() {
                    let f = |name: &str| format!("windows_1.int_{}_{name}", i + 1);
                    set(&mut e, &f("on"), open as i32 as f32);
                    set(&mut e, &f("x"), x);
                    set(&mut e, &f("phase"), phase);
                    set(&mut e, &f("len"), len);
                }
                for note in [45, 64, 100] {
                    e.note_on(0, note, 1.0);
                    let (peak, rms, bad) = run(&mut e, 300);
                    let what = format!("base {base}, open {open}, note {note}");
                    assert!(!bad, "{what}: not finite");
                    assert!(peak > 0.01 && peak < 1.5, "{what}: peak {peak}");
                    assert!(rms > 0.003, "{what}: rms {rms}");
                    e.note_off(0, note);
                    run(&mut e, 600);
                }
            }
        }
    }

    /// A slot on Spire sounds in every type, low and high, with its knobs at
    /// both ends and Wt Mix in, stays finite and in range, and a later note on
    /// the same voice starts clean.
    #[test]
    fn spire_slots_sound() {
        for kind in 0..3 {
            for (a, b, mix) in [(0.0, 0.0, 0.0), (0.5, 0.5, 0.5), (1.0, 1.0, 1.0)] {
                let (mut e, params) = engine();
                let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
                for (id, v) in [("osc_1.mode", 5.0), ("spire_1.type", kind as f32), ("spire_1.a", a), ("spire_1.b", b),
                                ("spire_1.wt_mix", mix)] {
                    set(&mut e, id, v);
                }
                for note in [33, 64, 100] {
                    e.note_on(0, note, 1.0);
                    let (peak, rms, bad) = run(&mut e, 300);
                    let what = format!("type {kind}, a {a}, b {b}, wt mix {mix}, note {note}");
                    assert!(!bad, "{what}: not finite");
                    assert!(peak > 0.01 && peak < 1.5, "{what}: peak {peak}");
                    assert!(rms > 0.003, "{what}: rms {rms}");
                    e.note_off(0, note);
                    run(&mut e, 600);
                }
            }
        }
    }

    /// A slot on Romple sounds low and high with one row and with all four,
    /// its filters open, closed and whistling, stays finite and in range, and
    /// a later note on the same voice starts clean.
    #[test]
    fn romple_slots_sound() {
        for rows in [1, 4] {
            for (lp, lp_res, hp, hp_res) in [(20_000.0, 0.0, 20.0, 0.0), (800.0, 0.5, 200.0, 0.3), (2000.0, 1.0, 20.0, 1.0)] {
                let (mut e, params) = engine();
                let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
                set(&mut e, "osc_1.mode", 6.0);
                for r in 1..=4 {
                    let f = |name: &str| format!("romple_1.{name}_{r}");
                    set(&mut e, &f("gain"), if r <= rows { 0.0 } else { -48.0 });
                    for (name, v) in [("lp_cut", lp), ("lp_res", lp_res), ("hp_cut", hp), ("hp_res", hp_res)] {
                        set(&mut e, &f(name), v);
                    }
                }
                for note in [33, 64, 100] {
                    e.note_on(0, note, 1.0);
                    let (peak, rms, bad) = run(&mut e, 300);
                    let what = format!("{rows} rows, lp {lp} {lp_res}, hp {hp} {hp_res}, note {note}");
                    assert!(!bad, "{what}: not finite");
                    assert!(peak > 0.01 && peak < 1.5, "{what}: peak {peak}");
                    assert!(rms > 0.002, "{what}: rms {rms}");
                    e.note_off(0, note);
                    run(&mut e, 600);
                }
            }
        }
    }

    /// An engine with Osc 1 on Orthogonal (sets `top` and `bottom`), decoded.
    fn ortho_engine(top: usize, bottom: usize) -> (Engine, SynthParams) {
        let (mut e, params) = engine();
        for (id, v) in [("osc_1.mode", 3.0), ("ortho_1.top", top as f32), ("ortho_1.bottom", bottom as f32)] {
            e.set_by_id(&params, id, v);
        }
        let bank = crate::ortho::bank::shared();
        for k in [top, bottom] {
            assert!(bank.wait_for(k, std::time::Duration::from_secs(20)), "set {k} never decoded");
        }
        (e, params)
    }

    /// A slot on Orthogonal sounds across the keyboard (each of the three
    /// recordings), stays finite, and is silent until its set is chosen.
    #[test]
    fn ortho_slots_sound() {
        let (mut e, _) = ortho_engine(34, 2);
        for note in [36, 60, 84] {
            e.note_on(0, note, 1.0);
            let (peak, rms, bad) = run(&mut e, 300);
            assert!(!bad, "note {note}: not finite");
            assert!(peak > 0.02 && peak < 1.5, "note {note}: peak {peak}");
            assert!(rms > 0.005, "note {note}: rms {rms}");
            e.note_off(0, note);
            run(&mut e, 1500);
        }
    }

    /// A held note's Speed carries the position to the hold and waits there;
    /// the release lets it go on. At 0 % it stays at Position.
    #[test]
    fn ortho_speed_holds_while_held() {
        let (mut e, params) = ortho_engine(34, 39);
        e.set_by_id(&params, "ortho_1.bottom_speed", 0.0);
        e.set_by_id(&params, "ortho_1.bottom_position", 0.25);
        let live = Arc::new(LiveScope::default());
        e.set_live_scope(live.clone());
        let at = |live: &LiveScope| live.snapshot_since(0).unwrap().ortho[0];
        let length = |k: usize| crate::ortholib::SETS[k].frames as f32 / crate::ortholib::RATE;
        e.note_on(0, 60, 1.0);
        run(&mut e, (1.0 * 48_000.0 / 64.0) as usize);
        let [top, bottom] = at(&live);
        assert!((top * length(34) - 1.0).abs() < 0.01, "after 1 s at 100 %: {} s", top * length(34));
        assert!((bottom - 0.25).abs() < 1e-6, "0 % moved: {bottom}");
        run(&mut e, (5.0 * 48_000.0 / 64.0) as usize);
        let [top, _] = at(&live);
        assert!((top * length(34) - crate::ortholib::HOLD_S).abs() < 0.01, "held at {} s", top * length(34));
        // (Within the amp's release, while the voice still plays.)
        e.note_off(0, 60);
        run(&mut e, (0.25 * 48_000.0 / 64.0) as usize);
        let [top, _] = at(&live);
        assert!((top * length(34) - crate::ortholib::HOLD_S - 0.25).abs() < 0.01, "released: {} s", top * length(34));
    }

    /// A fader at exactly 0 silences its source even with its modulators
    /// pushing it up; just above 0, they open it (the noise's, here).
    #[test]
    fn mix_fader_at_zero_mutes() {
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        e.voices.iter_mut().for_each(|v| v.dsp.silent_oscillators = true);
        for id in ["mix.noise", "transient.level"] {
            set(&mut e, id, 0.0);
        }
        set(&mut e, "mod.mix_noise.x", 1.0);
        set(&mut e, "mod.mix_noise.c", 1.0);
        set(&mut e, "env_c.sustain", 1.0);
        e.note_on(0, 57, 1.0);
        let (peak, _, bad) = run(&mut e, 400);
        assert!(!bad);
        assert!(peak < 1e-6, "muted mix still sounds: {peak}");
        set(&mut e, "mix.noise", 0.01);
        let (peak, _, _) = run(&mut e, 400);
        assert!(peak > 0.01, "the modulators didn't open the fader: {peak}");
    }

    /// A knob's modulators move it: the LFO swings the cutoff both ways, the
    /// envelope lifts it at the start of the note and lets it settle.
    #[test]
    fn modulators_move_their_knobs() {
        use crate::scope::Moving;
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        set(&mut e, "filter.env_b", 0.0);
        set(&mut e, "lfo_x.rate", 5.0);
        set(&mut e, "mod.filter_cutoff.x", 0.5);
        let cutoff = moving_over(&mut e, Moving::Cutoff, 1500); // 2 s
        let (lo, hi) = cutoff.iter().fold((f32::MAX, 0.0f32), |(lo, hi), v| (lo.min(*v), hi.max(*v)));
        assert!(hi / lo > 30.0, "the LFO barely moves the cutoff: {lo}..{hi}");
        // The panel's mark goes where the voice plays it.
        let live = Arc::new(LiveScope::default());
        e.set_live_scope(live.clone());
        run(&mut e, 3);
        let snapshot = live.snapshot_since(0).unwrap();
        let travel = params.slots().mod_travel[modulation::CUTOFF];
        let drawn = travel.plain(snapshot.moved[modulation::CUTOFF]);
        let played = snapshot.get(Moving::Cutoff);
        assert!((drawn / played - 1.0).abs() < 0.01, "drawn at {drawn} Hz, played at {played} Hz");

        let (mut e, _) = engine();
        set(&mut e, "filter.cutoff", 200.0);
        set(&mut e, "env_b.sustain", 0.0);
        set(&mut e, "env_b.decay", 0.2);
        set(&mut e, "filter.env_b", 1.0);
        let cutoff = moving_over(&mut e, Moving::Cutoff, 1500);
        let peak = cutoff[..20].iter().fold(0.0f32, |m, v| m.max(*v));
        assert!(peak > 12_000.0, "the envelope didn't open the cutoff: {peak}");
        let resting = 200.0 * (note_freq(57) / 261.63f32).sqrt(); // key tracking 0.5
        assert!((cutoff[1499] / resting - 1.0).abs() < 0.02, "cutoff didn't settle: {}", cutoff[1499]);
    }

    /// Synced, the LFO follows the song position: a sine at 1/4 notes
    /// peaks a sixteenth into every beat, whenever the note started.
    #[test]
    fn synced_lfo_follows_the_song_position() {
        use crate::scope::Moving;
        let (mut e, params) = engine();
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        // The SVF's B (linear, 0..1) at 0.5, swung by +-0.4: LFO X, a sine
        // at 1/4 notes, free of the note.
        set(&mut e, "filter.b", 0.5);
        set(&mut e, "lfo_x.sync", 1.0);
        set(&mut e, "lfo_x.division", modulation::DEFAULT_DIVISION as f32); // 1/4
        set(&mut e, "lfo_x.free", 1.0);
        set(&mut e, "mod.filter_b.x", 0.4);
        let live = Arc::new(LiveScope::default());
        e.set_live_scope(live.clone());
        let mut buf = [0.0; MAX_BLOCK];
        let beats_per_block = 120.0 / 60.0 * MAX_BLOCK as f64 / 48_000.0;
        let mut beats = 3.3; // the song is already playing
        for block in 0..2000 {
            if block == 100 {
                e.note_on(0, 57, 1.0);
            }
            e.set_transport(120.0, Some(beats), MAX_BLOCK);
            e.render(&mut buf);
            beats += beats_per_block;
            if block > 100 {
                // The modulators run at the block's start, at the song position then.
                let at = beats - beats_per_block;
                let expected = 0.5 + 0.4 * (2.0 * std::f64::consts::PI * at).sin() as f32;
                let got = live.snapshot_since(0).unwrap().get(Moving::B);
                assert!((got - expected).abs() < 0.03, "beat {at:.3}: bandpass {got}, expected {expected}");
            }
        }
    }
}

#[cfg(test)]
mod ab_render {
    use super::*;
    use crate::params::SynthParams;

    /// Renders a few patches to ABD_DUMP (raw f32), to compare builds.
    #[test]
    #[ignore]
    fn dump_patches() {
        let Ok(path) = std::env::var("ABD_DUMP") else { return };
        let params = SynthParams::from_faust();
        let mut all = Vec::new();
        let patches: &[&[(&str, f32)]] = &[
            &[],
            &[("dual_1.algorithm", 1.0), ("unison.mode", 2.0)],
            &[("mix.balance", 0.5), ("wt_2.oscmod", 6.0), ("noise.type", 4.0), ("mix.noise", 0.5)],
            &[("dual_1.a", 0.75), ("filter.4_pole", 1.0), ("drive.amount", 0.8), ("transient.level", 1.0), ("transient.type", 2.0)],
            &[("dual_1.algorithm", 8.0), ("mod.filter_cutoff.x", 0.5), ("mod.dual_1_a.c", 0.7), ("transient.level", 1.0), ("transient.type", 20.0)],
            &[("mix.noise", 0.0), ("dual_1.a", 0.0)],
            &[("mix.noise", 0.0), ("dual_1.a", 0.0), ("drive.amount", 0.0)],
            &[("mix.noise", 0.0), ("dual_1.a", 0.0), ("vintage.amount", 0.5)],
        ];
        for patch in patches {
            let mut e = Engine::new(params.slots());
            e.init(48_000.0);
            e.load(&params);
            for (id, v) in *patch { e.set_by_id(&params, id, *v); }
            // ABD_SET="id=value,...": on top of every patch (e.g. settings.heat=0).
            for pair in std::env::var("ABD_SET").unwrap_or_default().split(',').filter(|p| !p.is_empty()) {
                let (id, x) = pair.split_once('=').unwrap();
                e.set_by_id(&params, id, x.parse().unwrap());
            }
            for n in [48, 55, 60] { e.note_on(0, n, 0.8); }
            let mut buf = [[0.0f32; MAX_BLOCK]; 2];
            for b in 0..1500 {
                if b == 1000 { for n in [48, 55, 60] { e.note_off(0, n); } }
                e.render(&mut buf[0]);
                all.extend_from_slice(&buf[0]);
            }
        }
        let bytes: Vec<u8> = all.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(path, bytes).unwrap();
    }
}

#[cfg(test)]
mod note_series {
    use super::*;
    use crate::params::SynthParams;

    /// Plays 16 notes one after another and prints each note's RMS and DC:
    /// `ABD_SET=... cargo test --release note_series -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn note_series() {
        let params = SynthParams::from_faust();
        let mut e = Engine::new(params.slots());
        e.init(48_000.0);
        e.load(&params);
        for pair in std::env::var("ABD_SET").unwrap_or_default().split(',').filter(|p| !p.is_empty()) {
            let (id, x) = pair.split_once('=').unwrap();
            e.set_by_id(&params, id, x.parse().unwrap());
        }
        let live = Arc::new(LiveScope::default());
        e.set_live_scope(live.clone());
        let mut buf = [0.0f32; MAX_BLOCK];
        let mut line = String::new();
        for k in 0..24u8 {
            let note = 48 + (k % 3) * 4;
            e.note_on(0, note, 0.8);
            let (mut sum, mut sq, mut n) = (0.0f64, 0.0f64, 0usize);
            let hold: usize = std::env::var("ABD_HOLD").ok().and_then(|g| g.parse().ok()).unwrap_or(300);
            for b in 0..hold {
                e.render(&mut buf);
                if b >= hold / 6 { for s in buf { sum += s as f64; sq += (s * s) as f64; n += 1; } }
            }
            e.note_off(0, note);
            let gap: usize = std::env::var("ABD_GAP").ok().and_then(|g| g.parse().ok()).unwrap_or(200);
            for _ in 0..gap { e.render(&mut buf); }
            let snap = live.snapshot_since(0).unwrap();
            let dc = |v: &[f32]| v.iter().map(|x| *x as f64).sum::<f64>() / v.len() as f64;
            let pk = |v: &[f32]| v.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            line += &format!("{k}: rms {:.3} dc {:+.3} dual {:+.2}/{:.2} wt {:+.2}/{:.2} | ", (sq / n as f64).sqrt(), sum / n as f64,
                             dc(&snap.osc1), pk(&snap.osc1), dc(&snap.osc2), pk(&snap.osc2));
        }
        println!("{line}");
    }
}

#[cfg(test)]
mod block_rate {
    use super::*;
    use crate::params::SynthParams;

    /// A pluck (and other fast modulation) rendered in blocks of ABD_BLOCK
    /// samples (default 64): with 1, the modulators run every sample, so
    /// comparing the two measures what running them once a block costs.
    /// ABD_CASE picks the patch: pluck, lfo, vel. Writes 1.5 s to ABD_DUMP.
    #[test]
    #[ignore]
    fn render_in_blocks() {
        let Ok(path) = std::env::var("ABD_DUMP") else { return };
        let block: usize = std::env::var("ABD_BLOCK").ok().and_then(|b| b.parse().ok()).unwrap_or(MAX_BLOCK);
        let params = SynthParams::from_faust();
        let mut e = Engine::new(params.slots());
        e.init(48_000.0);
        e.load(&params);
        let mut set = |id: &str, v: f32| e.set_by_id(&params, id, v);
        for (id, v) in [("mix.noise", 0.0), ("dual_1.a", 0.5), ("drive.amount", 0.0), ("env_a.sustain", 1.0),
                        ("env_a.attack", 0.005), ("settings.drive_grit", 0.0), ("filter.resonance", 2.5),
                        ("mod.filter_cutoff.key", 0.0)] {
            set(id, v);
        }
        match std::env::var("ABD_CASE").as_deref().unwrap_or("pluck") {
            // A snappy filter pluck: 1 ms attack, 120 ms decay to nothing.
            "pluck" => for (id, v) in [("filter.cutoff", 120.0), ("filter.env_b", 0.6),
                                        ("env_b.attack", 0.001), ("env_b.decay", 0.12),
                                        ("env_b.sustain", 0.0)] { set(id, v) },
            // The fastest LFO, deep, on the cutoff.
            "lfo" => for (id, v) in [("filter.cutoff", 1500.0), ("filter.env_b", 0.0),
                                      ("lfo_x.rate", 50.0), ("mod.filter_cutoff.x", 0.25)] { set(id, v) },
            // An amp pluck on Osc 1's fader (a gated knob).
            _ => for (id, v) in [("filter.cutoff", 18000.0), ("filter.env_b", 0.0),
                                 ("mod.mix_noise.c", 1.0), ("env_c.attack", 0.001),
                                 ("env_c.decay", 0.05), ("mix.noise", 0.05)] { set(id, v) },
        }
        e.note_on(0, 45, 1.0);
        let mut buf = vec![0.0f32; block];
        let mut all = Vec::new();
        while all.len() < 72_000 {
            e.render(&mut buf);
            all.extend_from_slice(&buf);
        }
        std::fs::write(path, all.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    }
}

#[cfg(test)]
mod noise_floor {
    use super::*;
    use crate::params::SynthParams;

    /// One held note (MIDI ABD_NOTE, default 57); writes 2 s of output to
    /// ABD_DUMP (raw f32).
    #[test]
    #[ignore]
    fn one_note() {
        let Ok(path) = std::env::var("ABD_DUMP") else { return };
        let params = SynthParams::from_faust();
        let mut e = Engine::new(params.slots());
        e.init(48_000.0);
        e.load(&params);
        for pair in std::env::var("ABD_SET").unwrap_or_default().split(',').filter(|p| !p.is_empty()) {
            let (id, x) = pair.split_once('=').unwrap();
            e.set_by_id(&params, id, x.parse().unwrap());
        }
        let note: u8 = std::env::var("ABD_NOTE").ok().and_then(|n| n.parse().ok()).unwrap_or(57);
        e.note_on(0, note, 0.8);
        let mut buf = [0.0f32; MAX_BLOCK];
        let mut all = Vec::new();
        for _ in 0..1500 { e.render(&mut buf); all.extend_from_slice(&buf); }
        std::fs::write(path, all.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    }
}

#[cfg(test)]
mod switches {
    use super::*;
    use crate::params::SynthParams;

    /// Switching what a voice computes while it plays (Dual algorithm,
    /// OscMod, noise type) leaves nothing behind: an unselected branch
    /// outputs 0, not its last value (which was a DC offset).
    #[test]
    fn switching_leaves_no_offset() {
        let params = SynthParams::from_faust();
        let mut e = Engine::new(params.slots());
        e.init(48_000.0);
        e.load(&params);
        let set = |e: &mut Engine, id: &str, v: f32| e.set_by_id(&params, id, v);
        set(&mut e, "mix.balance", 0.5);
        let live = Arc::new(LiveScope::default());
        e.set_live_scope(live.clone());
        let mut buf = [0.0f32; MAX_BLOCK];
        e.note_on(0, 57, 0.8);
        let mean = |v: &[f32]| v.iter().map(|x| *x as f64).sum::<f64>() / v.len() as f64;
        for (id, values) in [("dual_1.algorithm", [10.0, 4.0, 11.0, 9.0]), ("wt_2.oscmod", [0.0, 9.0, 12.0, 0.0])] {
            for v in values {
                set(&mut e, id, v);
                for _ in 0..200 { e.render(&mut buf); }
                let snap = live.snapshot_since(0).unwrap();
                let (dual, wt) = (mean(&snap.osc1), mean(&snap.osc2));
                assert!(dual.abs() < 0.05 && wt.abs() < 0.15, "{id} = {v}: offset dual {dual:+.3}, wavetable {wt:+.3}");
            }
        }
    }
}

#[cfg(test)]
mod ms20_hpf {
    use super::*;
    use crate::params::SynthParams;

    /// Renders `seconds` of one held A2 with these settings.
    fn held(settings: &[(&str, f32)], seconds: f32) -> Vec<f32> {
        let params = SynthParams::from_faust();
        let mut e = Engine::new(params.slots());
        e.init(48_000.0);
        e.load(&params);
        for (id, v) in settings {
            match *id {
                // Silence in: the oscillators play nothing.
                "silent" => e.voices.iter_mut().for_each(|v| v.dsp.silent_oscillators = true),
                _ => e.set_by_id(&params, id, *v),
            }
        }
        e.note_on(0, 45, 0.8);
        let mut buf = [0.0f32; MAX_BLOCK];
        let mut all = Vec::new();
        while (all.len() as f32) < seconds * 48_000.0 {
            e.render(&mut buf);
            all.extend_from_slice(&buf);
        }
        all
    }

    /// Zero crossings per second over the second half: the pitch of a sine-ish tone.
    fn pitch(x: &[f32]) -> f32 {
        let tail = &x[x.len() / 2..];
        let ups = tail.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        ups as f32 / (tail.len() as f32 / 48_000.0)
    }

    /// At the top of Peak, with nothing playing into it, the HPF screams at
    /// its cutoff (within the MS-20's own flattening, under a semitone), at
    /// a steady level the diodes hold.
    #[test]
    fn full_peak_oscillates_at_the_cutoff() {
        for hz in [100.0f32, 500.0, 2000.0] {
            let out = held(&[("silent", 1.0), ("mix.noise", 0.0), ("filter.cutoff", 18_000.0),
                             ("filter.hpf", hz), ("filter.hpf_peak", 1.0)], 1.5);
            let cents = 1200.0 * (pitch(&out) / hz).log2();
            let peak = out[out.len() / 2..].iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(cents.abs() < 100.0, "{hz} Hz: oscillates {cents:+.0} cents off");
            assert!((0.1..0.5).contains(&peak), "{hz} Hz: oscillation peaks at {peak}");
        }
    }

    /// Below the onset it rings but never sustains: silence in, silence out.
    #[test]
    fn below_the_onset_nothing_sustains() {
        let out = held(&[("silent", 1.0), ("mix.noise", 0.0), ("filter.hpf", 500.0),
                         ("filter.hpf_peak", 0.84)], 0.5);
        assert!(out.iter().all(|x| x.abs() < 1e-6));
    }

    /// Peak lifts a saw's partials around the cutoff, and less so the louder
    /// they come in (the diodes choke it): bounded, never runaway.
    #[test]
    fn peak_rings_and_stays_bounded() {
        let base = [("filter.cutoff", 18_000.0), ("filter.hpf", 880.0)];
        let rms = |x: &[f32]| (x[x.len() / 2..].iter().map(|v| v * v).sum::<f32>() / (x.len() / 2) as f32).sqrt();
        let flat = rms(&held(&[base[0], base[1], ("filter.hpf_peak", 0.0)], 1.0));
        let mut last = flat;
        for p in [0.5, 0.75, 0.85] {
            let x = held(&[base[0], base[1], ("filter.hpf_peak", p)], 1.0);
            let r = rms(&x);
            assert!(r > last, "Peak {p} should lift more than the setting before");
            assert!(r < flat * 2.5, "Peak {p}: {r} against {flat} at Peak 0");
            last = r;
        }
    }
}
