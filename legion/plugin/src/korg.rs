//! Legion's hold on the hosted multi/poly native: the instance (main thread only), its audio
//! side (the audio thread), and what passes between them: the panel's edits, the output scope,
//! the saved state, Layer A's Program and Korg's library.
//!
//! Korg's controller, its state and its library are only touched from the host's main thread
//! (initialize, the editor, state saving); the engine only from the audio thread. The mutexes
//! are there so a mistake shows up as a wait, never as a data race.

use crate::controls::{self, Control};
use mphost::engine::{Engine, Note};
use mphost::instance::{Instance, AFTERTOUCH, PITCH_BEND};
use mphost::library::{self, Entry, DEFAULT_WAVETABLE, FRAMES, FRAME_LEN};
use mphost::module::{find_multipoly, Module};
use mphost::perf::{source_name, Performance};
use mphost::Result;
use nih_plug::prelude::NoteEvent;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// The state a new Legion starts from: Korg's init Performance, Layer A only, effects off.
static INIT_STATE: &[u8] = include_bytes!("../assets/init-state.bin");
pub const LAYER_A: usize = 0;
pub const SCOPE_LEN: usize = 4096;
/// What Legion switches off in a sound it loads: Korg's effects, motion sequencing and Kaoss
/// pad (Jeremy plays them from his own plugins, or not at all).
const QUIETED: [&str; 6] = ["A: Pre FX Enable", "A: Mod FX Enable", "A: Delay Enable", "A: Motion Seq Enable", "Reverb Enable", "Kaoss Enable"];
/// How long after a load the switch-offs are re-applied: Korg applies a state on its message
/// thread, after setState returns, and would turn them back on.
const QUIET_FOR: Duration = Duration::from_secs(3);
/// Wavetables kept read in memory (512 KB each).
const TABLE_CACHE: usize = 8;

/// The instance, which isn't Send: it's only ever used on the host's main thread.
struct MainThread(Instance);
unsafe impl Send for MainThread {}

/// The last samples played (mono), for the panel's scope.
pub struct Scope {
    pub samples: Vec<f32>,
    pub at: usize,
}

impl Scope {
    fn push(&mut self, s: f32) {
        self.samples[self.at] = s;
        self.at = (self.at + 1) % SCOPE_LEN;
    }

    /// The last `n` samples, oldest first.
    pub fn recent(&self, n: usize) -> Vec<f32> {
        let n = n.min(SCOPE_LEN);
        (0..n).map(|i| self.samples[(self.at + SCOPE_LEN - n + i) % SCOPE_LEN]).collect()
    }
}

/// What the panel shows of Layer A beyond its parameters.
#[derive(Clone, Default)]
pub struct LayerInfo {
    pub name: String,
    /// The routings in Layer A, described.
    pub routings: Vec<String>,
    /// Each oscillator's wavetable id (the default table's for all zeros).
    pub wavetables: [Option<[u8; 16]>; 4],
}

pub enum Library {
    NotRead,
    Reading,
    Ready(Vec<Entry>),
    Failed(String),
}

/// One kind of object in Korg's library, read on a thread the first time it's asked for.
struct Shelf {
    kind: &'static str,
    state: Arc<Mutex<Library>>,
}

impl Shelf {
    fn new(kind: &'static str) -> Self {
        Self { kind, state: Arc::new(Mutex::new(Library::NotRead)) }
    }

    fn get(&self) -> std::sync::MutexGuard<'_, Library> {
        let mut lib = self.state.lock().unwrap();
        if matches!(*lib, Library::NotRead) {
            *lib = Library::Reading;
            let (shared, kind) = (self.state.clone(), self.kind);
            std::thread::spawn(move || {
                let result = library::scan(&library::default_folder(), kind);
                *shared.lock().unwrap() = match result {
                    Ok(entries) => Library::Ready(entries),
                    Err(e) => Library::Failed(e.to_string()),
                };
            });
        }
        lib
    }

    /// The entry with this id, once the shelf is read.
    fn find(&self, uuid: &[u8; 16]) -> Option<Entry> {
        match &*self.get() {
            Library::Ready(entries) => entries.iter().find(|e| &e.uuid == uuid).cloned(),
            _ => None,
        }
    }
}

