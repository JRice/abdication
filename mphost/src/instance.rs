//! One instance of a hosted plugin, set up the way a DAW would: component and controller
//! initialized with our host, connected to each other, the controller given the component's
//! state and our edit recorder. `activate` sets up processing at the host's rate and block
//! size; `engine` gives the audio side (see `engine`) to run on the audio thread.
//!
//! Every call here belongs on the host's main (UI) thread, which must also be dispatching
//! window messages: JUCE plugins apply a loaded state there.

use crate::engine::{BusLayout, Engine};
use crate::host::{Edit, Handler, Host, MemoryStream};
use crate::module::{Module, AUDIO_MODULE_CLASS};
use crate::strings::from_utf16;
use crate::{check, Result};
use vst3::Steinberg::Vst::ControllerNumbers_::{kAfterTouch, kPitchBend};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};
use vst3::Steinberg::Vst::BusDirections_::{kInput, kOutput};
use vst3::Steinberg::Vst::MediaTypes_::{kAudio, kEvent};
use vst3::Steinberg::Vst::ParameterInfo_::ParameterFlags_::*;
use vst3::Steinberg::Vst::ProcessModes_::kRealtime;
use vst3::Steinberg::Vst::SymbolicSampleSizes_::kSample32;
use vst3::Steinberg::Vst::*;
use vst3::Steinberg::*;
use vst3::{ComPtr, ComWrapper};

pub struct Param {
    pub index: i32,
    pub id: ParamID,
    pub title: String,
    pub short_title: String,
    pub units: String,
    pub steps: i32,
    pub default: f64,
    pub unit: i32,
    pub flags: i32,
}

impl Param {
    pub fn has(&self, flag: ParameterInfo_::ParameterFlags) -> bool {
        self.flags & flag != 0
    }

    pub fn automatable(&self) -> bool {
        self.has(kCanAutomate)
    }

    pub fn flag_names(&self) -> String {
        const NAMES: [(i32, &str); 7] = [
            (kCanAutomate, "automate"),
            (kIsReadOnly, "read-only"),
            (kIsWrapAround, "wrap"),
            (kIsList, "list"),
            (kIsHidden, "hidden"),
            (kIsProgramChange, "program-change"),
            (kIsBypass, "bypass"),
        ];
        let names: Vec<&str> = NAMES.iter().filter(|(bit, _)| self.has(*bit)).map(|(_, n)| *n).collect();
        names.join(" ")
    }
}

pub struct Unit {
    pub id: i32,
    pub parent: i32,
    pub name: String,
}

/// MIDI controllers a VST3 host turns into parameter changes: the 128 CCs, then these.
pub const AFTERTOUCH: usize = 128;
pub const PITCH_BEND: usize = 129;

pub struct Instance {
    pub class_name: String,
    /// Whether the controller is its own object (rather than the component itself).
    pub separate_controller: bool,
    /// Calls that failed during setup but didn't stop it, for the report.
    pub warnings: Vec<String>,
    layout: BusLayout,
    active: bool,
    /// The parameter each MIDI controller (CC 0–127, aftertouch, pitch bend) on channel 1 moves.
    midi: Vec<Option<ParamID>>,
    controller: ComPtr<IEditController>,
    component: ComPtr<IComponent>,
    connection: Option<(ComPtr<IConnectionPoint>, ComPtr<IConnectionPoint>)>,
    _handler: ComWrapper<Handler>,
    _host: ComWrapper<Host>,
    // Last, so the library outlives every object it made.
    _module: Module,
}

fn host_context(host: &ComWrapper<Host>) -> *mut FUnknown {
    host.to_com_ptr::<IHostApplication>().expect("Host implements IHostApplication").as_ptr() as *mut FUnknown
}

impl Instance {
    pub fn open(module: Module, edits: Sender<(Instant, Edit)>) -> Result<Self> {
        let class = module
            .classes()
            .into_iter()
            .find(|c| c.category == AUDIO_MODULE_CLASS)
            .ok_or("the module has no Audio Module Class")?;
        let host = ComWrapper::new(Host);
        let component: ComPtr<IComponent> = module.create(&class.cid).ok_or("couldn't create the component")?;
        check(unsafe { component.initialize(host_context(&host)) }, "component initialize")?;

        let (controller, separate_controller) = match component.cast::<IEditController>() {
            Some(controller) => (controller, false),
            None => {
                let mut cid: TUID = [0; 16];
                check(unsafe { component.getControllerClassId(&mut cid) }, "getControllerClassId")?;
                let controller: ComPtr<IEditController> = module.create(&cid).ok_or("couldn't create the controller")?;
                check(unsafe { controller.initialize(host_context(&host)) }, "controller initialize")?;
                (controller, true)
            }
        };

        let handler = ComWrapper::new(Handler::new(edits));
        let mut plugin = Self {
            class_name: class.name,
            separate_controller,
            warnings: Vec::new(),
            layout: BusLayout::default(),
            active: false,
            midi: Vec::new(),
            controller,
            component,
            connection: None,
            _handler: handler,
            _host: host,
            _module: module,
        };
        plugin.connect();
        plugin.attach_handler();
        plugin.sync_controller();
        plugin.map_midi();
        Ok(plugin)
    }

