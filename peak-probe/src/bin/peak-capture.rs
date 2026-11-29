//! Peak capture: plays Jeremy's Peak under scripted settings over MIDI and records it through the
//! audio interface, as the reference for Abdication's Peak filter and Apse's Peak reverb.
//!
//!   cargo run --release --bin peak-capture -- devices
//!       lists the audio inputs and their channel counts
//!   cargo run --release --bin peak-capture -- find --device UMC
//!       plays a held saw and prints each input channel's level, to show where the Peak comes in
//!   cargo run --release --bin peak-capture -- run --device UMC --left 3 --right 4 [--only filter|reverb] [--out DIR]
//!       the captures (about 20 minutes); channels count from 1
//!
//! Load the Peak's Init patch first: the capture sets everything it relies on, but not the FX
//! modulation matrix. Nothing is stored on the Peak; the patch that was sounding is put back at
//! the end. Output (default captures/<timestamp>/): 32-bit float stereo WAVs and manifest.csv,
//! a row per segment (file, take, label, first and last frame, the settings it was played with).

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use peak_probe::params::{self, Param};
use peak_probe::*;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const NOTE: u8 = 60;
const LOW_NOTE: u8 = 36;
const VELOCITY: u8 = 127;
const SETTLE_MS: u64 = 40;
/// Below this the interface is clipping or close enough to bend the measurements.
const CLIP_DB: f32 = -1.0;

// Peak values used below (8-bit controls run 0..255, the rest 0..127).
const OFF: u8 = 0;
const FULL8: u8 = 255;
const CENTRE8: u8 = 128;
const CENTRE7: u8 = 64;
const SAW: u8 = 2; // akme's OSC_WAVES: Sine, Triangle, Saw, Square, More
const SINE: u8 = 0;
const RANGE_8FT: u8 = 64;
const SLOPES: [(u8, &str); 2] = [(0, "12"), (1, "24")];
const SHAPES: [(u8, &str); 3] = [(0, "LP"), (1, "BP"), (2, "HP")];

// ---- audio -------------------------------------------------------------------------------------

/// A running input stream: every channel, interleaved, as f32, gathered on this thread.
struct Recorder {
    _stream: cpal::Stream,
    rx: Receiver<Vec<f32>>,
    channels: usize,
    rate: u32,
    samples: Vec<f32>,
}

fn find_device(hint: &str) -> Result<cpal::Device> {
    let hint = hint.to_lowercase();
    cpal::default_host()
        .input_devices()?
        .find(|d| d.name().map(|n| n.to_lowercase().contains(&hint)).unwrap_or(false))
        .ok_or_else(|| format!("no audio input named like \"{hint}\" (try `devices`)").into())
}

fn send_chunks<T: cpal::Sample>(tx: mpsc::Sender<Vec<f32>>) -> impl FnMut(&[T], &cpal::InputCallbackInfo)
where
    f32: cpal::FromSample<T>,
{
    move |data: &[T], _| {
        let _ = tx.send(data.iter().map(|&s| <f32 as cpal::FromSample<T>>::from_sample_(s)).collect());
    }
}

impl Recorder {
    fn open(hint: &str) -> Result<Self> {
        let device = find_device(hint)?;
        let supported = device.default_input_config()?;
        let format = supported.sample_format();
        let config: cpal::StreamConfig = supported.into();
        let (tx, rx) = mpsc::channel();
        let error = |e| eprintln!("audio error: {e}");
        let stream = match format {
            cpal::SampleFormat::F32 => device.build_input_stream(&config, send_chunks::<f32>(tx), error, None)?,
            cpal::SampleFormat::I16 => device.build_input_stream(&config, send_chunks::<i16>(tx), error, None)?,
            cpal::SampleFormat::I32 => device.build_input_stream(&config, send_chunks::<i32>(tx), error, None)?,
            cpal::SampleFormat::U16 => device.build_input_stream(&config, send_chunks::<u16>(tx), error, None)?,
            other => return Err(format!("unsupported sample format {other:?}").into()),
        };
        stream.play()?;
        println!("Recording from \"{}\": {} channels at {} Hz ({format:?})",
            device.name()?, config.channels, config.sample_rate.0);
        Ok(Self { _stream: stream, rx, channels: config.channels as usize, rate: config.sample_rate.0, samples: Vec::new() })
    }