pub struct Korg {
    instance: Mutex<Option<MainThread>>,
    /// Korg's parameter id behind each control (by index into `controls::table()`).
    ids: OnceLock<Vec<Option<u32>>>,
    /// The parameter each MIDI controller moves (CCs, then aftertouch and pitch bend).
    midi: OnceLock<Vec<Option<u32>>>,
    pub audio: Mutex<Option<Engine>>,
    edits: Mutex<Vec<(u32, f64)>>,
    pub scope: Mutex<Scope>,
    /// The state last loaded or saved, and whether Korg still has to be given it.
    saved: Mutex<Vec<u8>>,
    pending: AtomicBool,
    layer: Mutex<LayerInfo>,
    programs: Shelf,
    tables: Shelf,
    samples: Mutex<HashMap<[u8; 16], Arc<Vec<f32>>>>,
    /// Korg's ids for QUIETED, and until when to keep them off after a load.
    quiet_ids: OnceLock<Vec<u32>>,
    quiet_until: Mutex<Option<Instant>>,
    /// True until the host restores a state: the saved state is still Legion's init.
    fresh: AtomicBool,
    /// Problems for the panel to show (no plugin found, a load that failed).
    problem: Mutex<Option<String>>,
    /// Bumped whenever something the panel caches changes.
    revision: AtomicU64,
    /// For trying the panel without Korg (LEGION_PREVIEW set): stand-in values per control.
    preview: Option<Mutex<std::collections::HashMap<usize, f64>>>,
}

impl Default for Korg {
    fn default() -> Self {
        Self {
            instance: Mutex::new(None),
            ids: OnceLock::new(),
            midi: OnceLock::new(),
            audio: Mutex::new(None),
            edits: Mutex::new(Vec::new()),
            scope: Mutex::new(Scope { samples: vec![0.0; SCOPE_LEN], at: 0 }),
            saved: Mutex::new(INIT_STATE.to_vec()),
            pending: AtomicBool::new(true),
            layer: Mutex::new(LayerInfo::default()),
            programs: Shelf::new("Program"),
            tables: Shelf::new("WaveTable"),
            samples: Mutex::new(HashMap::new()),
            quiet_ids: OnceLock::new(),
            quiet_until: Mutex::new(None),
            fresh: AtomicBool::new(true),
            problem: Mutex::new(None),
            revision: AtomicU64::new(0),
            preview: std::env::var_os("LEGION_PREVIEW").map(|_| Mutex::new(std::collections::HashMap::new())),
        }
    }
}

