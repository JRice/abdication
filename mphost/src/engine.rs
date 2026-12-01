//! The audio side of a hosted plugin: its processor with buffers for every bus, the note
//! events and parameter changes handed to each process() call, and one call per block.
//! Everything here lives on one audio thread and allocates nothing once built.

use std::cell::{Cell, RefCell};
use vst3::Steinberg::Vst::Event_::EventFlags_::kIsLive;
use vst3::Steinberg::Vst::Event_::EventTypes_::{kNoteOffEvent, kNoteOnEvent, kPolyPressureEvent};
use vst3::Steinberg::Vst::ProcessModes_::kRealtime;
use vst3::Steinberg::Vst::SymbolicSampleSizes_::kSample32;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{Class, ComPtr, ComWrapper};

/// Most events and parameter changes one block can carry (more are dropped).
const MAX_EVENTS: usize = 512;
const MAX_QUEUES: usize = 256;
const MAX_POINTS: usize = 16;

/// Channel counts of a processor's audio buses.
#[derive(Clone, Default, Debug)]
pub struct BusLayout {
    pub inputs: Vec<i32>,
    pub outputs: Vec<i32>,
}

/// A note event for a process() call, `offset` samples into its block.
#[derive(Clone, Copy, Debug)]
pub enum Note {
    On { channel: i16, pitch: i16, velocity: f32 },
    Off { channel: i16, pitch: i16, velocity: f32 },
    Pressure { channel: i16, pitch: i16, pressure: f32 },
}

impl Note {
    pub fn event(self, offset: i32) -> Event {
        let mut event: Event = unsafe { std::mem::zeroed() };
        event.flags = kIsLive as u16;
        event.sampleOffset = offset;
        match self {
            Note::On { channel, pitch, velocity } => {
                event.r#type = kNoteOnEvent as u16;
                event.__field0.noteOn = NoteOnEvent { channel, pitch, tuning: 0.0, velocity, length: 0, noteId: -1 };
            }
            Note::Off { channel, pitch, velocity } => {
                event.r#type = kNoteOffEvent as u16;
                event.__field0.noteOff = NoteOffEvent { channel, pitch, velocity, noteId: -1, tuning: 0.0 };
            }
            Note::Pressure { channel, pitch, pressure } => {
                event.r#type = kPolyPressureEvent as u16;
                event.__field0.polyPressure = PolyPressureEvent { channel, pitch, pressure, noteId: -1 };
            }
        }
        event
    }
}

// ---- Events ----------------------------------------------------------------------------------

struct EventList(RefCell<Vec<Event>>);

impl Class for EventList {
    type Interfaces = (IEventList,);
}

impl IEventListTrait for EventList {
    unsafe fn getEventCount(&self) -> int32 {
        self.0.borrow().len() as int32
    }

    unsafe fn getEvent(&self, index: int32, e: *mut Event) -> tresult {
        match self.0.borrow().get(index as usize) {
            Some(event) if !e.is_null() => {
                *e = *event;
                kResultOk
            }
            _ => kInvalidArgument,
        }
    }

    unsafe fn addEvent(&self, e: *mut Event) -> tresult {
        let mut list = self.0.borrow_mut();
        if e.is_null() || list.len() >= MAX_EVENTS {
            return kResultFalse;
        }
        list.push(*e);
        kResultOk
    }
}

// ---- Parameter changes -------------------------------------------------------------------------

struct Queue {
    id: Cell<ParamID>,
    points: RefCell<Vec<(int32, ParamValue)>>,
}

impl Class for Queue {
    type Interfaces = (IParamValueQueue,);
}

impl IParamValueQueueTrait for Queue {
    unsafe fn getParameterId(&self) -> ParamID {
        self.id.get()
    }

    unsafe fn getPointCount(&self) -> int32 {
        self.points.borrow().len() as int32
    }

    unsafe fn getPoint(&self, index: int32, offset: *mut int32, value: *mut ParamValue) -> tresult {
        match self.points.borrow().get(index as usize) {
            Some(&(o, v)) if !offset.is_null() && !value.is_null() => {
                *offset = o;
                *value = v;
                kResultOk
            }
            _ => kInvalidArgument,
        }
    }

