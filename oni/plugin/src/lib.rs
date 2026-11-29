//! Oni: an editor for Abdicant's Kodamo Mask1EX, as a CLAP and VST3 effect for Bitwig.
//!
//! It sits after Bitwig's HW Instrument (which plays the Mask and brings its audio back) and
//! passes that audio through untouched. Its state is the Mask's own 64-byte voice, so a Bitwig
//! project or preset holds the whole sound and restores it.

mod editor;
pub mod layout;
pub mod link;
pub mod voice;

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;

use link::Link;

#[derive(Params)]
pub struct OniParams {
    #[persist = "editor-state"]
    editor_state: Arc<ViziaState>,
    /// The Mask's 64-byte voice.
    #[persist = "mask-voice"]
    voice: Arc<Mutex<Option<Vec<u8>>>>,
}

pub struct Oni {
    params: Arc<OniParams>,
    link: Arc<Link>,
}

impl Default for Oni {
    fn default() -> Self {
        let voice = Arc::new(Mutex::new(None));
        let params = Arc::new(OniParams { editor_state: editor::default_state(), voice: voice.clone() });
        Self { params, link: Link::new(voice) }
    }
}

impl Drop for Oni {
    fn drop(&mut self) {
        self.link.stop();
    }
}

impl Plugin for Oni {
    const NAME: &'static str = "Oni";
    const VENDOR: &'static str = "Abdicant";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(2),
            main_output_channels: NonZeroU32::new(2),
            ..AudioIOLayout::const_default()
        },
        AudioIOLayout {
            main_input_channels: NonZeroU32::new(1),
            main_output_channels: NonZeroU32::new(1),
            ..AudioIOLayout::const_default()
        },
    ];

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(self.params.editor_state.clone(), self.link.clone())
    }

    /// Also runs after Bitwig loads a project or preset into the plugin: the loaded voice
    /// goes to the Mask.
    fn initialize(&mut self, _layout: &AudioIOLayout, _config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        self.link.start();
        self.link.adopt();
        true
    }

    /// The Mask's audio passes through as it came.
    fn process(&mut self, _buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        ProcessStatus::Normal
    }
}

impl ClapPlugin for Oni {
    const CLAP_ID: &'static str = "com.abdicant.oni";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Editor for a Kodamo Mask1EX: its whole voice, saved with the project");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Utility, ClapFeature::Stereo];
}

impl Vst3Plugin for Oni {
    const VST3_CLASS_ID: [u8; 16] = *b"OniMask1Abdicant";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Tools];
}

nih_export_clap!(Oni);
nih_export_vst3!(Oni);