    fn warn(&mut self, result: tresult, what: &str) {
        if let Err(e) = check(result, what) {
            self.warnings.push(e.to_string());
        }
    }

    fn connect(&mut self) {
        if !self.separate_controller {
            return;
        }
        if let (Some(a), Some(b)) = (self.component.cast::<IConnectionPoint>(), self.controller.cast::<IConnectionPoint>()) {
            let results = unsafe { (a.connect(b.as_ptr()), b.connect(a.as_ptr())) };
            self.warn(results.0, "component connect");
            self.warn(results.1, "controller connect");
            self.connection = Some((a, b));
        } else {
            self.warnings.push("component or controller has no IConnectionPoint".into());
        }
    }

    fn attach_handler(&mut self) {
        let handler = self._handler.to_com_ptr::<IComponentHandler>().expect("Handler implements IComponentHandler");
        let result = unsafe { self.controller.setComponentHandler(handler.as_ptr()) };
        self.warn(result, "setComponentHandler");
    }

    /// Hosts hand the component's state to a separate controller so the two agree.
    fn sync_controller(&mut self) {
        if !self.separate_controller {
            return;
        }
        match self.component_state() {
            Ok(state) => {
                let stream = stream_ptr(&ComWrapper::new(MemoryStream::holding(state)));
                let result = unsafe { self.controller.setComponentState(stream.as_ptr()) };
                self.warn(result, "setComponentState");
            }
            Err(e) => self.warnings.push(e.to_string()),
        }
    }

    fn map_midi(&mut self) {
        let mapping = self.controller.cast::<IMidiMapping>();
        self.midi = (0..=PITCH_BEND)
            .map(|cc| {
                let number = match cc {
                    AFTERTOUCH => kAfterTouch as CtrlNumber,
                    PITCH_BEND => kPitchBend as CtrlNumber,
                    n => n as CtrlNumber,
                };
                let mapping = mapping.as_ref()?;
                let mut id: ParamID = 0;
                (unsafe { mapping.getMidiControllerAssignment(0, 0, number, &mut id) } == kResultOk).then_some(id)
            })
            .collect();
    }

    /// The parameter a MIDI controller moves (CC number, AFTERTOUCH or PITCH_BEND).
    pub fn midi_parameter(&self, controller: usize) -> Option<ParamID> {
        self.midi.get(controller).copied().flatten()
    }

    /// Sets up processing at `sample_rate` with blocks of at most `block` samples and turns
    /// the plugin on (every bus active). Turns it off first if it was on.
    pub fn activate(&mut self, sample_rate: f64, block: usize) {
        self.deactivate();
        if let Some(processor) = self.component.cast::<IAudioProcessor>() {
            let mut setup = ProcessSetup {
                processMode: kRealtime as int32,
                symbolicSampleSize: kSample32 as int32,
                maxSamplesPerBlock: block as int32,
                sampleRate: sample_rate,
            };
            let result = unsafe { processor.setupProcessing(&mut setup) };
            self.warn(result, "setupProcessing");
        }
        self.layout = BusLayout { inputs: self.activate_audio_buses(kInput as BusDirection), outputs: self.activate_audio_buses(kOutput as BusDirection) };
        if unsafe { self.component.getBusCount(kEvent as MediaType, kInput as BusDirection) } > 0 {
            let result = unsafe { self.component.activateBus(kEvent as MediaType, kInput as BusDirection, 0, 1) };
            self.warn(result, "activateBus (events)");
        }
        let result = unsafe { self.component.setActive(1) };
        self.warn(result, "setActive");
        self.active = true;
    }

    /// Turns the plugin off. Drop its `Engine` first.
    pub fn deactivate(&mut self) {
        if self.active {
            unsafe { self.component.setActive(0) };
            self.active = false;
        }
    }

    /// Activates every audio bus in `direction` and answers their channel counts.
    fn activate_audio_buses(&mut self, direction: BusDirection) -> Vec<i32> {
        let media = kAudio as MediaType;
        let count = unsafe { self.component.getBusCount(media, direction) };
        (0..count)
            .map(|i| {
                let mut info: BusInfo = unsafe { std::mem::zeroed() };
                unsafe { self.component.getBusInfo(media, direction, i, &mut info) };
                let result = unsafe { self.component.activateBus(media, direction, i, 1) };
                self.warn(result, "activateBus (audio)");
                info.channelCount
            })
            .collect()
    }

