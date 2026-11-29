//! Akmē: an editor for Abdicant's Novation Peak, as a CLAP and VST3 effect for Bitwig.
//!
//! It sits after Bitwig's HW Instrument (which plays the Peak and brings its audio back) and
//! passes that audio through untouched. Its state is the Peak's own patch dump, so a Bitwig
//! project or preset holds the whole sound, menu settings included, and restores it.

mod editor;
pub mod layout;
pub mod link;
pub mod patch;

use std::num::NonZeroU32;
use std::sync::{Arc, Mutex};

use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;

use link::Link;

#[derive(Params)]
pub struct AkmeParams {
    #[persist = "editor-state"]
    editor_state: Arc<ViziaState>,
    /// The Peak's 527-byte patch dump.
    #[persist = "peak-patch"]
    patch: Arc<Mutex<Option<Vec<u8>>>>,
}

pub struct Akme {
    params: Arc<AkmeParams>,
    link: Arc<Link>,
}

impl Default for Akme {
    fn default() -> Self {
        // For trying the panel without a Peak: AKME_DEMO_PATCH names a .syx dump to start from.
        let demo = std::env::var_os("AKME_DEMO_PATCH").and_then(|p| std::fs::read(p).ok());
        let patch = Arc::new(Mutex::new(demo));
        let params = Arc::new(AkmeParams { editor_state: editor::default_state(), patch: patch.clone() });
        Self { params, link: Link::new(patch) }
    }
}

impl Drop for Akme {
    fn drop(&mut self) {
        self.link.stop();
    }
}

impl Plugin for Akme {
    const NAME: &'static str = "Akmē";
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

    /// Also runs after Bitwig loads a project or preset into the plugin: the loaded patch
    /// goes to the Peak (or, with none saved yet, the Peak's patch is read).
    fn initialize(&mut self, _layout: &AudioIOLayout, _config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        self.link.start();
        self.link.adopt();
        true
    }

    /// The Peak's audio passes through as it came.
    fn process(&mut self, _buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, _context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        ProcessStatus::Normal
    }
}

impl ClapPlugin for Akme {
    const CLAP_ID: &'static str = "com.abdicant.akme";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("Editor for a Novation Peak: its whole patch, saved with the project");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::AudioEffect, ClapFeature::Utility, ClapFeature::Stereo];
}

impl Vst3Plugin for Akme {
    const VST3_CLASS_ID: [u8; 16] = *b"AkmePeakAbdicant";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Tools];
}

nih_export_clap!(Akme);
nih_export_vst3!(Akme);
