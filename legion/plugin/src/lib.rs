//! Legion: KORG multi/poly native's sound behind Abdicant's own panel, as a CLAP and VST3
//! instrument for Bitwig.
//!
//! Legion hosts multi/poly native inside itself (through the `mphost` crate) and plays it: the
//! host's notes and MIDI go to Korg's processor, Korg's audio comes out. The panel shows one
//! layer (A), with none of Korg's effects, arpeggiator, Kaoss pad or other layers. The saved
//! state is Korg's own, so a project or preset holds the whole sound.

pub mod controls;
mod editor;
pub mod korg;

use std::num::NonZeroU32;
use std::sync::Arc;

use korg::Korg;
use nih_plug::params::persist::PersistentField;
use nih_plug::prelude::*;
use nih_plug_vizia::ViziaState;

/// Korg's saved state in Legion's own: JUCE's base64 (Korg's state is mostly that already).
pub struct KorgState(Arc<Korg>);

impl<'a> PersistentField<'a, String> for KorgState {
    fn set(&self, new_value: String) {
        if let Ok(state) = mphost::perf::juce_decode(new_value.as_bytes()) {
            self.0.restore(state);
        }
    }

    fn map<F, R>(&self, f: F) -> R
    where
        F: Fn(&String) -> R,
    {
        f(&String::from_utf8_lossy(&mphost::perf::juce_encode(&self.0.current())).into_owned())
    }
}

#[derive(Params)]
pub struct LegionParams {
    #[persist = "editor-state"]
    editor_state: Arc<ViziaState>,
    #[persist = "korg-state"]
    korg_state: KorgState,
}

pub struct Legion {
    params: Arc<LegionParams>,
    korg: Arc<Korg>,
}

impl Default for Legion {
    fn default() -> Self {
        let korg = Arc::new(Korg::default());
        let params = Arc::new(LegionParams { editor_state: editor::default_state(), korg_state: KorgState(korg.clone()) });
        Self { params, korg }
    }
}

impl Plugin for Legion {
    const NAME: &'static str = "Legion";
    const VENDOR: &'static str = "Abdicant";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: None,
        main_output_channels: NonZeroU32::new(2),
        ..AudioIOLayout::const_default()
    }];

    const MIDI_INPUT: MidiConfig = MidiConfig::MidiCCs;

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        editor::create(self.params.editor_state.clone(), self.korg.clone())
    }

    /// Also runs after the host restores a project or preset: Korg is (re)activated and given
    /// the restored sound. Without Korg, Legion still loads (silent), and its panel says why.
    fn initialize(&mut self, _layout: &AudioIOLayout, config: &BufferConfig, _context: &mut impl InitContext<Self>) -> bool {
        self.korg.activate(config.sample_rate as f64, config.max_buffer_size as usize);
        true
    }

    fn deactivate(&mut self) {
        self.korg.deactivate();
    }

    fn process(&mut self, buffer: &mut Buffer, _aux: &mut AuxiliaryBuffers, context: &mut impl ProcessContext<Self>) -> ProcessStatus {
        let frames = buffer.samples();
        let outputs = buffer.as_slice();
        let Ok(mut audio) = self.korg.audio.try_lock() else {
            silence(outputs);
            return ProcessStatus::Normal;
        };
        let Some(engine) = audio.as_mut() else {
            silence(outputs);
            return ProcessStatus::Normal;
        };
        self.korg.take_edits(engine);

        let block = engine.block().max(1);
        let channels = engine.output_channels();
        let mut event = context.next_event();
        let mut start = 0;
        while start < frames {
            let len = (frames - start).min(block);
            loop {
                match &event {
                    Some(e) if (e.timing() as usize) < start + len => self.korg.feed(engine, e, e.timing() as i32 - start as i32),
                    _ => break,
                }
                event = context.next_event();
            }
            engine.render(len);
            for (ch, out) in outputs.iter_mut().enumerate() {
                match channels {
                    0 => out[start..start + len].fill(0.0),
                    n => out[start..start + len].copy_from_slice(engine.output(ch.min(n - 1), len)),
                }
            }
            start += len;
        }
        drop(audio);
        let (left, right) = match outputs {
            [l, r, ..] => (&l[..frames], Some(&r[..frames])),
            [l] => (&l[..frames], None),
            [] => return ProcessStatus::Normal,
        };
        self.korg.scope_push(left, right);
        ProcessStatus::Normal
    }
}

fn silence(outputs: &mut [&mut [f32]]) {
    for out in outputs {
        out.fill(0.0);
    }
}

impl ClapPlugin for Legion {
    const CLAP_ID: &'static str = "com.abdicant.legion";
    const CLAP_DESCRIPTION: Option<&'static str> = Some("KORG multi/poly native's sound behind Abdicant's own panel");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[ClapFeature::Instrument, ClapFeature::Synthesizer, ClapFeature::Stereo];
}

impl Vst3Plugin for Legion {
    const VST3_CLASS_ID: [u8; 16] = *b"LegionMPAbdicant";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Instrument, Vst3SubCategory::Synth];
}

nih_export_clap!(Legion);
nih_export_vst3!(Legion);