    fn pump(&mut self) {
        while let Ok(chunk) = self.rx.try_recv() {
            self.samples.extend(chunk);
        }
    }

    /// Frames recorded since the take began.
    fn now(&mut self) -> usize {
        self.pump();
        self.samples.len() / self.channels
    }

    fn begin(&mut self) {
        self.pump();
        self.samples.clear();
    }

    fn wait(&mut self, ms: u64) {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            sleep(Duration::from_millis(5));
            self.pump();
        }
    }

    fn frames(&self, ms: u64) -> usize {
        (self.rate as u64 * ms / 1000) as usize
    }

    /// RMS of one channel (0-based) over the last `ms`.
    fn rms(&mut self, channel: usize, ms: u64) -> f32 {
        self.pump();
        let n = self.frames(ms).min(self.samples.len() / self.channels).max(1);
        let start = self.samples.len() / self.channels - n.min(self.samples.len() / self.channels);
        let sum: f32 = (start..start + n)
            .filter_map(|f| self.samples.get(f * self.channels + channel))
            .map(|s| s * s)
            .sum();
        (sum / n as f32).sqrt()
    }

    fn peak_db(&self, channel: usize) -> f32 {
        let peak = self.samples.iter().skip(channel).step_by(self.channels).fold(0f32, |m, s| m.max(s.abs()));
        db(peak)
    }

    fn save(&mut self, path: &Path, pick: [usize; 2]) -> Result<()> {
        self.pump();
        let spec = hound::WavSpec { channels: 2, sample_rate: self.rate, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
        let mut wav = hound::WavWriter::create(path, spec)?;
        for frame in self.samples.chunks_exact(self.channels) {
            wav.write_sample(frame[pick[0]])?;
            wav.write_sample(frame[pick[1]])?;
        }
        wav.finalize()?;
        Ok(())
    }
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

// ---- the Peak, by parameter name ---------------------------------------------------------------

struct Synth {
    peak: Peak,
    params: HashMap<String, Param>,
    /// What's been set, for the manifest.
    state: Vec<(String, u8)>,
}

impl Synth {
    fn connect() -> Result<Self> {
        let params = params::load().into_iter().chain(params::mod_matrix()).map(|p| (p.name.clone(), p)).collect();
        Ok(Self { peak: Peak::connect()?, params, state: Vec::new() })
    }

    fn set(&mut self, name: &str, value: u8) -> Result<()> {
        let param = self.params.get(name).ok_or_else(|| format!("no Peak parameter \"{name}\""))?;
        let value = value.clamp(param.min, param.max);
        param.kind.apply(&mut self.peak, value)?;
        match self.state.iter_mut().find(|(n, _)| n == name) {
            Some(entry) => entry.1 = value,
            None => self.state.push((name.to_string(), value)),
        }
        Ok(())
    }

    fn set_all(&mut self, values: &[(&str, u8)]) -> Result<()> {
        for &(name, value) in values {
            self.set(name, value)?;
        }
        self.peak.settle(SETTLE_MS);
        Ok(())
    }

    fn note_on(&mut self, note: u8) -> Result<()> {
        self.peak.send(&[0x90, note, VELOCITY])
    }

    fn note_off(&mut self, note: u8) -> Result<()> {
        self.peak.send(&[0x80, note, 0])
    }

    fn all_notes_off(&mut self) -> Result<()> {
        self.peak.cc(123, 0)
    }

    /// The settings a manifest row records: the ones the takes change.
    fn describe(&self, keys: &[&str]) -> String {
        keys.iter()
            .filter_map(|k| self.state.iter().find(|(n, _)| n == k).map(|(n, v)| format!("{n}={v}")))
            .collect::<Vec<_>>()
            .join(";")
    }
}

/// Everything the captures rely on, from a known place: plain 8' saws at centre, every
/// modulation routing and matrix depth at zero, no drift or divergence, the filter open,
/// a gate-shaped amp envelope, the FX dry. Takes then change only what they measure.
fn baseline(synth: &mut Synth) -> Result<()> {
    let mut values: Vec<(String, u8)> = vec![
        ("Voice Unison", OFF), ("Glide On", OFF), ("On", OFF) /* the arpeggiator */,
        ("Osc Common Divergence", OFF), ("Osc Common Drift", OFF),
        ("Osc Common Noise LPF", 127), ("Osc Common Noise HPF", OFF),
        ("Ring 1*2 Level", OFF), ("Noise Level", OFF),
        ("Overdrive", OFF), ("Post Drive", OFF), ("Slope", 1), ("Shape", 0),
        ("Key Tracking", OFF), ("Resonance", OFF), ("Frequency", FULL8),
        ("LFO1 > Filter", CENTRE8), ("Osc3 > Filter", OFF), ("AmpEnv > Filter", CENTRE7),
        ("ModEnv1 > Filter", CENTRE7), ("Divergence", OFF),
        ("Amp Attack", OFF), ("Amp Decay", OFF), ("Amp Sustain", 127), ("Amp Release", OFF),
        ("Amp Velocity", CENTRE7),
        ("Distortion Level", OFF), ("Master Bypass", OFF), ("Routing", OFF),
        ("Delay Level", OFF), ("Delay Feedback", OFF), ("Chorus Level", OFF), ("Reverb Level", OFF),
        ("Dry Level", 127), ("Wet Level", 127),
    ]
    .into_iter()
    .map(|(n, v)| (n.to_string(), v))
    .collect();
    for osc in 1..=3 {
        for (field, value) in [
            ("Range", RANGE_8FT), ("Coarse", CENTRE8), ("Fine", CENTRE8), ("ModEnv2 > Pitch", CENTRE7),
            ("LFO2 > Pitch", CENTRE8), ("Wave", SAW), ("Shape Source", OFF), ("Manual Shape", CENTRE7),
            ("ModEnv1 > Shape", CENTRE7), ("LFO1 > Shape", CENTRE7), ("Vsync", OFF), ("Saw Density", OFF),
            ("Saw Density Detune", OFF), ("Fixed Note", OFF),
        ] {
            values.push((format!("Osc {osc} {field}"), value));
        }
        values.push((format!("Osc {osc} Level"), OFF));
    }
    for slot in 1..=params::MOD_SLOTS {
        values.push((format!("Slot {slot} Depth"), CENTRE7));
    }
    for (name, value) in &values {
        synth.set(name, *value)?;
    }
    synth.peak.settle(SETTLE_MS * 4);
    Ok(())
}

// ---- takes ---------------------------------------------------------------------------------------

struct Session {
    synth: Synth,
    rec: Recorder,
    pick: [usize; 2],
    dir: PathBuf,
    manifest: File,
    /// The current take's segments: label, first frame, settings.
    segments: Vec<(String, usize, String)>,
    take: String,
}

const FILTER_KEYS: &[&str] = &[
    "Slope", "Shape", "Resonance", "Frequency", "Key Tracking", "Overdrive", "Post Drive",
    "Osc 1 Level", "Osc 1 Wave", "Noise Level",
];
const REVERB_KEYS: &[&str] = &[
    "Reverb Type", "Reverb Time", "Reverb Size", "Reverb Damping LP", "Reverb Damping HP", "Reverb Mod",
    "Reverb Mod Rate", "Reverb Low Pass", "Reverb High Pass", "Reverb Pre Delay", "Dry Level", "Wet Level",
];

impl Session {
    fn begin(&mut self, take: &str) {
        println!("  {take}");
        self.take = take.to_string();
        self.segments.clear();
        self.rec.begin();
    }

    fn mark(&mut self, label: impl Into<String>, keys: &[&str]) {
        let frame = self.rec.now();
        self.segments.push((label.into(), frame, self.synth.describe(keys)));
    }

    fn end(&mut self) -> Result<()> {
        let file = format!("{}.wav", self.take);
        self.rec.save(&self.dir.join(&file), self.pick)?;
        let last = self.rec.now();
        let ends: Vec<usize> = self.segments.iter().skip(1).map(|s| s.1).chain([last]).collect();
        for ((label, start, settings), end) in self.segments.iter().zip(ends) {
            writeln!(self.manifest, "{file},{},{label},{start},{end},{settings}", self.take)?;
        }
        self.manifest.flush()?;
        let worst = self.pick.iter().map(|&c| self.rec.peak_db(c)).fold(f32::MIN, f32::max);
        if worst > CLIP_DB {
            println!("    peak {worst:.1} dBFS: too hot, lower the interface's gain and run again");
        }
        Ok(())
    }

    /// One held note through a list of settings, each held for `hold_ms`.
    fn held(&mut self, take: &str, note: u8, steps: &[(String, Vec<(&str, u8)>)], hold_ms: u64, keys: &[&str]) -> Result<()> {
        self.begin(take);
        self.synth.note_on(note)?;
        self.rec.wait(300);
        for (label, values) in steps {
            self.synth.set_all(values)?;
            self.mark(label.clone(), keys);
            self.rec.wait(hold_ms);
        }
        self.synth.note_off(note)?;
        self.rec.wait(200);
        self.end()
    }

    fn channel_rms(&mut self, ms: u64) -> f32 {
        let [l, r] = self.pick;
        self.rec.rms(l, ms).max(self.rec.rms(r, ms))
    }
}

/// The filter fed white noise, a grid of every slope and shape across resonance and cutoff,
/// with the filter wide open (LP, 255, no resonance) at each end as the reference.
fn filter_noise(s: &mut Session) -> Result<()> {
    const RESOS: [u8; 7] = [0, 40, 70, 95, 110, 120, 127];
    const FREQS: [u8; 8] = [16, 48, 80, 112, 144, 176, 208, 240];
    s.synth.set_all(&[("Noise Level", FULL8)])?;
    for (slope, slope_name) in SLOPES {
        for (shape, shape_name) in SHAPES {
            let open: Vec<(&str, u8)> = vec![("Slope", 0), ("Shape", 0), ("Resonance", 0), ("Frequency", FULL8)];
            let mut steps = vec![("open".to_string(), open.clone())];
            for reso in RESOS {
                for freq in FREQS {
                    steps.push((format!("r{reso}-f{freq}"),
                        vec![("Slope", slope), ("Shape", shape), ("Resonance", reso), ("Frequency", freq)]));
                }
            }
            steps.push(("open".to_string(), open));
            s.held(&format!("filter-noise-{shape_name}{slope_name}"), NOTE, &steps, 800, FILTER_KEYS)?;
        }
    }
    s.synth.set_all(&[("Noise Level", OFF), ("Slope", 1), ("Shape", 0), ("Resonance", 0), ("Frequency", FULL8)])
}

/// Nothing into the filter, resonance up: where it starts to sing, its pitch over the cutoff's
/// travel (the cutoff map), and how the key tracking moves it.
fn filter_selfosc(s: &mut Session) -> Result<()> {
    for (slope, slope_name) in SLOPES {
        let mut steps: Vec<(String, Vec<(&str, u8)>)> = [96u8, 104, 110, 116, 120, 124, 127]
            .iter()
            .map(|&r| (format!("onset-r{r}"), vec![("Slope", slope), ("Resonance", r), ("Frequency", CENTRE8)]))
            .collect();
        steps.extend((0..=255u16).step_by(8).map(|f| (format!("f{f}"), vec![("Resonance", 127), ("Frequency", f as u8)])));
        s.held(&format!("filter-selfosc-{slope_name}"), NOTE, &steps, 700, FILTER_KEYS)?;
    }
    s.begin("filter-keytrack");
    s.synth.set_all(&[("Slope", 1), ("Resonance", 127), ("Frequency", CENTRE8)])?;
    for track in [0u8, 64, 127] {
        s.synth.set_all(&[("Key Tracking", track)])?;
        for note in [36u8, 48, 60, 72, 84] {
            s.synth.note_on(note)?;
            s.mark(format!("k{track}-n{note}"), FILTER_KEYS);
            s.rec.wait(700);
            s.synth.note_off(note)?;
            s.rec.wait(100);
        }
    }
    s.end()?;
    s.synth.set_all(&[("Key Tracking", OFF), ("Resonance", 0), ("Frequency", FULL8)])
}

/// A low saw at four levels into each slope, across resonance and two cutoffs: how the
/// filter bends as it's pushed.
fn filter_level(s: &mut Session) -> Result<()> {
    for (slope, slope_name) in SLOPES {
        let mut steps = Vec::new();
        for reso in [0u8, 64, 100, 120] {
            for freq in [96u8, 160] {
                for level in [64u8, 128, 192, 255] {
                    steps.push((format!("r{reso}-f{freq}-l{level}"),
                        vec![("Slope", slope), ("Resonance", reso), ("Frequency", freq), ("Osc 1 Level", level)]));
                }
            }
        }
        s.held(&format!("filter-level-{slope_name}"), LOW_NOTE, &steps, 800, FILTER_KEYS)?;
    }
    s.synth.set_all(&[("Osc 1 Level", OFF), ("Slope", 1), ("Resonance", 0), ("Frequency", FULL8)])
}

/// The pre-filter Overdrive and the Post Drive, one at a time, on a low saw, plain and resonant.
fn filter_drive(s: &mut Session) -> Result<()> {
    let mut steps = Vec::new();
    for reso in [0u8, 90] {
        for over in [0u8, 32, 64, 96, 127] {
            steps.push((format!("r{reso}-over{over}"), vec![("Resonance", reso), ("Overdrive", over), ("Post Drive", 0)]));
        }
        for post in [32u8, 64, 96, 127] {
            steps.push((format!("r{reso}-post{post}"), vec![("Resonance", reso), ("Overdrive", 0), ("Post Drive", post)]));
        }
    }
    s.synth.set_all(&[("Osc 1 Level", FULL8), ("Slope", 1), ("Frequency", 160)])?;
    s.held("filter-drive", LOW_NOTE, &steps, 1000, FILTER_KEYS)?;
    s.synth.set_all(&[("Osc 1 Level", OFF), ("Overdrive", 0), ("Post Drive", 0), ("Resonance", 0), ("Frequency", FULL8)])
}

/// Slow sweeps of a low saw, for listening side by side with Abdication.
fn filter_sweeps(s: &mut Session) -> Result<()> {
    s.synth.set_all(&[("Osc 1 Level", FULL8)])?;
    for (slope, slope_name) in SLOPES {
        s.begin(&format!("filter-sweep-{slope_name}"));
        s.synth.set_all(&[("Slope", slope), ("Frequency", 0)])?;
        s.synth.note_on(LOW_NOTE)?;
        for reso in [0u8, 64, 100, 127] {
            s.synth.set_all(&[("Resonance", reso), ("Frequency", 0)])?;
            s.mark(format!("r{reso}"), FILTER_KEYS);
            for f in 0..=255u8 {
                s.synth.set("Frequency", f)?;
                s.rec.wait(23);
            }
            s.rec.wait(300);
        }
        s.synth.note_off(LOW_NOTE)?;
        s.rec.wait(200);
        s.end()?;
    }
    s.synth.set_all(&[("Osc 1 Level", OFF), ("Slope", 1), ("Resonance", 0), ("Frequency", FULL8)])
}

// ---- reverb ----------------------------------------------------------------------------------------

/// The Peak's reverb defaults (its Init patch), with no pre-delay so impulse responses start at once.
const REVERB_DEFAULTS: &[(&str, u8)] = &[
    ("Reverb Type", 1), ("Reverb Time", 90), ("Reverb Pre Delay", 0), ("Reverb Damping LP", 50),
    ("Reverb Damping HP", 1), ("Reverb Size", 64), ("Reverb Mod", 64), ("Reverb Mod Rate", 4),
    ("Reverb Low Pass", 74), ("Reverb High Pass", 0),
];
const WET_ONLY: &[(&str, u8)] = &[("Reverb Level", 127), ("Dry Level", 0), ("Wet Level", 127)];
/// Long enough to carry 20+ dB more energy than a click: the tails then clear the
/// interface's floor by 40-50 dB.
const BURST_MS: u64 = 100;

/// A gated noise burst: the amp envelope full on for as long as the note is held.
fn burst_source(s: &mut Session) -> Result<()> {
    s.synth.set_all(&[("Noise Level", FULL8), ("Osc 1 Level", OFF), ("Amp Sustain", 127), ("Amp Decay", 0), ("Amp Release", 0)])
}

/// One burst, recorded until the tail is back near the noise floor (or `max_s`).
fn impulse(s: &mut Session, take: &str, floor: f32, max_s: u64) -> Result<()> {
    s.begin(take);
    s.rec.wait(200);
    s.mark("burst", REVERB_KEYS);
    s.synth.note_on(NOTE)?;
    s.rec.wait(BURST_MS);
    s.synth.note_off(NOTE)?;
    let start = Instant::now();
    s.rec.wait(1500);
    while start.elapsed().as_secs() < max_s && s.channel_rms(300) > floor * 2.0 {
        s.rec.wait(100);
    }
    s.rec.wait(300);
    s.end()
}

fn noise_floor(s: &mut Session) -> f32 {
    s.rec.begin();
    s.rec.wait(1000);
    s.channel_rms(1000).max(1e-6)
}

fn reverb(s: &mut Session) -> Result<()> {
    burst_source(s)?;
    s.synth.set_all(REVERB_DEFAULTS)?;
    let floor = noise_floor(s);
    println!("  noise floor {:.1} dBFS", db(floor));

    // The dry burst, the probe every response is deconvolved by.
    s.synth.set_all(&[("Reverb Level", 0), ("Dry Level", 127), ("Wet Level", 0)])?;
    impulse(s, "reverb-dry", floor, 2)?;
    s.synth.set_all(WET_ONLY)?;

    for (ty, name) in [(0u8, "t1"), (1, "t2"), (2, "t3")] {
        for time in [20u8, 50, 90, 115] {
            s.synth.set_all(&[("Reverb Type", ty), ("Reverb Time", time)])?;
            impulse(s, &format!("reverb-{name}-time{time}"), floor, 45)?;
        }
        s.synth.set_all(&[("Reverb Time", 127)])?;
        impulse(s, &format!("reverb-{name}-time127"), floor, 20)?;
    }

    // One setting at a time from the defaults (type 2, time 90).
    let sweeps: &[(&str, &str, &[u8])] = &[
        ("size", "Reverb Size", &[0, 32, 96, 127]),
        ("lpdamp", "Reverb Damping LP", &[0, 127]),
        ("hpdamp", "Reverb Damping HP", &[64, 127]),
        ("lopass", "Reverb Low Pass", &[0, 40, 127]),
        ("hipass", "Reverb High Pass", &[40, 90]),
        ("predelay", "Reverb Pre Delay", &[40, 80, 127]),
        ("mod", "Reverb Mod", &[0, 127]),
    ];
    for &(short, name, values) in sweeps {
        for &value in values {
            s.synth.set_all(REVERB_DEFAULTS)?;
            s.synth.set_all(&[(name, value)])?;
            impulse(s, &format!("reverb-{short}{value}"), floor, 45)?;
        }
    }
    for rate in [64u8, 127] {
        s.synth.set_all(REVERB_DEFAULTS)?;
        s.synth.set_all(&[("Reverb Mod", 127), ("Reverb Mod Rate", rate)])?;
        impulse(s, &format!("reverb-modrate{rate}"), floor, 45)?;
    }

    // A held sine, then its tail: the modulation shows as the tail's pitch spread.
    s.synth.set_all(REVERB_DEFAULTS)?;
    s.synth.set_all(&[("Noise Level", OFF), ("Osc 1 Level", FULL8), ("Osc 1 Wave", SINE), ("Amp Sustain", 127)])?;
    for depth in [0u8, 64, 127] {
        s.synth.set_all(&[("Reverb Mod", depth)])?;
        s.begin(&format!("reverb-sine-mod{depth}"));
        s.mark("sine", REVERB_KEYS);
        s.synth.note_on(81)?;
        s.rec.wait(1500);
        s.synth.note_off(81)?;
        s.rec.wait(8000);
        s.end()?;
    }

    // Music: a short saw stab in each type at the defaults, wet and dry together.
    s.synth.set_all(&[("Osc 1 Wave", SAW), ("Amp Decay", 30), ("Amp Sustain", 0), ("Dry Level", 127)])?;
    for (ty, name) in [(0u8, "t1"), (1, "t2"), (2, "t3")] {
        s.synth.set_all(&[("Reverb Type", ty), ("Reverb Pre Delay", 40)])?;
        s.begin(&format!("reverb-stab-{name}"));
        s.mark("stab", REVERB_KEYS);
        for note in [48u8, 55, 60] {
            s.synth.note_on(note)?;
        }
        s.rec.wait(250);
        s.synth.all_notes_off()?;
        s.rec.wait(9000);
        s.end()?;
    }
    s.synth.set_all(&[("Osc 1 Level", OFF), ("Reverb Level", 0), ("Wet Level", 127), ("Dry Level", 127), ("Amp Sustain", 127), ("Amp Decay", 0)])
}

// ---- commands ----------------------------------------------------------------------------------------

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned()
}

