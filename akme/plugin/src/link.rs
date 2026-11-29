//! The two-way USB MIDI link to the Peak, on a thread of its own.
//!
//! Akmē opens the Peak's own port beside Bitwig (Windows MIDI Services lets several programs
//! share it). Edits from the panel go out as CCs, CC pairs or NRPNs; settings with no message
//! of their own go out inside a whole patch. Knob turns on the Peak come back as CCs and update
//! the patch; a program change on the Peak fetches the new patch. While the panel is open the
//! patch is also re-read now and then, to catch edits made in the Peak's menus (which send
//! nothing).
//!
//! Only one Akmē in a project listens to the Peak at a time: the one last edited, opened or
//! loaded. The others keep their saved patch untouched by knob turns meant for it.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use midir::{Ignore, MidiInput, MidiInputConnection, MidiOutput, MidiOutputConnection};

use crate::layout::{table, Def, Wire};
use crate::patch::{self, Patch};

const PORT_HINT: &str = "peak";
const CHANNEL: u8 = 0;
const RETRY: Duration = Duration::from_secs(2);
const WAKE: Duration = Duration::from_millis(15);
/// A setting with no message of its own waits this long for more edits before the whole
/// patch goes out.
const WHOLE_PATCH_DEBOUNCE: Duration = Duration::from_millis(60);
/// After a program change on the Peak, wait this long before asking for the new patch.
const AFTER_PROGRAM: Duration = Duration::from_millis(150);
/// While the panel is open: re-read the patch this often, once edits have settled this long.
const POLL: Duration = Duration::from_millis(1500);
const SETTLE: Duration = Duration::from_millis(1000);
const ANIMATE_CC: [u8; 2] = [114, 115];

/// Which Akmē in this process listens to the Peak.
static ACTIVE: AtomicU64 = AtomicU64::new(0);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Connection {
    Searching,
    Connected,
}

#[derive(Clone, Debug)]
pub struct Status {
    pub connection: Connection,
    /// The Peak has answered with a patch since connecting (or been sent ours).
    pub synced: bool,
    /// Another Akmē is the one listening to the Peak.
    pub standby: bool,
}

enum Msg {
    Send(usize, u8),
    Whole,
    Pull,
    Push,
    Adopt,
    Animate(usize, bool),
    Watch(bool),
    Midi(Vec<u8>),
    Quit,
}

/// What the plugin and the panel share with the link thread.
pub struct Link {
    id: u64,
    saved: Arc<Mutex<Option<Vec<u8>>>>,
    patch: Mutex<Option<Patch>>,
    status: Mutex<Status>,
    revision: AtomicU64,
    animate: [AtomicBool; 2],
    tx: Sender<Msg>,
    rx: Mutex<Option<Receiver<Msg>>>,
    worker: Mutex<Option<JoinHandle<()>>>,
}

impl Link {
    /// `saved` is the plugin's persisted dump: the link keeps it current.
    pub fn new(saved: Arc<Mutex<Option<Vec<u8>>>>) -> Arc<Self> {
        let (tx, rx) = mpsc::channel();
        let patch = saved.lock().unwrap().as_deref().and_then(Patch::from_dump);
        Arc::new(Self {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            saved,
            patch: Mutex::new(patch),
            status: Mutex::new(Status { connection: Connection::Searching, synced: false, standby: false }),
            revision: AtomicU64::new(1),
            animate: Default::default(),
            tx,
            rx: Mutex::new(Some(rx)),
            worker: Mutex::new(None),
        })
    }

