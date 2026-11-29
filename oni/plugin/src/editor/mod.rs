//! The panel: vector graphics on a fixed 1920 x 900 canvas, scaled as a whole.

pub mod geometry;
mod masks;
mod picker;
mod paint;
mod panel;
mod pictures;

use std::sync::Arc;

use nih_plug::prelude::Editor;
use nih_plug_vizia::{create_vizia_editor, ViziaState, ViziaTheming};

use crate::link::Link;

/// Opens at 80 % (1536 x 720), so it fits on a 1920-wide screen beside Bitwig's own panels.
pub fn default_state() -> Arc<ViziaState> {
    ViziaState::new_with_default_scale_factor(|| (geometry::WIDTH as u32, geometry::HEIGHT as u32), 0.8)
}

pub fn create(state: Arc<ViziaState>, link: Arc<Link>) -> Option<Box<dyn Editor>> {
    create_vizia_editor(state, ViziaTheming::Custom, move |cx, _| {
        panel::Panel::new(cx, link.clone());
    })
}
