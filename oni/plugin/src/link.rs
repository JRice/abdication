//! The USB MIDI link to the Mask1EX, on a thread of its own.
//!
//! The Mask sends nothing back and can't be asked what it holds (mask-probe, Nov 2026), so
//! Oni is the source of truth. Edits go out as CCs as they happen. A whole voice goes out by
//! storing it in one user slot Oni owns and selecting that slot; that writes the synth's
//! memory, so it happens only when a saved voice loads or Send is pressed, never per edit.
//! Settings the Mask takes only inside a voice (name, layer, the velocity, mod wheel and
//! aftertouch routes) wait for the next Send.
//!
//! Only one Oni in a project holds the Mask at a time: the one last edited, sent or loaded.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{sleep, JoinHandle};
use std::time::{Duration, Instant};

use midir::{MidiOutput, MidiOutputConnection};

use crate::layout::{message, table};
use crate::voice::{select_user, Voice, COMMIT};

const PORT_HINT: &str = "mask";
const CHANNEL: u8 = 0;
/// The user voice Oni overwrites on every full send (Jeremy's choice).
pub const SCRATCH_SLOT: u16 = 199;
const RETRY: Duration = Duration::from_secs(2);
const WAKE: Duration = Duration::from_millis(15);
/// Gaps around the write and its commit; closer together they can leave the firmware stuck.
const BEFORE_WRITE: Duration = Duration::from_millis(60);
const BEFORE_COMMIT: Duration = Duration::from_millis(120);
const BEFORE_SELECT: Duration = Duration::from_millis(300);

/// Which Oni in this process holds the Mask.
static ACTIVE: AtomicU64 = AtomicU64::new(0);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sync {
    /// No Mask port found yet.
    Searching,
    /// Another Oni holds the Mask.
    Standby,
    /// The Mask hasn't been sent this voice.
    Unsent,
    /// The Mask plays this voice, bar settings that wait for Send.
    StoredPending,
    InSync,
}

enum Msg {
    Edit(usize, i16),
    /// Send the whole voice; `always` even if the Mask should already hold it.
    Recall { always: bool },
    Quit,
}

/// What the plugin and the panel share with the link thread.
pub struct Link {
    id: u64,
    saved: Arc<Mutex<Option<Vec<u8>>>>,
    voice: Mutex<Voice>,
    connected: AtomicBool,
    /// The Mask has been sent this voice since this Oni took hold of it.
    sent: AtomicBool,
    stored_pending: AtomicBool,
    revision: AtomicU64,
    tx: Sender<Msg>,
    rx: Mutex<Option<Receiver<Msg>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Link {
    /// `saved` is the plugin's persisted voice: the link keeps it current.
    pub fn new(saved: Arc<Mutex<Option<Vec<u8>>>>) -> Arc<Self> {
        let (tx, rx) = mpsc::channel();
        let voice = saved.lock().unwrap().as_deref().and_then(Voice::from_bytes).unwrap_or_default();
        Arc::new(Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            saved,
            voice: Mutex::new(voice),
            connected: AtomicBool::new(false),
            sent: AtomicBool::new(false),
            stored_pending: AtomicBool::new(false),
            revision: AtomicU64::new(1),
            tx,
            rx: Mutex::new(Some(rx)),
            worker: Mutex::new(None),
        })
    }

    /// Starts the thread (once). Until then commands queue up.
    pub fn start(self: &Arc<Self>) {
        let Some(rx) = self.rx.lock().unwrap().take() else { return };
        let link = self.clone();
        let handle = std::thread::Builder::new().name("oni-link".into()).spawn(move || Worker::new(link, rx).run());
        *self.worker.lock().unwrap() = handle.ok();
    }

    /// Ends the thread. The plugin calls this when it goes away (the thread holds the link,
    /// so dropping it can't).
    pub fn stop(&self) {
        let _ = self.tx.send(Msg::Quit);
        if let Some(h) = self.worker.lock().unwrap().take() {
            let _ = h.join();
        }
    }

    // ---- for the panel ------------------------------------------------------------

    pub fn revision(&self) -> u64 {
        self.revision.load(Ordering::Acquire)
    }

    pub fn voice(&self) -> Voice {
        self.voice.lock().unwrap().clone()
    }