    unsafe fn addPoint(&self, offset: int32, value: ParamValue, index: *mut int32) -> tresult {
        let mut points = self.points.borrow_mut();
        if points.len() >= MAX_POINTS {
            return kResultFalse;
        }
        points.push((offset, value));
        if !index.is_null() {
            *index = points.len() as int32 - 1;
        }
        kResultOk
    }
}

/// A fixed pool of queues, handed out one per parameter each block.
struct Changes {
    queues: Vec<ComWrapper<Queue>>,
    pointers: Vec<ComPtr<IParamValueQueue>>,
    used: Cell<usize>,
}

impl Changes {
    fn new() -> Self {
        let queues: Vec<_> = (0..MAX_QUEUES).map(|_| ComWrapper::new(Queue { id: Cell::new(0), points: RefCell::new(Vec::with_capacity(MAX_POINTS)) })).collect();
        let pointers = queues.iter().map(|q| q.to_com_ptr::<IParamValueQueue>().expect("Queue implements IParamValueQueue")).collect();
        Self { queues, pointers, used: Cell::new(0) }
    }

    fn clear(&self) {
        for q in &self.queues[..self.used.get()] {
            q.points.borrow_mut().clear();
        }
        self.used.set(0);
    }

    /// The queue for `id`, taking a fresh one from the pool the first time in a block.
    fn queue(&self, id: ParamID) -> Option<usize> {
        let used = self.used.get();
        if let Some(i) = self.queues[..used].iter().position(|q| q.id.get() == id) {
            return Some(i);
        }
        (used < MAX_QUEUES).then(|| {
            self.queues[used].id.set(id);
            self.used.set(used + 1);
            used
        })
    }

    fn add(&self, id: ParamID, offset: i32, value: f64) {
        if let Some(i) = self.queue(id) {
            unsafe { self.queues[i].addPoint(offset, value, std::ptr::null_mut()) };
        }
    }
}

impl Class for Changes {
    type Interfaces = (IParameterChanges,);
}

impl IParameterChangesTrait for Changes {
    unsafe fn getParameterCount(&self) -> int32 {
        self.used.get() as int32
    }

    unsafe fn getParameterData(&self, index: int32) -> *mut IParamValueQueue {
        if (index as usize) < self.used.get() {
            self.pointers[index as usize].as_ptr()
        } else {
            std::ptr::null_mut()
        }
    }

    unsafe fn addParameterData(&self, id: *const ParamID, index: *mut int32) -> *mut IParamValueQueue {
        match (id.is_null(), self.queue(if id.is_null() { 0 } else { *id })) {
            (false, Some(i)) => {
                if !index.is_null() {
                    *index = i as int32;
                }
                self.pointers[i].as_ptr()
            }
            _ => std::ptr::null_mut(),
        }
    }
}

// ---- Buffers ---------------------------------------------------------------------------------

/// Buffers for every bus, and the AudioBusBuffers pointing into them.
struct Buses {
    _samples: Vec<Vec<f32>>,
    _pointers: Vec<Vec<*mut f32>>,
    buffers: Vec<AudioBusBuffers>,
    block: usize,
}

impl Buses {
    fn new(channels: &[i32], block: usize) -> Self {
        let mut samples: Vec<Vec<f32>> = Vec::new();
        let mut pointers: Vec<Vec<*mut f32>> = Vec::new();
        for &count in channels {
            let start = samples.len();
            samples.extend((0..count).map(|_| vec![0.0; block]));
            pointers.push(samples[start..].iter_mut().map(|s| s.as_mut_ptr()).collect());
        }
        let buffers = channels
            .iter()
            .zip(pointers.iter_mut())
            .map(|(&count, ptrs)| AudioBusBuffers { numChannels: count, silenceFlags: 0, __field0: AudioBusBuffers__type0 { channelBuffers32: ptrs.as_mut_ptr() } })
            .collect();
        Self { _samples: samples, _pointers: pointers, buffers, block }
    }

