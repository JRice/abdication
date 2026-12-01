//! The panel: vector graphics on a fixed 1600 x 840 canvas, scaled as a whole.

pub mod geometry;
mod paint;
mod panel;
mod pictures;

use std::sync::Arc;

use nih_plug::prelude::Editor;
use nih_plug_vizia::{create_vizia_editor, ViziaState, ViziaTheming};

use crate::korg::Korg;

/// Opens at 90 % (1440 x 756).
pub fn default_state() -> Arc<ViziaState> {
    ViziaState::new_with_default_scale_factor(|| (geometry::WIDTH as u32, geometry::HEIGHT as u32), 0.9)
}

pub fn create(state: Arc<ViziaState>, korg: Arc<Korg>) -> Option<Box<dyn Editor>> {
    create_vizia_editor(state, ViziaTheming::Custom, move |cx, _| {
        panel::Panel::new(cx, korg.clone());
    })
}