    pub fn sync(&self) -> Sync {
        let flag = |a: &AtomicBool| a.load(Ordering::Relaxed);
        match () {
            _ if !flag(&self.connected) => Sync::Searching,
            _ if !self.active() && ACTIVE.load(Ordering::Relaxed) != 0 => Sync::Standby,
            _ if !flag(&self.sent) => Sync::Unsent,
            _ if flag(&self.stored_pending) => Sync::StoredPending,
            _ => Sync::InSync,
        }
    }

    /// Changes one setting here at once, and on the Mask as soon as the thread gets to it.
    pub fn set(&self, id: usize, value: i16) {
        let d = &table().defs[id];
        let value = d.clamp(value as i32);
        self.edit(|v| v.set(d.field, value));
        if d.stored() {
            self.stored_pending.store(true, Ordering::Relaxed);
        } else {
            let _ = self.tx.send(Msg::Edit(id, value));
        }
    }

    pub fn set_name(&self, name: &str) {
        self.edit(|v| v.set_name(name));
        self.stored_pending.store(true, Ordering::Relaxed);
    }

    /// Stores the voice in Oni's slot on the Mask and selects it.
    pub fn send(&self) {
        self.claim();
        let _ = self.tx.send(Msg::Recall { always: true });
    }

    /// The plugin's saved state may have changed (a project or preset loaded): make it sound.
    /// A new Oni with nothing saved doesn't overwrite the Mask's slot until Send is pressed
    /// (its edits still go out as CCs).
    pub fn adopt(&self) {
        let Some(saved) = self.saved.lock().unwrap().as_deref().and_then(Voice::from_bytes) else { return };
        *self.voice.lock().unwrap() = saved;
        self.bump();
        self.claim();
        let _ = self.tx.send(Msg::Recall { always: false });
    }

    // ---- shared -------------------------------------------------------------------

    /// Takes hold of the Mask; if another Oni had it, the Mask no longer plays this voice.
    fn claim(&self) {
        if ACTIVE.swap(self.id, Ordering::Relaxed) != self.id {
            self.sent.store(false, Ordering::Relaxed);
        }
    }

    fn active(&self) -> bool {
        ACTIVE.load(Ordering::Relaxed) == self.id
    }

    fn bump(&self) {
        self.revision.fetch_add(1, Ordering::AcqRel);
    }

    /// Applies an edit to the voice and the saved state.
    fn edit(&self, f: impl FnOnce(&mut Voice)) {
        let mut voice = self.voice.lock().unwrap();
        f(&mut voice);
        *self.saved.lock().unwrap() = Some(voice.bytes().to_vec());
        drop(voice);
        self.claim();
        self.bump();
    }

    fn flag(&self, flag: &AtomicBool, on: bool) {
        if flag.swap(on, Ordering::Relaxed) != on {
            self.bump();
        }
    }
}

// ---- the thread -----------------------------------------------------------------------

fn is_mask(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains(PORT_HINT) && !n.contains("bootloader")
}

fn mask_port_exists() -> bool {
    MidiOutput::new("Oni probe").map(|m| m.ports().iter().any(|p| m.port_name(p).is_ok_and(|n| is_mask(&n)))).unwrap_or(false)
}

fn open_mask() -> Option<MidiOutputConnection> {
    let output = MidiOutput::new("Oni out").ok()?;
    let port = output.ports().into_iter().find(|p| output.port_name(p).is_ok_and(|n| is_mask(&n)))?;
    output.connect(&port, "Oni").ok()
}

struct Worker {
    link: Arc<Link>,
    rx: Receiver<Msg>,
    out: Option<MidiOutputConnection>,
    next_try: Instant,
    /// The voice the Mask should be playing, as far as its CC-reachable settings go:
    /// the last one written, with every CC edit sent since applied.
    mirror: Option<Voice>,
    /// A recall asked for before the Mask was found.
    recall_waiting: bool,
}

impl Worker {
    fn new(link: Arc<Link>, rx: Receiver<Msg>) -> Self {
        Self { link, rx, out: None, next_try: Instant::now(), mirror: None, recall_waiting: false }
    }