    fn channel(&self, bus: usize, channel: usize, frames: usize) -> &[f32] {
        let bus = &self.buffers[bus];
        unsafe { std::slice::from_raw_parts(*bus.__field0.channelBuffers32.add(channel), frames.min(self.block)) }
    }

    fn silence(&mut self) {
        for bus in &mut self.buffers {
            for c in 0..bus.numChannels as usize {
                unsafe { std::slice::from_raw_parts_mut(*bus.__field0.channelBuffers32.add(c), self.block).fill(0.0) };
            }
            bus.silenceFlags = if bus.numChannels > 0 { (1u64 << bus.numChannels) - 1 } else { 0 };
        }
    }
}

// ---- The engine --------------------------------------------------------------------------------

/// The processor and everything one block needs. Move it to the audio thread and call
/// `render` there; hosts call processors from that thread by design.
pub struct Engine {
    processor: ComPtr<IAudioProcessor>,
    inputs: Buses,
    outputs: Buses,
    events: ComWrapper<EventList>,
    events_ptr: ComPtr<IEventList>,
    changes: ComWrapper<Changes>,
    changes_ptr: ComPtr<IParameterChanges>,
    block: usize,
    processing: bool,
}

unsafe impl Send for Engine {}

impl Engine {
    pub fn new(processor: ComPtr<IAudioProcessor>, layout: &BusLayout, block: usize) -> Self {
        let events = ComWrapper::new(EventList(RefCell::new(Vec::with_capacity(MAX_EVENTS))));
        let events_ptr = events.to_com_ptr::<IEventList>().expect("EventList implements IEventList");
        let changes = ComWrapper::new(Changes::new());
        let changes_ptr = changes.to_com_ptr::<IParameterChanges>().expect("Changes implements IParameterChanges");
        Self {
            processor,
            inputs: Buses::new(&layout.inputs, block),
            outputs: Buses::new(&layout.outputs, block),
            events,
            events_ptr,
            changes,
            changes_ptr,
            block,
            processing: false,
        }
    }

    /// The longest block one `render` takes.
    pub fn block(&self) -> usize {
        self.block
    }

    /// Queues a note for the next `render`, `offset` samples into it.
    pub fn note(&mut self, note: Note, offset: i32) {
        let mut list = self.events.0.borrow_mut();
        if list.len() < MAX_EVENTS {
            list.push(note.event(offset));
        }
    }

    /// Queues a parameter change for the next `render`.
    pub fn change(&mut self, id: ParamID, value: f64, offset: i32) {
        self.changes.add(id, offset, value);
    }

    /// Runs one block of `frames` (at most `block()`), with the queued notes and changes.
    pub fn render(&mut self, frames: usize) {
        if !self.processing {
            unsafe { self.processor.setProcessing(1) };
            self.processing = true;
        }
        let frames = frames.min(self.block);
        self.inputs.silence();
        self.outputs.silence();
        let mut data = ProcessData {
            processMode: kRealtime as int32,
            symbolicSampleSize: kSample32 as int32,
            numSamples: frames as int32,
            numInputs: self.inputs.buffers.len() as int32,
            numOutputs: self.outputs.buffers.len() as int32,
            inputs: self.inputs.buffers.as_mut_ptr(),
            outputs: self.outputs.buffers.as_mut_ptr(),
            inputParameterChanges: self.changes_ptr.as_ptr(),
            outputParameterChanges: std::ptr::null_mut(),
            inputEvents: self.events_ptr.as_ptr(),
            outputEvents: std::ptr::null_mut(),
            processContext: std::ptr::null_mut(),
        };
        unsafe { self.processor.process(&mut data) };
        self.events.0.borrow_mut().clear();
        self.changes.clear();
    }

    /// Channels on the first output bus.
    pub fn output_channels(&self) -> usize {
        self.outputs.buffers.first().map_or(0, |b| b.numChannels as usize)
    }

    /// One channel of the first output bus, as the last `render` left it.
    pub fn output(&self, channel: usize, frames: usize) -> &[f32] {
        self.outputs.channel(0, channel, frames)
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        if self.processing {
            unsafe { self.processor.setProcessing(0) };
        }
    }
}