    /// Starts the thread (once). Until then commands queue up.
    pub fn start(self: &Arc<Self>) {
        let Some(rx) = self.rx.lock().unwrap().take() else { return };
        let link = self.clone();
        let handle = std::thread::Builder::new().name("akme-link".into()).spawn(move || Worker::new(link, rx).run());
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

    pub fn patch(&self) -> Option<Patch> {
        self.patch.lock().unwrap().clone()
    }

    pub fn status(&self) -> Status {
        let mut s = self.status.lock().unwrap().clone();
        s.standby = ACTIVE.load(Ordering::Relaxed) != self.id;
        s
    }

    pub fn animate_on(&self, i: usize) -> bool {
        self.animate[i].load(Ordering::Relaxed)
    }

    /// Changes one setting here at once, and on the Peak as soon as the thread gets to it.
    pub fn set(&self, id: usize, value: u8) {
        let d = &table().defs[id];
        let value = d.clamp(value as i32);
        if self.edit(|p| p.set(d, value)) {
            let _ = self.tx.send(Msg::Send(id, value));
        }
    }

    pub fn set_name(&self, name: &str) {
        if self.edit(|p| p.set_name(name)) {
            let _ = self.tx.send(Msg::Whole);
        }
    }

    pub fn pull(&self) {
        self.claim();
        let _ = self.tx.send(Msg::Pull);
    }

    pub fn push(&self) {
        self.claim();
        let _ = self.tx.send(Msg::Push);
    }

    /// The plugin's saved state may have changed (a project or preset loaded): make it sound.
    pub fn adopt(&self) {
        let saved = self.saved.lock().unwrap().as_deref().and_then(Patch::from_dump);
        if saved.is_some() {
            *self.patch.lock().unwrap() = saved;
            self.bump();
        }
        self.claim();
        let _ = self.tx.send(Msg::Adopt);
    }

    pub fn animate(&self, i: usize, on: bool) {
        self.animate[i].store(on, Ordering::Relaxed);
        self.bump();
        let _ = self.tx.send(Msg::Animate(i, on));
    }

    /// The panel opened (true) or closed (false).
    pub fn watch(&self, on: bool) {
        if on {
            self.claim();
        }
        let _ = self.tx.send(Msg::Watch(on));
    }

    // ---- shared -------------------------------------------------------------------

    fn claim(&self) {
        ACTIVE.store(self.id, Ordering::Relaxed);
    }

    fn active(&self) -> bool {
        ACTIVE.load(Ordering::Relaxed) == self.id
    }

    fn bump(&self) {
        self.revision.fetch_add(1, Ordering::AcqRel);
    }

    /// Applies an edit to the patch and the saved state. False when there is no patch yet.
    fn edit(&self, f: impl FnOnce(&mut Patch)) -> bool {
        let mut guard = self.patch.lock().unwrap();
        let Some(p) = guard.as_mut() else { return false };
        f(p);
        *self.saved.lock().unwrap() = Some(p.bytes().to_vec());
        drop(guard);
        self.claim();
        self.bump();
        true
    }

    /// A patch from the Peak replaces ours.
    fn take(&self, p: Patch) {
        *self.saved.lock().unwrap() = Some(p.bytes().to_vec());
        *self.patch.lock().unwrap() = Some(p);
        self.bump();
    }

    fn set_status(&self, f: impl FnOnce(&mut Status)) {
        f(&mut self.status.lock().unwrap());
        self.bump();
    }
}

// ---- incoming CCs ---------------------------------------------------------------------

#[derive(Clone, Copy)]
enum Role {
    Single(usize),
    PairHigh(usize),
    PairLow(usize),
}

/// Turns the Peak's CCs, CC pairs and NRPNs back into (setting, value).
pub struct Decoder {
    by_cc: HashMap<u8, Role>,
    by_nrpn: HashMap<(u8, u8), usize>,
    nrpn: (u8, u8),
    high: HashMap<usize, u8>,
}

impl Default for Decoder {
    fn default() -> Self {
        let mut by_cc = HashMap::new();
        let mut by_nrpn = HashMap::new();
        for (i, d) in table().defs.iter().enumerate() {
            match d.wire {
                Wire::Cc(n) => {
                    by_cc.insert(n, Role::Single(i));
                }
                Wire::Cc14(n) => {
                    by_cc.insert(n, Role::PairHigh(i));
                    by_cc.insert(n + 32, Role::PairLow(i));
                }
                Wire::Nrpn(m, l) => {
                    by_nrpn.insert((m, l), i);
                }
                Wire::Patch => {}
            }
        }
        Self { by_cc, by_nrpn, nrpn: (127, 127), high: HashMap::new() }
    }
}

impl Decoder {
    pub fn feed(&mut self, bytes: &[u8]) -> Option<(usize, u8)> {
        let [status, number, value] = *bytes else { return None };
        if status & 0xF0 != 0xB0 {
            return None;
        }
        match number {
            99 => self.nrpn.0 = value,
            98 => self.nrpn.1 = value,
            6 => return self.by_nrpn.get(&self.nrpn).map(|&i| (i, value)),
            _ => match self.by_cc.get(&number)? {
                Role::Single(i) => return Some((*i, value)),
                Role::PairHigh(i) => {
                    self.high.insert(*i, value);
                    return Some((*i, value << 1));
                }
                Role::PairLow(i) => {
                    let high = *self.high.get(i)?;
                    return Some((*i, (high << 1) | (value >> 6)));
                }
            },
        }
        None
    }
}

// ---- the thread -----------------------------------------------------------------------

struct Peak {
    out: MidiOutputConnection,
    _input: MidiInputConnection<()>,
}

impl Peak {
    fn find(name: impl Fn(&str) -> bool) -> bool {
        MidiOutput::new("Akme probe")
            .map(|m| m.ports().iter().any(|p| m.port_name(p).is_ok_and(|n| name(&n))))
            .unwrap_or(false)
    }

