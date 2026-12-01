//! Inks, the typeface and the marks the panel draws everywhere: the earth tones of the chosen
//! "Plates" mock-up (umber ground, cream plates, dark screens with amber traces).

use std::cell::Cell;
use std::f32::consts::PI;

use nih_plug_vizia::vizia::prelude::Canvas;
use nih_plug_vizia::vizia::vg::{self, Color, LineCap, LineJoin, Paint, Path, Solidity};

use super::geometry::{Accent, Rect};

pub const GROUND: u32 = 0x2b2219;
pub const PLATE: u32 = 0xe9dfcc;
/// Labels and values on the cream plates.
pub const INK: u32 = 0x2b2219;
pub const SOFT: u32 = 0x5c4d3d;
pub const TRACK: u32 = 0xcdbfa6;
pub const CAP: u32 = 0x3a2e23;
pub const WELL: u32 = 0x14100c;
pub const TRACE: u32 = 0xe8b55a;
pub const TRACE_DIM: u32 = 0xc9a46a;
/// Text on the dark ground (header).
pub const LIGHT: u32 = 0xe9dfcc;
pub const HEADER_CELL: u32 = 0x3a2e23;
pub const BUTTON: u32 = 0x2b2219;
pub const ALERT: u32 = 0xe07a50;

pub fn accent(a: Accent) -> u32 {
    match a {
        Accent::Osc => 0xa4492f,
        Accent::Mix => 0x6b7a3a,
        Accent::Filter => 0x7a5232,
        Accent::Amp => 0xa4492f,
        Accent::EnvB => 0x4d6a7a,
        Accent::EnvC => 0x5b6b3a,
        Accent::Lfo(i) => [0xb8742a, 0x8a6d3b, 0x6a5f52, 0x7c5b8a][i.min(3)],
        Accent::Voice => 0xb8742a,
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
