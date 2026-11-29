//! Inks, the typeface and a few marks the panel draws everywhere.

use std::cell::Cell;
use std::f32::consts::PI;

use nih_plug_vizia::vizia::prelude::Canvas;
use nih_plug_vizia::vizia::vg::{self, Color, LineCap, LineJoin, Paint, Path, Solidity};

use super::geometry::{Accent, Rect};

pub const GROUND: u32 = 0x18191c;
pub const CARD: u32 = 0x222327;
pub const CARD_ALPHA: f32 = 0.84;
pub const WELL: u32 = 0x131417;
pub const BUTTON: u32 = 0x2c2d32;
pub const ROW: u32 = 0x1c1d21;
pub const INK: u32 = 0xeceef2;
pub const BRIGHT: u32 = 0xf4f5f8;
pub const LABEL: u32 = 0xb3b6be;
/// Labels of settings buried in the Peak's menus (contour copper, lifted to read on the cards).
pub const MENU_LABEL: u32 = 0xd9a67a;
pub const DIM: u32 = 0x8e929b;
pub const FAINT: u32 = 0x62656d;
pub const TRACK: u32 = 0x3b3d43;
pub const CAP: u32 = 0x111215;
pub const CAP_RIM: u32 = 0x45474d;
pub const CONTOUR: u32 = 0x8a5a34;
pub const CONTOUR_ALPHA: f32 = 0.5;
pub const LIVE: u32 = 0x67d08a;
pub const AWAY: u32 = 0xe0a040;

pub fn accent(a: Accent) -> u32 {
    match a {
        Accent::Voice => 0xf2a33a,
        Accent::Shape => 0x4fc6b4,
        Accent::Motion => 0xad9ff5,
        Accent::Effects => 0xf2879a,
        Accent::Matrix => 0x8cc6f2,
    }
}

pub fn color(hex: u32, alpha: f32) -> Color {
    let mut c = Color::rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
    c.set_alphaf(alpha.clamp(0.0, 1.0));
    c
}

pub fn fill(hex: u32, alpha: f32) -> Paint {
    Paint::color(color(hex, alpha))
}

pub fn pen(hex: u32, alpha: f32, width: f32) -> Paint {
    let mut p = Paint::color(color(hex, alpha));
    p.set_line_width(width);
    p.set_line_cap(LineCap::Round);
    p.set_line_join(LineJoin::Round);
    p
}

pub fn rounded(r: Rect, radius: f32) -> Path {
    let mut p = Path::new();
    p.rounded_rect(r.x, r.y, r.w, r.h, radius);
    p
}

pub fn circle(x: f32, y: f32, r: f32) -> Path {
    let mut p = Path::new();
    p.circle(x, y, r);
    p
}

/// An arc between two knob angles (radians from straight up, clockwise).
pub fn arc(cx: f32, cy: f32, r: f32, from: f32, to: f32) -> Path {
    let mut p = Path::new();
    let (a0, a1) = (from.min(to) - PI / 2.0, from.max(to) - PI / 2.0);
    p.arc(cx, cy, r, a0, a1, Solidity::Hole);
    p
}

/// A knob's angle for a position 0..1 along its travel.
pub fn knob_angle(f: f32) -> f32 {
    (-135.0 + 270.0 * f.clamp(0.0, 1.0)) * PI / 180.0
}

pub fn polyline(points: &[(f32, f32)]) -> Path {
    let mut p = Path::new();
    if let Some(&(x, y)) = points.first() {
        p.move_to(x, y);
        for &(x, y) in &points[1..] {
            p.line_to(x, y);
        }
    }
    p
}

#[derive(Clone, Copy)]
pub struct Fonts {
    pub regular: vg::FontId,
    pub semibold: vg::FontId,
    pub extrabold: vg::FontId,
}

static REGULAR: &[u8] = include_bytes!("../../assets/fonts/InterTight-Regular.ttf");
static SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/InterTight-SemiBold.ttf");
static EXTRABOLD: &[u8] = include_bytes!("../../assets/fonts/InterTight-ExtraBold.ttf");

thread_local! {
    static FONTS: Cell<Option<(usize, Fonts)>> = const { Cell::new(None) };
}

/// The typeface, loaded once per canvas.
pub fn fonts(canvas: &mut Canvas) -> Option<Fonts> {
    let key = canvas as *const Canvas as usize;
    if let Some((k, f)) = FONTS.get() {
        if k == key {
            return Some(f);
        }
    }
    let f = Fonts {
        regular: canvas.add_font_mem(REGULAR).ok()?,
        semibold: canvas.add_font_mem(SEMIBOLD).ok()?,
        extrabold: canvas.add_font_mem(EXTRABOLD).ok()?,
    };
    FONTS.set(Some((key, f)));
    Some(f)
}

#[derive(Clone, Copy)]
pub enum Align {
    Left,
    Centre,
    Right,
}

/// Draws a line of text with its baseline at y; returns its width.
#[allow(clippy::too_many_arguments)]
pub fn text(canvas: &mut Canvas, font: vg::FontId, size: f32, hex: u32, alpha: f32, x: f32, y: f32, align: Align, s: &str) -> f32 {
    let mut p = fill(hex, alpha);
    p.set_font(&[font]);
    p.set_font_size(size);
    p.set_text_align(match align {
        Align::Left => vg::Align::Left,
        Align::Centre => vg::Align::Center,
        Align::Right => vg::Align::Right,
    });
    p.set_text_baseline(vg::Baseline::Alphabetic);
    canvas.fill_text(x, y, s, &p).map(|m| m.width()).unwrap_or(0.0)
}

/// Text cut to fit `w`, with an ellipsis.
pub fn fitted(canvas: &mut Canvas, font: vg::FontId, size: f32, w: f32, s: &str) -> String {
    let mut p = Paint::color(Color::white());
    p.set_font(&[font]);
    p.set_font_size(size);
    let width = |t: &str| canvas.measure_text(0.0, 0.0, t, &p).map(|m| m.width()).unwrap_or(0.0);
    if width(s) <= w {
        return s.to_string();
    }
    let mut chars: Vec<char> = s.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let t: String = chars.iter().collect::<String>() + "…";
        if width(&t) <= w {
            return t;
        }
    }
    String::new()
}

/// The marker for settings buried in the Peak's menus: a small hollow ring.
pub fn menu_mark(canvas: &mut Canvas, x: f32, y: f32) {
    canvas.stroke_path(&circle(x, y, 2.4), &pen(BRIGHT, 0.9, 1.3));
}