    fn is_peak(name: &str) -> bool {
        let n = name.to_lowercase();
        n.contains(PORT_HINT) && !n.contains("bootloader")
    }

    fn open(tx: Sender<Msg>) -> Option<Self> {
        let mut input = MidiInput::new("Akme in").ok()?;
        input.ignore(Ignore::TimeAndActiveSense);
        let in_port = input.ports().into_iter().find(|p| input.port_name(p).is_ok_and(|n| Self::is_peak(&n)))?;
        let output = MidiOutput::new("Akme out").ok()?;
        let out_port = output.ports().into_iter().find(|p| output.port_name(p).is_ok_and(|n| Self::is_peak(&n)))?;
        let _input = input
            .connect(&in_port, "Akme", move |_, bytes, _| {
                let _ = tx.send(Msg::Midi(bytes.to_vec()));
            }, ())
            .ok()?;
        let out = output.connect(&out_port, "Akme").ok()?;
        Some(Self { out, _input })
    }
}

struct Worker {
    link: Arc<Link>,
    rx: Receiver<Msg>,
    peak: Option<Peak>,
    decoder: Decoder,
    next_try: Instant,
    pending: Vec<(usize, u8)>,
    whole_due: Option<Instant>,
    pull_due: Option<Instant>,
    watching: bool,
    last_edit: Instant,
    last_request: Instant,
    last_pushed: Option<Vec<u8>>,
}

impl Worker {
    fn new(link: Arc<Link>, rx: Receiver<Msg>) -> Self {
        let now = Instant::now();
        Self {
            link,
            rx,
            peak: None,
            decoder: Decoder::default(),
            next_try: now,
            pending: Vec::new(),
            whole_due: None,
            pull_due: None,
            watching: false,
            last_edit: now,
            last_request: now,
            last_pushed: None,
        }
    }

