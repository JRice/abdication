//! A stand-in audio thread. It runs the plugin's engine (mphost's `Engine`) in real time with
//! silent input, the way a DAW would: some plugins only apply edits on the audio thread (the
//! routing intensity knob snapped back in `snap` mode without it). It also plays held notes
//! on request and keeps what it rendered, so a test can listen across a state reload.

use mphost::engine::{self, Engine};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub const SAMPLE_RATE: f64 = 48_000.0;
pub const BLOCK: usize = 512;
/// The longest recording kept, so a forgotten one can't grow without bound.
const MAX_RECORDING: Duration = Duration::from_secs(120);
const VELOCITY: f32 = 0.8;

#[derive(Clone, Copy)]
pub enum Note {
    On(i16),
    Off(i16),
}

impl Note {
    fn engine_note(self) -> engine::Note {
        match self {
            Note::On(pitch) => engine::Note::On { channel: 0, pitch, velocity: VELOCITY },
            Note::Off(pitch) => engine::Note::Off { channel: 0, pitch, velocity: 0.0 },
        }
    }
}

struct Shared {
    stop: AtomicBool,
    frames: AtomicU64,
    recording: Mutex<Option<Vec<f32>>>,
}

pub struct Pump {
    shared: Arc<Shared>,
    notes: Sender<Note>,
    thread: Option<JoinHandle<()>>,
    /// Channels in the recording (the first output bus).
    pub channels: usize,
}

impl Pump {
    pub fn start(engine: Engine) -> Self {
        let shared = Arc::new(Shared { stop: AtomicBool::new(false), frames: AtomicU64::new(0), recording: Mutex::new(None) });
        let (notes, incoming) = channel();
        let channels = engine.output_channels();
        let thread_shared = shared.clone();
        let thread = std::thread::spawn(move || run(engine, incoming, thread_shared));
        Self { shared, notes, thread: Some(thread), channels }
    }

    pub fn note(&self, note: Note) {
        let _ = self.notes.send(note);
    }

    /// Frames rendered so far, for marking when something happened.
    pub fn frames(&self) -> u64 {
        self.shared.frames.load(Ordering::Acquire)
    }

    pub fn start_recording(&self) -> u64 {
        *self.shared.recording.lock().unwrap() = Some(Vec::new());
        self.frames()
    }

    pub fn take_recording(&self) -> Vec<f32> {
        self.shared.recording.lock().unwrap().take().unwrap_or_default()
    }
}

impl Drop for Pump {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(mut engine: Engine, incoming: Receiver<Note>, shared: Arc<Shared>) {
    let block = engine.block();
    let block_time = Duration::from_secs_f64(block as f64 / SAMPLE_RATE);
    let max_samples = (MAX_RECORDING.as_secs_f64() * SAMPLE_RATE) as usize * engine.output_channels();
    let mut next = Instant::now();
    while !shared.stop.load(Ordering::Acquire) {
        for note in incoming.try_iter() {
            engine.note(note.engine_note(), 0);
        }
        engine.render(block);
        record(&engine, block, &shared, max_samples);
        shared.frames.fetch_add(block as u64, Ordering::AcqRel);

        next += block_time;
        match next.checked_duration_since(Instant::now()) {
            Some(wait) => std::thread::sleep(wait),
            None if Instant::now() - next > Duration::from_millis(200) => next = Instant::now(), // fell far behind: don't race to catch up
            None => {}
        }
    }
}

/// Appends the first output bus, interleaved, to the recording if one is running.
fn record(engine: &Engine, frames: usize, shared: &Shared, max_samples: usize) {
    let mut recording = shared.recording.lock().unwrap();
    let Some(samples) = recording.as_mut() else { return };
    if samples.len() >= max_samples {
        return;
    }
    let channels: Vec<&[f32]> = (0..engine.output_channels()).map(|c| engine.output(c, frames)).collect();
    for i in 0..frames {
        samples.extend(channels.iter().map(|c| c[i]));
    }
}