    /// The audio side, for blocks of at most `block` samples (as given to `activate`).
    pub fn engine(&self, block: usize) -> Result<Engine> {
        let processor = self.component.cast::<IAudioProcessor>().ok_or("the component has no IAudioProcessor")?;
        Ok(Engine::new(processor, &self.layout, block))
    }

    pub fn audio_layout(&self) -> &BusLayout {
        &self.layout
    }

    /// Loads a whole saved state, as a DAW does when it opens a project; answers how long
    /// the component took.
    pub fn set_state(&self, state: &[u8]) -> Result<Duration> {
        let stream = stream_ptr(&ComWrapper::new(MemoryStream::holding(state.to_vec())));
        let started = Instant::now();
        check(unsafe { self.component.setState(stream.as_ptr()) }, "component setState")?;
        let took = started.elapsed();
        if self.separate_controller {
            let stream = stream_ptr(&ComWrapper::new(MemoryStream::holding(state.to_vec())));
            unsafe { self.controller.setComponentState(stream.as_ptr()) }; // multi/poly doesn't implement it
        }
        Ok(took)
    }

    pub fn parameters(&self) -> Vec<Param> {
        (0..unsafe { self.controller.getParameterCount() })
            .filter_map(|index| {
                let mut info: ParameterInfo = unsafe { std::mem::zeroed() };
                (unsafe { self.controller.getParameterInfo(index, &mut info) } == kResultOk).then(|| Param {
                    index,
                    id: info.id,
                    title: from_utf16(&info.title),
                    short_title: from_utf16(&info.shortTitle),
                    units: from_utf16(&info.units),
                    steps: info.stepCount,
                    default: info.defaultNormalizedValue,
                    unit: info.unitId,
                    flags: info.flags,
                })
            })
            .collect()
    }

    pub fn value(&self, id: ParamID) -> f64 {
        unsafe { self.controller.getParamNormalized(id) }
    }

    /// Sets a parameter on the controller side, as a host does when it automates one. The
    /// processor must get the same change through `Engine::change`.
    pub fn set_value(&self, id: ParamID, value: f64) {
        unsafe { self.controller.setParamNormalized(id, value.clamp(0.0, 1.0)) };
    }

    /// The plugin's own text for a normalized value of parameter `id`.
    pub fn value_text(&self, id: ParamID, value: f64) -> String {
        let mut text: String128 = [0; 128];
        match unsafe { self.controller.getParamStringByValue(id, value, &mut text) } {
            r if r == kResultOk => from_utf16(&text),
            _ => "?".into(),
        }
    }

    pub fn units(&self) -> Vec<Unit> {
        let Some(info) = self.controller.cast::<IUnitInfo>() else { return Vec::new() };
        (0..unsafe { info.getUnitCount() })
            .filter_map(|i| {
                let mut unit: UnitInfo = unsafe { std::mem::zeroed() };
                (unsafe { info.getUnitInfo(i, &mut unit) } == kResultOk).then(|| Unit {
                    id: unit.id,
                    parent: unit.parentUnitId,
                    name: from_utf16(&unit.name),
                })
            })
            .collect()
    }

    pub fn component_state(&self) -> Result<Vec<u8>> {
        read_state(|stream| unsafe { self.component.getState(stream) }, "component getState")
    }

    pub fn controller_state(&self) -> Result<Vec<u8>> {
        read_state(|stream| unsafe { self.controller.getState(stream) }, "controller getState")
    }

    pub fn create_editor(&self) -> Option<ComPtr<IPlugView>> {
        unsafe { ComPtr::from_raw(self.controller.createView(ViewType::kEditor)) }
    }
}

fn stream_ptr(stream: &ComWrapper<MemoryStream>) -> ComPtr<IBStream> {
    stream.to_com_ptr::<IBStream>().expect("MemoryStream implements IBStream")
}

fn read_state(get: impl FnOnce(*mut IBStream) -> tresult, what: &str) -> Result<Vec<u8>> {
    let stream = ComWrapper::new(MemoryStream::default());
    check(get(stream_ptr(&stream).as_ptr()), what)?;
    Ok(stream.bytes())
}

impl Drop for Instance {
    fn drop(&mut self) {
        self.deactivate();
        unsafe {
            if let Some((a, b)) = self.connection.take() {
                a.disconnect(b.as_ptr());
                b.disconnect(a.as_ptr());
            }
            self.controller.setComponentHandler(std::ptr::null_mut());
            if self.separate_controller {
                self.controller.terminate();
            }
            self.component.terminate();
        }
    }
}