fn channel(args: &[String], name: &str) -> Result<usize> {
    let n: usize = arg(args, name).ok_or_else(|| format!("{name} N is needed (channels count from 1)"))?.parse()?;
    n.checked_sub(1).ok_or_else(|| "channels count from 1".into())
}

fn list_devices() -> Result<()> {
    for device in cpal::default_host().input_devices()? {
        let config = device.default_input_config();
        match config {
            Ok(c) => println!("{}: {} channels, {} Hz", device.name()?, c.channels(), c.sample_rate().0),
            Err(e) => println!("{}: ({e})", device.name()?),
        }
    }
    Ok(())
}

/// Plays a held saw and prints every channel's level, so the Peak's pair stands out.
fn find(args: &[String]) -> Result<()> {
    let hint = arg(args, "--device").ok_or("--device NAME is needed")?;
    let mut rec = Recorder::open(&hint)?;
    let mut synth = Synth::connect()?;
    let saved = synth.peak.request_patch()?;
    baseline(&mut synth)?;
    synth.set_all(&[("Osc 1 Level", FULL8)])?;
    rec.begin();
    rec.wait(500);
    let quiet: Vec<f32> = (0..rec.channels).map(|c| rec.rms(c, 500)).collect();
    synth.note_on(NOTE)?;
    rec.wait(1000);
    let loud: Vec<f32> = (0..rec.channels).map(|c| rec.rms(c, 800)).collect();
    synth.note_off(NOTE)?;
    rec.wait(200);
    synth.peak.replace_current(&saved)?;
    for (c, (q, l)) in quiet.iter().zip(&loud).enumerate() {
        let mark = if db(*l) - db(*q) > 20.0 { "  <- the Peak" } else { "" };
        println!("channel {:>2}: {:>6.1} dBFS with the note, {:>6.1} without{mark}", c + 1, db(*l), db(*q));
    }
    Ok(())
}