    fn run(mut self) {
        loop {
            let now = Instant::now();
            if now >= self.next_try {
                self.next_try = now + RETRY;
                self.check_connection();
            }
            let mut msgs = Vec::new();
            match self.rx.recv_timeout(WAKE) {
                Ok(m) => msgs.push(m),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            msgs.extend(self.rx.try_iter());
            for m in msgs {
                if !self.handle(m) {
                    return;
                }
            }
            self.flush();
        }
    }

    fn check_connection(&mut self) {
        if self.peak.is_some() {
            if !Peak::find(Peak::is_peak) {
                self.disconnect();
            }
            return;
        }
        let tx = self.link.tx.clone();
        if let Some(peak) = Peak::open(tx) {
            self.peak = Some(peak);
            self.last_pushed = None;
            self.link.set_status(|s| s.connection = Connection::Connected);
            self.adopt();
        }
    }

    fn disconnect(&mut self) {
        self.peak = None;
        self.link.set_status(|s| {
            s.connection = Connection::Searching;
            s.synced = false;
        });
    }

    fn handle(&mut self, m: Msg) -> bool {
        match m {
            Msg::Quit => return false,
            Msg::Send(id, v) => {
                self.last_edit = Instant::now();
                match self.pending.iter_mut().find(|(i, _)| *i == id) {
                    Some(slot) => slot.1 = v,
                    None => self.pending.push((id, v)),
                }
            }
            Msg::Whole => {
                self.last_edit = Instant::now();
                self.whole_due = Some(Instant::now() + WHOLE_PATCH_DEBOUNCE);
            }
            Msg::Pull => self.request(),
            Msg::Push => self.push(true),
            Msg::Adopt => self.adopt(),
            Msg::Animate(i, on) => self.send(&[0xB0 | CHANNEL, ANIMATE_CC[i], if on { 127 } else { 0 }]),
            Msg::Watch(on) => self.watching = on,
            Msg::Midi(bytes) => self.incoming(&bytes),
        }
        true
    }

    /// The saved patch is the truth when there is one; otherwise the Peak's is.
    fn adopt(&mut self) {
        if self.link.patch().is_some() {
            self.push(false);
        } else {
            self.request();
        }
    }

    fn request(&mut self) {
        self.last_request = Instant::now();
        self.send(&patch::request());
    }

    fn push(&mut self, always: bool) {
        let Some(p) = self.link.patch() else { return };
        let message = p.replace_message();
        if !always && self.last_pushed.as_ref() == Some(&message) {
            return;
        }
        self.send(&message);
        if self.peak.is_some() {
            self.last_pushed = Some(message);
            self.whole_due = None;
            self.link.set_status(|s| s.synced = true);
        }
    }

    fn send(&mut self, bytes: &[u8]) {
        let Some(peak) = self.peak.as_mut() else { return };
        if peak.out.send(bytes).is_err() {
            self.disconnect();
        }
    }

    fn flush(&mut self) {
        let now = Instant::now();
        for (id, v) in std::mem::take(&mut self.pending) {
            let d: &Def = &table().defs[id];
            match patch::messages(d.wire, v, CHANNEL) {
                Some(msgs) => msgs.iter().for_each(|m| self.send(m)),
                None => self.whole_due = Some(now + WHOLE_PATCH_DEBOUNCE),
            }
        }
        if self.whole_due.is_some_and(|t| now >= t) {
            self.push(true);
        }
        if self.pull_due.is_some_and(|t| now >= t) {
            self.pull_due = None;
            self.request();
        }
        let quiet = now.duration_since(self.last_edit) >= SETTLE && now.duration_since(self.last_request) >= POLL;
        if self.watching && self.peak.is_some() && self.link.active() && quiet && self.whole_due.is_none() {
            self.request();
        }
    }

    fn incoming(&mut self, bytes: &[u8]) {
        if !self.link.active() {
            return;
        }
        if bytes.first() == Some(&0xF0) {
            // An answer to our request, unless we've edited since asking.
            if let Some(p) = Patch::from_dump(bytes) {
                if self.last_edit <= self.last_request && self.pending.is_empty() && self.whole_due.is_none() {
                    if self.link.patch().as_ref() != Some(&p) {
                        self.link.take(p);
                    }
                    self.link.set_status(|s| s.synced = true);
                }
            }
            return;
        }
        if bytes.first().is_some_and(|s| s & 0xF0 == 0xC0) {
            self.pull_due = Some(Instant::now() + AFTER_PROGRAM);
            return;
        }
        if let Some((id, v)) = self.decoder.feed(bytes) {
            let d = &table().defs[id];
            self.link.edit(|p| p.set(d, v));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_peaks_knobs() {
        let t = table();
        let mut d = Decoder::default();
        // Osc 1 Coarse turned to 203: CC 14 = 101, then CC 46 = 64 (from peak-probe's log).
        assert_eq!(d.feed(&[0xB0, 14, 101]), Some((t.id("osc1.coarse"), 202)));
        assert_eq!(d.feed(&[0xB0, 46, 64]), Some((t.id("osc1.coarse"), 203)));
        assert_eq!(d.feed(&[0xB0, 76, 53]), Some((t.id("filter.osc3"), 53)));
        // CC 38 is Osc 2's Env2 > Pitch on the Peak, never an NRPN data LSB.
        assert_eq!(d.feed(&[0xB0, 38, 70]), Some((t.id("osc2.env2_pitch"), 70)));
        assert_eq!(d.feed(&[0xB0, 99, 3]), None);
        assert_eq!(d.feed(&[0xB0, 98, 3]), None);
        assert_eq!(d.feed(&[0xB0, 6, 18]), Some((t.id("mod3.dest"), 18)));
        assert_eq!(d.feed(&[0x90, 60, 100]), None);
        assert_eq!(d.feed(&[0xB0, 32, 1]), None, "bank select isn't a pair's low half");
    }

    #[test]
    fn a_low_half_without_its_high_half_is_ignored() {
        let mut d = Decoder::default();
        assert_eq!(d.feed(&[0xB0, 61, 64]), None);
    }

    #[test]
    fn edits_reach_the_saved_state() {
        let saved = Arc::new(Mutex::new(Some(crate::patch::tests::TARDIS.to_vec())));
        let link = Link::new(saved.clone());
        let t = table();
        let r0 = link.revision();
        link.set(t.id("filter.res"), 99);
        assert!(link.revision() > r0);
        let stored = Patch::from_dump(saved.lock().unwrap().as_ref().unwrap()).unwrap();
        assert_eq!(stored.get(&t.defs[t.id("filter.res")]), 99);
        link.set(t.id("voice.octave"), 0);
        assert_eq!(link.patch().unwrap().get(&t.defs[t.id("voice.octave")]), 61, "clamped to the range");
    }

    #[test]
    fn nothing_to_edit_before_a_patch_arrives() {
        let link = Link::new(Arc::new(Mutex::new(None)));
        link.set(table().id("filter.res"), 99);
        assert!(link.patch().is_none());
    }
}