impl Korg {
    fn bump(&self) {
        self.revision.fetch_add(1, Ordering::AcqRel);
    }

    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }

    pub fn problem(&self) -> Option<String> {
        self.problem.lock().unwrap().clone()
    }

    fn report(&self, what: &str, e: impl std::fmt::Display) {
        *self.problem.lock().unwrap() = Some(format!("{what}: {e}"));
        self.bump();
    }

    /// Runs `f` on the instance, opening it first if needed (main thread only).
    fn with<R>(&self, f: impl FnOnce(&mut Instance) -> R) -> Option<R> {
        let mut slot = self.instance.lock().unwrap();
        if slot.is_none() {
            match self.open() {
                Ok(instance) => *slot = Some(MainThread(instance)),
                Err(e) => {
                    drop(slot);
                    self.report("Couldn't load multi/poly native", e);
                    return None;
                }
            }
        }
        slot.as_mut().map(|i| f(&mut i.0))
    }

    fn open(&self) -> Result<Instance> {
        let bundle = find_multipoly().ok_or("multi/poly native isn't in the VST3 folders")?;
        let (edits, _ignored) = std::sync::mpsc::channel();
        let instance = Instance::open(Module::load(&bundle)?, edits)?;
        let by_title: std::collections::HashMap<String, u32> = instance.parameters().into_iter().map(|p| (p.title, p.id)).collect();
        let _ = self.ids.set(controls::table().iter().map(|c| by_title.get(&c.title()).copied()).collect());
        let _ = self.midi.set((0..=PITCH_BEND).map(|cc| instance.midi_parameter(cc)).collect());
        let _ = self.quiet_ids.set(QUIETED.iter().filter_map(|t| by_title.get(*t).copied()).collect());
        Ok(instance)
    }

    // ---- life cycle (main thread) ------------------------------------------------------------

    /// Turns Korg on at the host's rate and block size, giving it the saved state if it hasn't
    /// had it yet, and hands the audio side to `process`. False when Korg couldn't start.
    pub fn activate(&self, sample_rate: f64, block: usize) -> bool {
        self.audio.lock().unwrap().take();
        let engine = self.with(|instance| {
            instance.activate(sample_rate, block);
            instance.engine(block)
        });
        match engine {
            Some(Ok(engine)) => *self.audio.lock().unwrap() = Some(engine),
            Some(Err(e)) => {
                self.report("Couldn't start multi/poly native's audio", e);
                return false;
            }
            None => return false,
        }
        if self.pending.swap(false, Ordering::AcqRel) {
            let state = self.saved.lock().unwrap().clone();
            self.give(&state, self.fresh.load(Ordering::Acquire));
        }
        true
    }

    pub fn deactivate(&self) {
        self.audio.lock().unwrap().take();
        if let Ok(mut slot) = self.instance.lock() {
            if let Some(i) = slot.as_mut() {
                i.0.deactivate();
            }
        }
    }

    /// Hands a whole state to Korg (main thread). Korg applies it on the message thread.
    /// `quiet` switches its effects, sequencing and Kaoss pad off once it has.
    fn give(&self, state: &[u8], quiet: bool) {
        match self.with(|i| i.set_state(state)) {
            Some(Ok(_)) => *self.problem.lock().unwrap() = None,
            Some(Err(e)) => self.report("multi/poly native refused the saved sound", e),
            None => {}
        }
        self.read_layer(state);
        if quiet {
            *self.quiet_until.lock().unwrap() = Some(Instant::now() + QUIET_FOR);
        }
    }

    /// Housekeeping on the main thread (the panel calls it as it redraws): keeps a freshly
    /// loaded sound's effects, sequencing and Kaoss pad off while Korg finishes loading it.
    pub fn tick(&self) {
        let mut until = self.quiet_until.lock().unwrap();
        let Some(deadline) = *until else { return };
        if Instant::now() > deadline {
            *until = None;
            return;
        }
        drop(until);
        let Some(ids) = self.quiet_ids.get() else { return };
        let on: Vec<u32> = {
            let slot = self.instance.lock().unwrap();
            let Some(i) = slot.as_ref() else { return };
            ids.iter().copied().filter(|&id| i.0.value(id) >= 0.5).collect()
        };
        for id in on {
            self.set_id(id, 0.0);
        }
    }

    // ---- saved state -----------------------------------------------------------------------

    /// A state the host restored: given to Korg at the next `activate`.
    pub fn restore(&self, state: Vec<u8>) {
        *self.saved.lock().unwrap() = state;
        self.fresh.store(false, Ordering::Release);
        self.pending.store(true, Ordering::Release);
    }

    /// The state to save: Korg's own, fresh, when it's running.
    pub fn current(&self) -> Vec<u8> {
        if !self.pending.load(Ordering::Acquire) {
            if let Some(Ok(state)) = self.with(|i| i.component_state()) {
                *self.saved.lock().unwrap() = state;
            }
        }
        self.saved.lock().unwrap().clone()
    }

    // ---- parameters (main thread) -------------------------------------------------------------

    fn korg_id(&self, control: usize) -> Option<u32> {
        self.ids.get()?.get(control).copied().flatten()
    }

    /// A control's value (normalized), if Korg is running and has the parameter.
    pub fn value(&self, control: usize) -> Option<f64> {
        if let Some(preview) = &self.preview {
            return Some(*preview.lock().unwrap().entry(control).or_insert(((control * 37) % 100) as f64 / 100.0));
        }
        let id = self.korg_id(control)?;
        let slot = self.instance.lock().unwrap();
        slot.as_ref().map(|i| i.0.value(id))
    }

    /// Korg's text for a control's value.
    pub fn text(&self, control: usize, value: f64) -> String {
        if self.preview.is_some() {
            return format!("{:.0}", value * 100.0);
        }
        let Some(id) = self.korg_id(control) else { return String::new() };
        let slot = self.instance.lock().unwrap();
        slot.as_ref().map(|i| i.0.value_text(id, value)).unwrap_or_default()
    }

    /// Sets a control on Korg's controller and queues it for its processor.
    pub fn set(&self, control: usize, value: f64) {
        let value = value.clamp(0.0, 1.0);
        if let Some(preview) = &self.preview {
            preview.lock().unwrap().insert(control, value);
            return;
        }
        if let Some(id) = self.korg_id(control) {
            self.set_id(id, value);
        }
    }

    /// Sets one of Korg's parameters on its controller and queues it for its processor.
    fn set_id(&self, id: u32, value: f64) {
        if let Some(i) = self.instance.lock().unwrap().as_ref() {
            i.0.set_value(id, value);
        }
        let mut edits = self.edits.lock().unwrap();
        edits.retain(|(e, _)| *e != id);
        edits.push((id, value));
    }

    pub fn control(&self, control: usize) -> &'static Control {
        &controls::table()[control]
    }

    // ---- the audio side (audio thread) -----------------------------------------------------------

    /// Hands the panel's edits to the engine, if the panel isn't adding one right now.
    pub fn take_edits(&self, engine: &mut Engine) {
        if let Ok(mut edits) = self.edits.try_lock() {
            for (id, value) in edits.drain(..) {
                engine.change(id, value, 0);
            }
        }
    }

    /// Passes one of the host's note or MIDI events to the engine, `offset` into its block.
    pub fn feed<S>(&self, engine: &mut Engine, event: &NoteEvent<S>, offset: i32) {
        let midi = |n: usize| self.midi.get().and_then(|m| m.get(n).copied().flatten());
        match *event {
            NoteEvent::NoteOn { channel, note, velocity, .. } => engine.note(Note::On { channel: channel as i16, pitch: note as i16, velocity }, offset),
            NoteEvent::NoteOff { channel, note, velocity, .. } => engine.note(Note::Off { channel: channel as i16, pitch: note as i16, velocity }, offset),
            NoteEvent::PolyPressure { channel, note, pressure, .. } => engine.note(Note::Pressure { channel: channel as i16, pitch: note as i16, pressure }, offset),
            NoteEvent::MidiCC { cc, value, .. } => {
                if let Some(id) = midi(cc as usize) {
                    engine.change(id, value as f64, offset);
                }
            }
            NoteEvent::MidiChannelPressure { pressure, .. } => {
                if let Some(id) = midi(AFTERTOUCH) {
                    engine.change(id, pressure as f64, offset);
                }
            }
            NoteEvent::MidiPitchBend { value, .. } => {
                if let Some(id) = midi(PITCH_BEND) {
                    engine.change(id, value as f64, offset);
                }
            }
            _ => {}
        }
    }

    /// Adds what was just played to the scope, if the panel isn't reading it right now.
    pub fn scope_push(&self, left: &[f32], right: Option<&[f32]>) {
        if let Ok(mut scope) = self.scope.try_lock() {
            for (i, &l) in left.iter().enumerate() {
                scope.push(right.map_or(l, |r| 0.5 * (l + r[i])));
            }
        }
    }

    // ---- Layer A (main thread) --------------------------------------------------------------------

    pub fn layer(&self) -> LayerInfo {
        self.layer.lock().unwrap().clone()
    }

    fn read_layer(&self, state: &[u8]) {
        let info = Performance::read(state)
            .map(|p| LayerInfo {
                name: p.layer_program_name(LAYER_A).unwrap_or_default().trim().to_string(),
                wavetables: std::array::from_fn(|osc| p.layer_wavetable(LAYER_A, osc).map(|t| if t == [0; 16] { DEFAULT_WAVETABLE } else { t })),
                routings: p
                    .routings()
                    .iter()
                    .filter(|r| r.layer == Some('A'))
                    .map(|r| format!("{} → {}", source_name(r.source).map_or(r.source.to_string(), str::to_string), r.intensity))
                    .collect(),
            })
            .unwrap_or_default();
        *self.layer.lock().unwrap() = info;
        self.bump();
    }

    /// Rewrites Korg's current state with `change` and reloads it (an edit-time action).
    fn rewrite(&self, what: &str, quiet: bool, change: impl FnOnce(&Performance) -> Result<Vec<u8>>) {
        let result = (|| -> Result<Vec<u8>> {
            let state = self.with(|i| i.component_state()).ok_or("multi/poly native isn't running")??;
            change(&Performance::read(&state)?)
        })();
        match result {
            Ok(state) => {
                self.give(&state, quiet);
                *self.saved.lock().unwrap() = state;
            }
            Err(e) => self.report(&format!("Couldn't {what}"), e),
        }
    }

    /// Puts a library Program into Layer A, with its effects, sequencing and Kaoss pad off.
    pub fn load_layer(&self, entry: &Entry) {
        let data = entry.data();
        self.rewrite(&format!("load \"{}\"", entry.name.trim()), true, |p| p.state_with_layer_program(LAYER_A, &data?, &entry.uuid));
    }

    /// Puts oscillator `osc` (0–3) of Layer A on a library wavetable.
    pub fn set_wavetable(&self, osc: usize, entry: &Entry) {
        self.rewrite(&format!("switch to \"{}\"", entry.name.trim()), false, |p| p.state_with_layer_wavetable(LAYER_A, osc, &entry.uuid));
    }

    /// A wavetable's name, once the library is read.
    pub fn table_name(&self, uuid: &[u8; 16]) -> Option<String> {
        self.tables.find(uuid).map(|e| e.name.trim().to_string())
    }

    /// One frame (one cycle, FRAME_LEN samples) of a wavetable, at `position` (0..1) along it.
    pub fn table_frame(&self, uuid: &[u8; 16], position: f32) -> Option<Vec<f32>> {
        let samples = {
            let mut cache = self.samples.lock().unwrap();
            match cache.get(uuid) {
                Some(s) => s.clone(),
                None => {
                    let s = Arc::new(self.tables.find(uuid)?.samples().ok()?);
                    if cache.len() >= TABLE_CACHE {
                        cache.clear();
                    }
                    cache.insert(*uuid, s.clone());
                    s
                }
            }
        };
        let frame = (position.clamp(0.0, 1.0) * (FRAMES - 1) as f32).round() as usize;
        Some(samples[frame * FRAME_LEN..(frame + 1) * FRAME_LEN].to_vec())
    }

    // ---- the library -------------------------------------------------------------------------------

    /// Korg's Programs (layer patches), read on a thread the first time they're asked for.
    pub fn programs(&self) -> std::sync::MutexGuard<'_, Library> {
        self.programs.get()
    }

    /// Korg's wavetables, likewise.
    pub fn tables(&self) -> std::sync::MutexGuard<'_, Library> {
        self.tables.get()
    }
}