fn run(args: &[String]) -> Result<()> {
    let hint = arg(args, "--device").ok_or("--device NAME is needed")?;
    let pick = [channel(args, "--left")?, channel(args, "--right")?];
    let only = arg(args, "--only");
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let dir = PathBuf::from(arg(args, "--out").unwrap_or_else(|| format!("captures/{stamp}")));
    fs::create_dir_all(&dir)?;

    let rec = Recorder::open(&hint)?;
    if pick.iter().any(|&c| c >= rec.channels) {
        return Err(format!("the device has {} channels", rec.channels).into());
    }
    let mut synth = Synth::connect()?;
    let saved = synth.peak.request_patch()?;
    File::create(dir.join("restored-patch.syx"))?.write_all(&saved)?;
    let mut manifest = File::create(dir.join("manifest.csv"))?;
    writeln!(manifest, "file,take,label,start_frame,end_frame,settings")?;
    let mut session = Session { synth, rec, pick, dir: dir.clone(), manifest, segments: Vec::new(), take: String::new() };

    let started = Instant::now();
    let result = (|| -> Result<()> {
        baseline(&mut session.synth)?;
        let wants = |part: &str| only.as_deref().map_or(true, |o| o == part);
        if wants("filter") {
            println!("Filter:");
            filter_noise(&mut session)?;
            filter_selfosc(&mut session)?;
            filter_level(&mut session)?;
            filter_drive(&mut session)?;
            filter_sweeps(&mut session)?;
        }
        if wants("reverb") {
            println!("Reverb:");
            baseline(&mut session.synth)?;
            reverb(&mut session)?;
        }
        Ok(())
    })();

    let _ = session.synth.all_notes_off();
    session.synth.peak.settle(100);
    session.synth.peak.replace_current(&saved)?;
    println!("The Peak's patch is back as it was. {:.0} minutes.", started.elapsed().as_secs_f32() / 60.0);
    result?;
    println!("Captures in {}", dir.display());
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("devices") => list_devices(),
        Some("find") => find(&args),
        Some("run") => run(&args),
        _ => {
            println!("usage: peak-capture devices | find --device NAME | run --device NAME --left N --right N [--only filter|reverb] [--out DIR]");
            Ok(())
        }
    }
}

