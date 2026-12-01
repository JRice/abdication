//! The probe's instance of the plugin: mphost's `Instance`, activated at the probe's rate and
//! block size, plus the stand-in audio thread once `start_audio` is called.

use crate::audio::{Pump, BLOCK, SAMPLE_RATE};
use mphost::host::Edit;
use mphost::instance::Instance;
use mphost::module::Module;
use mphost::Result;
use std::ops::{Deref, DerefMut};
use std::sync::mpsc::Sender;
use std::time::Instant;

pub use mphost::instance::{Param, Unit};

pub struct Plugin {
    // First, so audio stops before the instance is torn down.
    pump: Option<Pump>,
    instance: Instance,
}

impl Plugin {
    pub fn open(module: Module, edits: Sender<(Instant, Edit)>) -> Result<Self> {
        let mut instance = Instance::open(module, edits)?;
        instance.activate(SAMPLE_RATE, BLOCK);
        Ok(Self { pump: None, instance })
    }

    /// Starts calling process() in real time on its own thread (see `audio`).
    pub fn start_audio(&mut self) -> Result<&Pump> {
        if self.pump.is_none() {
            self.pump = Some(Pump::start(self.instance.engine(BLOCK)?));
        }
        Ok(self.pump.as_ref().unwrap())
    }

    pub fn audio(&self) -> Option<&Pump> {
        self.pump.as_ref()
    }
}

impl Deref for Plugin {
    type Target = Instance;
    fn deref(&self) -> &Instance {
        &self.instance
    }
}

impl DerefMut for Plugin {
    fn deref_mut(&mut self) -> &mut Instance {
        &mut self.instance
    }
}

impl Drop for Plugin {
    fn drop(&mut self) {
        self.pump.take();
    }
}