    fn run(mut self) {
        loop {
            let now = Instant::now();
            if now >= self.next_try {
                self.next_try = now + RETRY;
                self.check_connection();
            }
            let first = match self.rx.recv_timeout(WAKE) {
                Ok(m) => Some(m),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            let queued: Vec<Msg> = first.into_iter().chain(self.rx.try_iter()).collect();
            if !self.link.active() {
                self.mirror = None; // another Oni has changed what the Mask plays
            }
            for m in queued {
                match m {
                    Msg::Quit => return,
                    Msg::Edit(id, value) => self.edit(id, value),
                    Msg::Recall { always } => self.recall(always),
                }
            }
        }
    }

    fn check_connection(&mut self) {
        if self.out.is_some() {
            if !mask_port_exists() {
                self.disconnect();
            }
        } else if let Some(out) = open_mask() {
            self.out = Some(out);
            self.link.flag(&self.link.connected, true);
            if std::mem::take(&mut self.recall_waiting) {
                self.recall(false);
            }
        }
    }

    fn disconnect(&mut self) {
        self.out = None;
        self.mirror = None;
        self.link.flag(&self.link.connected, false);
        self.link.flag(&self.link.sent, false);
    }

    /// False when there is no Mask or the send failed.
    fn transmit(&mut self, bytes: &[u8]) -> bool {
        let Some(out) = self.out.as_mut() else { return false };
        let ok = out.send(bytes).is_ok();
        if !ok {
            self.disconnect();
        }
        ok
    }

    fn edit(&mut self, id: usize, value: i16) {
        let d = &table().defs[id];
        let Some(cc) = message(d.wire, value, CHANNEL) else { return };
        if self.transmit(&cc) {
            if let Some(mirror) = self.mirror.as_mut() {
                mirror.set(d.field, value);
            }
        }
    }

    /// Stores the voice in Oni's slot and selects it, unless the Mask already plays it.
    fn recall(&mut self, always: bool) {
        let voice = self.link.voice();
        if !always && self.mirror.as_ref() == Some(&voice) {
            return;
        }
        if self.out.is_none() {
            self.recall_waiting = true;
            return;
        }
        let [bank, program] = select_user(SCRATCH_SLOT, CHANNEL);
        let steps: [(Duration, &[u8]); 4] = [
            (BEFORE_WRITE, &voice.write_message(SCRATCH_SLOT)),
            (BEFORE_COMMIT, &COMMIT),
            (BEFORE_SELECT, &bank),
            (Duration::ZERO, &program),
        ];
        for (wait, bytes) in steps {
            sleep(wait);
            if !self.transmit(bytes) {
                return;
            }
        }
        self.mirror = Some(voice);
        self.link.flag(&self.link.stored_pending, false);
        self.link.flag(&self.link.sent, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::voice::INIT;

    fn link(saved: Option<Vec<u8>>) -> (Arc<Link>, Arc<Mutex<Option<Vec<u8>>>>) {
        let saved = Arc::new(Mutex::new(saved));
        (Link::new(saved.clone()), saved)
    }

    #[test]
    fn a_new_oni_starts_from_init_and_saves_nothing_until_edited() {
        let (link, saved) = link(None);
        assert_eq!(link.voice().bytes(), &INIT);
        link.adopt();
        assert!(saved.lock().unwrap().is_none());
    }

    #[test]
    fn edits_reach_the_saved_state_clamped() {
        let (link, saved) = link(None);
        let t = table();
        let r0 = link.revision();
        link.set(t.id("filter.reso"), 99);
        assert!(link.revision() > r0);
        let stored = Voice::from_bytes(saved.lock().unwrap().as_ref().unwrap()).unwrap();
        assert_eq!(stored.get(t.def("filter.reso").field), 30);
    }

    #[test]
    fn stored_settings_wait_for_send() {
        let (link, _) = link(None);
        link.set(table().id("filter.cutoff"), 40);
        assert!(!link.stored_pending.load(Ordering::Relaxed));
        link.set(table().id("layer.semi"), 12);
        assert!(link.stored_pending.load(Ordering::Relaxed));
        assert_eq!(link.sync(), Sync::Searching, "no Mask in a test");
    }

    #[test]
    fn a_saved_voice_is_adopted() {
        let mut voice = Voice::default();
        voice.set_name("GLASSJAW");
        let (link, _) = link(Some(voice.bytes().to_vec()));
        link.adopt();
        assert_eq!(link.voice().name(), "GLASSJAW");
    }

    #[test]
    fn taking_the_mask_from_another_oni_means_it_must_be_sent_again() {
        let (a, _) = link(None);
        let (b, _) = link(None);
        a.claim();
        a.sent.store(true, Ordering::Relaxed);
        b.claim();
        a.claim();
        assert!(!a.sent.load(Ordering::Relaxed));
    }
}
