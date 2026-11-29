//! The panel, after the approved mock-up: every Mask1EX setting on one page, with a waveform
//! and mask-travel display per oscillator, envelope and filter pictures, the five modulation
//! routes as rows, and each effect as a family, a variant and a mix.
//!
//! Knobs drag up and down (Shift for fine, double-click returns a centred knob to zero, the
//! wheel nudges). Choices and numbers: click for the next value, right-click (or Shift-click)
//! for the previous, drag or the wheel to step. Amount bars drag sideways. Click the voice
//! name to retype it (Enter keeps it, Esc drops it). Copper labels are stored with the voice
//! and reach the Mask only on Send.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::Path;

use super::masks;
use super::picker::{self, Picker};
use super::geometry::{self, Accent, Kind, Picture, Rect, Widget, HEIGHT, WIDTH};
use super::paint::*;
use super::pictures::{self, Response};
use crate::layout::{table, Def, Look, FX1_FAMILIES, FX2_FAMILIES, VARIANTS};
use crate::link::{Link, Sync, SCRATCH_SLOT};
use crate::voice::Voice;

const TICK: Duration = Duration::from_millis(50);
const KNOB_R: f32 = 14.0;
/// Pixels of drag across a knob's whole range: settings with few steps move fast enough at
/// the short travel, larger ranges get three times as far (Jeremy found them too quick).
const KNOB_TRAVEL: f32 = 200.0;
const LONG_KNOB_TRAVEL: f32 = 600.0;
const SHORT_RANGE: f32 = 31.0;
/// Number boxes: at least this many pixels per step, and a whole range over NUMBER_TRAVEL.
const STEP_PX: f32 = 7.0;
const NUMBER_TRAVEL: f32 = 900.0;
const PICKER_ICONS: usize = 64;
const FINE: f32 = 0.2;
const NAME_LEN: usize = 8;
const MASKS: f32 = 511.0;
/// One line on what each effect family's sixteen variants do (from Kodamo's manual).
const FX1_NOTES: [&str; 4] = [
    "Chorus: 15 and 16 lean towards a phaser. At full mix it is a warm vibrato.",
    "Distortion: higher numbers start distorting at lower levels.",
    "Bitcrush: 9 to 16 add a built-in LFO on the crush rate.",
    "Ring mod: low numbers are a stereo tremolo, high numbers reach audio rate.",
];
const FX2_NOTES: [&str; 3] = [
    "Delay: low numbers are long echoes, high numbers short enough to comb.",
    "Reverb: from cathedral (1) down to small rooms (16).",
    "Distortion: the same as FX 1's, so chorus and distortion can be combined.",
];

enum PanelEvent {
    Tick,
}

/// A setting being dragged from where it was grabbed (sideways for an amount bar).
struct Drag {
    id: usize,
    anchor: f32,
    start: f32,
    per_px: f32,
    horizontal: bool,
    fine: bool,
}

pub struct Panel {
    link: Arc<Link>,
    layout: geometry::Panel,
    drag: Option<Drag>,
    editing: Option<String>,
    picker: Option<Picker>,
    seen: u64,
    ticking: Arc<AtomicBool>,
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.ticking.store(false, Ordering::Relaxed);
    }
}

impl Panel {
    pub fn new(cx: &mut Context, link: Arc<Link>) -> Handle<'_, Self> {
        let ticking = Arc::new(AtomicBool::new(true));
        let ticker = ticking.clone();
        Self { link, layout: geometry::panel(), drag: None, editing: None, picker: None, seen: 0, ticking }
            .build(cx, move |cx| {
                // vizia's timers never fire under baseview; events sent through a proxy do.
                let mut proxy = cx.get_proxy();
                std::thread::spawn(move || {
                    while ticker.load(Ordering::Relaxed) {
                        std::thread::sleep(TICK);
                        let _ = proxy.emit(PanelEvent::Tick);
                    }
                });
            })
            .width(Stretch(1.0))
            .height(Stretch(1.0))
    }

    fn transform(bounds: BoundingBox) -> (f32, f32, f32) {
        let scale = (bounds.w / WIDTH).min(bounds.h / HEIGHT);
        (scale, bounds.x + (bounds.w - WIDTH * scale) / 2.0, bounds.y + (bounds.h - HEIGHT * scale) / 2.0)
    }

    fn to_panel(cx: &EventContext, x: f32, y: f32) -> (f32, f32) {
        let (scale, ox, oy) = Self::transform(cx.bounds());
        ((x - ox) / scale, (y - oy) / scale)
    }

    fn hit(&self, x: f32, y: f32) -> Option<Widget> {
        self.layout.widgets.iter().find(|w| w.rect.contains(x, y)).copied()
    }

    fn value(&self, id: usize) -> i16 {
        self.link.voice().get(table().defs[id].field)
    }

    fn step(&self, id: usize, by: i32, wrap: bool) {
        let d = &table().defs[id];
        let v = self.value(id) as i32;
        let span = (d.max - d.min) as i32 + 1;
        let next = if wrap { d.min as i32 + (v - d.min as i32 + by).rem_euclid(span) } else { v + by };
        self.link.set(id, d.clamp(next));
    }

    /// Ends typing; `keep` stores what was typed as the voice's name.
    fn end_name_edit(&mut self, keep: bool) {
        if let Some(name) = self.editing.take() {
            if keep {
                self.link.set_name(&name);
            }
            keyfocus::give_back();
        }
    }

    // ---- input ------------------------------------------------------------------

    fn mouse_down(&mut self, cx: &mut EventContext, x: f32, y: f32, right: bool) {
        self.drag = None;
        if self.picker.is_some() {
            return self.picker_click(x, y);
        }
        if let Some(osc) = self.wave_at(x, y) {
            self.end_name_edit(true);
            self.picker = Some(Picker::open(osc, self.value(Self::mask_id(osc))));
            return;
        }
        let fine = cx.modifiers().contains(Modifiers::SHIFT);
        let hit = self.hit(x, y);
        if self.editing.is_some() && !matches!(hit.map(|w| w.kind), Some(Kind::Name)) {
            self.end_name_edit(true);
        }
        let Some(w) = hit else { return };
        let vertical = |id: usize, per_px: f32, v: i16| Drag { id, anchor: y, start: v as f32, per_px, horizontal: false, fine };
        match w.kind {
            Kind::Control(id) | Kind::Cell(id) => {
                let d = &table().defs[id];
                let v = self.value(id);
                match d.look {
                    Look::Knob | Look::Bipolar if !right => {
                        let travel = if d.span() > SHORT_RANGE { LONG_KNOB_TRAVEL } else { KNOB_TRAVEL };
                        self.drag = Some(vertical(id, d.span() / travel, v));
                    }
                    Look::Knob | Look::Bipolar => {}
                    Look::Toggle => self.link.set(id, if v > d.min { d.min } else { d.max }),
                    Look::Choice(_) => self.step(id, if right || fine { -1 } else { 1 }, true),
                    Look::Number if right => self.step(id, -1, false),
                    Look::Number => self.drag = Some(vertical(id, (1.0 / STEP_PX).max(d.span() / NUMBER_TRAVEL), v)),
                }
            }
            Kind::Bar(id) => {
                let d = &table().defs[id];
                let v = d.min as f32 + (x - w.rect.x) / w.rect.w * d.span();
                self.link.set(id, d.clamp(v.round() as i32));
                self.drag = Some(Drag { id, anchor: x, start: v, per_px: d.span() / w.rect.w, horizontal: true, fine });
            }
            Kind::Pick(id, v) => self.link.set(id, v),
            Kind::Family(id, family) => self.link.set(id, family * VARIANTS + self.value(id) % VARIANTS),
            Kind::Variant(id, variant) => self.link.set(id, self.value(id) / VARIANTS * VARIANTS + variant),
            Kind::Send => self.link.send(),
            Kind::Name => {
                if self.editing.is_none() {
                    self.editing = Some(self.link.voice().name());
                }
                cx.focus();
                keyfocus::take("Oni");
            }
        }
        if self.drag.is_some() {
            cx.capture();
        }
    }

    fn mouse_move(&mut self, cx: &mut EventContext, x: f32, y: f32) {
        if let Some(p) = self.picker.as_mut() {
            let hover = match p.hit(x, y) {
                picker::Hit::Mask(m) => Some(m),
                _ => None,
            };
            if p.hover != hover {
                p.hover = hover;
                cx.needs_redraw();
            }
            return;
        }
        let fine_now = cx.modifiers().contains(Modifiers::SHIFT);
        let Some(drag) = self.drag.as_mut() else { return };
        let d = &table().defs[drag.id];
        let at = if drag.horizontal { x } else { y };
        if drag.fine != fine_now {
            // Re-anchor so the value doesn't jump when Shift goes down or up.
            drag.start = self.link.voice().get(d.field) as f32;
            drag.anchor = at;
            drag.fine = fine_now;
        }
        let travel = if drag.horizontal { at - drag.anchor } else { drag.anchor - at };
        let v = d.clamp((drag.start + travel * drag.per_px * if drag.fine { FINE } else { 1.0 }).round() as i32);
        let id = drag.id;
        if self.value(id) != v {
            self.link.set(id, v);
        }
    }

    fn mouse_up(&mut self, cx: &mut EventContext) {
        if self.drag.take().is_some() {
            cx.release();
        }
    }

    fn double_click(&mut self, x: f32, y: f32) {
        if let Some(Kind::Control(id)) = self.hit(x, y).map(|w| w.kind) {
            if let Some(rest) = table().defs[id].rest() {
                self.link.set(id, rest);
            }
        }
    }

    fn scroll(&mut self, x: f32, y: f32, notches: f32) {
        let by = if notches > 0.0 { 1 } else if notches < 0.0 { -1 } else { return };
        if let Some(p) = self.picker.as_mut() {
            p.scroll(-by); // wheel up shows lower masks
            p.hover = None;
            return;
        }
        if let Some(Kind::Control(id) | Kind::Cell(id) | Kind::Bar(id)) = self.hit(x, y).map(|w| w.kind) {
            self.step(id, by, matches!(table().defs[id].look, Look::Choice(_)));
        }
    }

    // ---- the mask picker ----------------------------------------------------------

    fn mask_id(osc: usize) -> usize {
        table().id(&format!("osc{}.mask", osc + 1))
    }

    /// The oscillator whose waveform display is at (x, y).
    fn wave_at(&self, x: f32, y: f32) -> Option<usize> {
        self.layout.pictures.iter().find_map(|&(p, r, _)| match p {
            Picture::Wave(n) if r.contains(x, y) => Some(n),
            _ => None,
        })
    }

    fn picker_click(&mut self, x: f32, y: f32) {
        let Some(p) = self.picker.as_mut() else { return };
        match p.hit(x, y) {
            picker::Hit::Mask(m) => {
                let id = Self::mask_id(p.osc);
                self.picker = None;
                self.link.set(id, m);
            }
            picker::Hit::Tab(row) => p.top_row = row,
            picker::Hit::Inside => {}
            picker::Hit::Outside => self.picker = None,
        }
    }

    fn draw_picker(&self, c: &mut Canvas, f: Fonts, p: &Picker, current: i16) {
        let ink = accent(if p.osc == 0 { Accent::Osc1 } else { Accent::Osc2 });
        c.fill_path(&rounded(Rect::new(0.0, 0.0, WIDTH, HEIGHT), 0.0), &fill(GROUND, 0.7));
        let frame = Picker::frame();
        c.fill_path(&rounded(frame, 8.0), &fill(CARD, 1.0));
        c.stroke_path(&rounded(frame, 8.0), &pen(ink, 0.8, 1.2));
        let title = format!("OSCILLATOR {} MASK", p.osc + 1);
        let tw = text(c, f.semibold, 12.0, BRIGHT, 1.0, frame.x + 16.0, frame.y + 33.0, Align::Left, &title);
        let shown = p.hover.unwrap_or(current);
        let about = format!("{shown} · {}", masks::span(shown));
        text(c, f.regular, 11.0, DIM, 1.0, frame.x + 16.0 + tw + 14.0, frame.y + 33.0, Align::Left, &about);
        text(c, f.regular, 10.0, FAINT, 1.0, frame.x + 16.0, frame.y + 52.0, Align::Left, "Click one to use it · wheel scrolls · Esc or click outside closes");
        for (first, r, row) in Picker::tabs() {
            let on = p.quarter() * 8 == row;
            c.fill_path(&rounded(r, 4.0), &fill(if on { ink } else { BUTTON }, 1.0));
            let words = format!("{first}–{}", first + 127);
            text(c, f.semibold, 10.5, if on { CAP } else { LABEL }, 1.0, r.x + r.w / 2.0, r.y + 16.0, Align::Centre, &words);
        }
        for (first, x, y) in p.rows() {
            text(c, f.regular, 10.0, FAINT, 1.0, x, y, Align::Left, &first.to_string());
        }
        for (mask, cell) in p.cells() {
            let icon = Rect::new(cell.x, cell.y, cell.w, picker::ICON_H);
            let (selected, hovered) = (mask == current, p.hover == Some(mask));
            c.fill_path(&rounded(icon, 3.0), &fill(if hovered { BUTTON } else { WELL }, 1.0));
            if selected {
                c.stroke_path(&rounded(icon, 3.0), &pen(ink, 1.0, 1.5));
            }
            if let Some(columns) = masks::narrowed(mask, PICKER_ICONS) {
                let outline = polyline(&pictures::band(Rect::new(icon.x + 2.0, icon.y, icon.w - 4.0, icon.h), &columns));
                c.fill_path(&outline, &fill(ink, 0.5));
                c.stroke_path(&outline, &pen(ink, 0.9, 0.8));
            }
            let label = if selected || hovered { INK } else { DIM };
            text(c, f.regular, 9.5, label, 1.0, cell.x + cell.w / 2.0, cell.bottom() - 2.0, Align::Centre, &mask.to_string());
        }
    }

    fn key(&mut self, code: Code) {
        if self.picker.is_some() {
            if code == Code::Escape {
                self.picker = None;
            }
            return;
        }
        match code {
            Code::Enter | Code::NumpadEnter => self.end_name_edit(true),
            Code::Escape => self.end_name_edit(false),
            Code::Backspace => {
                if let Some(s) = self.editing.as_mut() {
                    s.pop();
                }
            }
            _ => {}
        }
    }

    fn typed(&mut self, c: char) {
        if let Some(s) = self.editing.as_mut() {
            if (' '..='~').contains(&c) && s.chars().count() < NAME_LEN {
                s.push(c.to_ascii_uppercase());
            }
        }
    }

    // ---- drawing ----------------------------------------------------------------

    fn draw_header(&self, c: &mut Canvas, f: Fonts, voice: &Voice) {
        let w = text(c, f.extrabold, 28.0, BRIGHT, 1.0, 24.0, 48.0, Align::Left, "ONI");
        text(c, f.regular, 12.0, LABEL, 1.0, 24.0 + w + 16.0, 46.0, Align::Left, "Kodamo Mask1EX editor");
        let sync = self.link.sync();
        let (dot, words) = match sync {
            Sync::Searching => (AWAY, "Looking for the Mask on USB…".to_string()),
            Sync::Standby => (AWAY, "Another Oni holds the Mask · Send takes it back".to_string()),
            Sync::Unsent => (AWAY, "Mask connected · Send loads this voice into it".to_string()),
            Sync::StoredPending => (AWAY, "Copper settings changed: they wait for Send".to_string()),
            Sync::InSync => (LIVE, "The Mask plays this voice".to_string()),
        };
        for wdg in &self.layout.widgets {
            let r = wdg.rect;
            match wdg.kind {
                Kind::Send => {
                    let due = matches!(sync, Sync::Unsent | Sync::StoredPending | Sync::Standby);
                    c.fill_path(&rounded(r, 6.0), &fill(if due { STORED_LABEL } else { BUTTON }, 1.0));
                    let ink = if due { CAP } else { INK };
                    text(c, f.semibold, 12.0, ink, 1.0, r.x + r.w / 2.0, r.y + r.h / 2.0 + 4.5, Align::Centre, "Send to Mask");
                    let tw = text(c, f.regular, 11.0, LABEL, 1.0, r.x - 16.0, r.y + 15.0, Align::Right, &words);
                    c.fill_path(&circle(r.x - 16.0 - tw - 10.0, r.y + 11.0, 3.5), &fill(dot, 1.0));
                    let slot = format!("Send overwrites user voice U{SCRATCH_SLOT}");
                    text(c, f.regular, 10.0, DIM, 1.0, r.x - 16.0, r.y + 30.0, Align::Right, &slot);
                }
                Kind::Name => {
                    let editing = self.editing.is_some();
                    c.fill_path(&rounded(r, 6.0), &fill(if editing { WELL } else { CARD }, 1.0));
                    if editing {
                        c.stroke_path(&rounded(r, 6.0), &pen(STORED_LABEL, 0.9, 1.2));
                    }
                    let name = self.editing.clone().unwrap_or_else(|| voice.name());
                    let nw = text(c, f.semibold, 16.0, INK, 1.0, r.x + 12.0, r.y + 23.0, Align::Left, &name);
                    if editing {
                        let x = r.x + 13.0 + nw;
                        let mut caret = Path::new();
                        caret.move_to(x, r.y + 9.0);
                        caret.line_to(x, r.y + 26.0);
                        c.stroke_path(&caret, &pen(STORED_LABEL, 1.0, 1.4));
                    } else {
                        text(c, f.regular, 10.0, STORED_LABEL, 1.0, r.right() - 10.0, r.y + 22.0, Align::Right, "name");
                    }
                }
                _ => {}
            }
        }
    }

    fn draw_sections(&self, c: &mut Canvas, f: Fonts) {
        for s in &self.layout.sections {
            c.fill_path(&rounded(s.rect, 6.0), &fill(CARD, CARD_ALPHA));
            let (x, y) = (s.rect.x + 12.0, s.rect.y + 24.0);
            let ink = if s.accent == Accent::Stored { STORED_LABEL } else { BRIGHT };
            let w = text(c, f.semibold, 12.0, ink, 1.0, x, y, Align::Left, &s.title.to_uppercase());
            let mut rule = Path::new();
            rule.move_to(x + w + 8.0, y - 4.0);
            rule.line_to(s.rect.right() - 12.0, y - 4.0);
            c.stroke_path(&rule, &pen(accent(s.accent), 0.9, 2.0));
        }
        for &((x, y, words, heading), a) in &self.layout.captions {
            let (font, size, ink) = if heading { (f.semibold, 11.0, accent(a)) } else { (f.regular, 10.5, DIM) };
            text(c, font, size, ink, 1.0, x, y, Align::Left, words);
        }
    }

    fn draw_pictures(&self, c: &mut Canvas, f: Fonts, voice: &Voice) {
        let t = table();
        let get = |key: &str| voice.get(t.def(key).field);
        for &(picture, r, a) in &self.layout.pictures {
            let ink = accent(a);
            let line = |c: &mut Canvas, points: &pictures::Points, alpha: f32, width: f32| c.stroke_path(&polyline(points), &pen(ink, alpha, width));
            if !matches!(picture, Picture::Lfo(_)) {
                c.fill_path(&rounded(r, 4.0), &fill(WELL, 1.0));
            }
            match picture {
                Picture::Wave(n) => {
                    let mask = get(&format!("osc{}.mask", n + 1));
                    c.stroke_path(&polyline(&[(r.x, r.y + r.h / 2.0), (r.right(), r.y + r.h / 2.0)]), &pen(TRACK, 1.0, 1.0));
                    let centre = |c: &mut Canvas, words: &str| text(c, f.regular, 11.0, DIM, 1.0, r.x + r.w / 2.0, r.y + r.h / 2.0 - 8.0, Align::Centre, words);
                    match masks::shape(mask) {
                        masks::Shape::Captured(columns) => {
                            let outline = polyline(&pictures::band(r, &columns));
                            c.fill_path(&outline, &fill(ink, 0.55));
                            c.stroke_path(&outline, &pen(ink, 0.95, 1.2));
                        }
                        masks::Shape::Silent => {
                            centre(c, &format!("Mask {mask} is silent on its own"));
                        }
                        masks::Shape::NotCaptured => {
                            centre(c, &format!("Mask {mask}: not captured from the hardware yet"));
                        }
                    }
                    text(c, f.regular, 10.0, DIM, 1.0, r.x + 8.0, r.bottom() - 7.0, Align::Left, &format!("one repeat · {} · click to choose", masks::span(mask)));
                }
                Picture::MaskTravel(n) => {
                    let key = |s: &str| get(&format!("osc{}.{s}", n + 1));
                    let at = |mask: f32| r.x + 2.0 + mask.clamp(0.0, MASKS) / MASKS * (r.w - 4.0);
                    for quarter in 1..4 {
                        let x = at(quarter as f32 * 128.0);
                        c.stroke_path(&polyline(&[(x, r.y + 2.0), (x, r.bottom() - 2.0)]), &pen(TRACK, 1.0, 1.0));
                    }
                    let (target, from) = (at(key("mask") as f32), at((key("mask") + key("mask_start")) as f32));
                    let travel = Rect::new(target.min(from), r.y + 5.0, (target - from).abs(), r.h - 10.0);
                    c.fill_path(&rounded(travel, 1.0), &fill(ink, 0.4));
                    c.fill_path(&rounded(Rect::new(target - 1.5, r.y + 2.0, 3.0, r.h - 4.0), 1.0), &fill(ink, 1.0));
                }
                Picture::Env(prefix) => {
                    let key = |s: &str| get(&format!("{prefix}.{s}"));
                    line(c, &pictures::envelope(r, key("attack"), key("decay"), key("sustain"), key("release")), 0.95, 1.6);
                }
                Picture::Pitch => {
                    c.stroke_path(&polyline(&[(r.x, r.y + r.h / 2.0), (r.right(), r.y + r.h / 2.0)]), &pen(TRACK, 1.0, 1.0));
                    line(c, &pictures::pitch(r, get("pitch.start"), get("pitch.end")), 0.95, 1.6);
                }
                Picture::Filter => {
                    let (extra, position) = (get("filter.extra"), 0.08 + get("filter.cutoff") as f32 / 127.0 * 0.88);
                    if let Some((kind, at)) = pictures::fixed_second(extra) {
                        line(c, &pictures::response(r, kind, at, 0.707, 1.0), 0.45, 1.2);
                    }
                    let poles = if extra == 1 { 2.0 } else { 1.0 };
                    line(c, &pictures::response(r, Response::of_mode(get("filter.mode")), position, pictures::q_of(get("filter.reso")), poles), 0.95, 2.0);
                    text(c, f.regular, 9.5, FAINT, 1.0, r.x + 6.0, r.bottom() - 6.0, Align::Left, "low");
                    text(c, f.regular, 9.5, FAINT, 1.0, r.right() - 6.0, r.bottom() - 6.0, Align::Right, "high · schematic, not yet measured · faint: second filter");
                }
                Picture::Lfo(n) => line(c, &pictures::lfo(r, get(&format!("lfo{}.wave", n + 1))), 0.8, 1.3),
            }
        }
    }

    /// The label under a control, copper when the setting is stored with the voice only.
    fn label(c: &mut Canvas, f: Fonts, w: &Widget, y: f32, d: &Def) {
        let s = fitted(c, f.regular, 10.0, w.rect.w + 2.0, d.label);
        text(c, f.regular, 10.0, if d.stored() { STORED_LABEL } else { LABEL }, 1.0, w.rect.x + w.rect.w / 2.0, y, Align::Centre, &s);
    }

    /// A value in a dark box, a size smaller before the text is cut.
    fn value_box(c: &mut Canvas, f: Fonts, bx: Rect, shown: &str) {
        c.fill_path(&rounded(bx, 4.0), &fill(WELL, 1.0));
        let (mut size, mut s) = (10.5, fitted(c, f.regular, 10.5, bx.w - 6.0, shown));
        if s != shown {
            size = 9.5;
            s = fitted(c, f.regular, size, bx.w - 4.0, shown);
        }
        text(c, f.regular, size, INK, 1.0, bx.x + bx.w / 2.0, bx.y + bx.h / 2.0 + 4.0, Align::Centre, &s);
    }

    fn chip(c: &mut Canvas, f: Fonts, w: &Widget, words: &str, on: bool) {
        c.fill_path(&rounded(w.rect, 4.0), &fill(if on { accent(w.accent) } else { BUTTON }, 1.0));
        let s = fitted(c, f.semibold, 10.5, w.rect.w - 4.0, words);
        text(c, f.semibold, 10.5, if on { CAP } else { LABEL }, 1.0, w.rect.x + w.rect.w / 2.0, w.rect.y + 15.0, Align::Centre, &s);
    }

    fn draw_controls(&self, c: &mut Canvas, f: Fonts, voice: &Voice) {
        let t = table();
        for w in &self.layout.widgets {
            let r = w.rect;
            match w.kind {
                Kind::Control(id) => self.draw_control(c, f, w, &t.defs[id], voice.get(t.defs[id].field)),
                Kind::Cell(id) => Self::value_box(c, f, r, &t.defs[id].text(voice.get(t.defs[id].field))),
                Kind::Bar(id) => {
                    let d = &t.defs[id];
                    let v = voice.get(d.field);
                    c.fill_path(&rounded(Rect::new(r.x, r.y + 5.0, r.w, 6.0), 3.0), &fill(TRACK, 1.0));
                    c.fill_path(&rounded(Rect::new(r.x, r.y + 5.0, r.w * d.fraction(v), 6.0), 3.0), &fill(accent(w.accent), 1.0));
                    text(c, f.regular, 10.5, INK, 1.0, r.right() + 8.0, r.y + 12.0, Align::Left, &d.text(v));
                }
                Kind::Pick(id, v) => {
                    let d = &t.defs[id];
                    Self::chip(c, f, w, &d.text(v), voice.get(d.field) == v);
                }
                Kind::Family(id, family) => {
                    let names = if t.defs[id].key.starts_with("fx1") { FX1_FAMILIES } else { FX2_FAMILIES };
                    Self::chip(c, f, w, names[family as usize], voice.get(t.defs[id].field) / VARIANTS == family);
                }
                Kind::Variant(id, variant) => Self::chip(c, f, w, &(variant + 1).to_string(), voice.get(t.defs[id].field) % VARIANTS == variant),
                Kind::Send | Kind::Name => {}
            }
        }
        for &(id, x, y) in &self.layout.effect_notes {
            let d = &t.defs[id];
            let notes: &[&str] = if d.key.starts_with("fx1") { &FX1_NOTES } else { &FX2_NOTES };
            let family = (voice.get(d.field) / VARIANTS) as usize;
            text(c, f.regular, 10.5, DIM, 1.0, x, y, Align::Left, notes.get(family).copied().unwrap_or(""));
        }
    }

    fn draw_control(&self, c: &mut Canvas, f: Fonts, w: &Widget, d: &Def, v: i16) {
        let r = w.rect;
        let ink = accent(w.accent);
        match d.look {
            Look::Knob | Look::Bipolar => {
                let (cx, cy) = (r.x + r.w / 2.0, r.y + 18.0);
                c.stroke_path(&arc(cx, cy, KNOB_R, knob_angle(0.0), knob_angle(1.0)), &pen(TRACK, 1.0, 3.0));
                let a = knob_angle(d.fraction(v));
                let from = knob_angle(d.rest().map(|rest| d.fraction(rest)).unwrap_or(0.0));
                if (a - from).abs() > 0.01 {
                    c.stroke_path(&arc(cx, cy, KNOB_R, from, a), &pen(ink, 1.0, 3.0));
                }
                c.fill_path(&circle(cx, cy, 9.5), &fill(CAP, 1.0));
                c.stroke_path(&circle(cx, cy, 9.5), &pen(CAP_RIM, 1.0, 1.0));
                let mut pointer = Path::new();
                pointer.move_to(cx + a.sin() * 2.5, cy - a.cos() * 2.5);
                pointer.line_to(cx + a.sin() * 8.5, cy - a.cos() * 8.5);
                c.stroke_path(&pointer, &pen(BRIGHT, 1.0, 1.8));
                text(c, f.regular, 10.0, DIM, 1.0, cx, r.y + 45.0, Align::Centre, &d.text(v));
                Self::label(c, f, w, r.y + 56.0, d);
            }
            Look::Choice(_) | Look::Number => {
                Self::value_box(c, f, Rect::new(r.x + 1.0, r.y, r.w - 2.0, 21.0), &d.text(v));
                Self::label(c, f, w, r.y + 35.0, d);
            }
            Look::Toggle => {
                let (cx, cy) = (r.x + r.w / 2.0, r.y + 9.0);
                let pill = Rect::new(cx - 12.0, cy - 6.5, 24.0, 13.0);
                let on = v > d.min;
                c.fill_path(&rounded(pill, 6.5), &fill(if on { ink } else { TRACK }, 1.0));
                c.fill_path(&circle(if on { pill.right() - 6.5 } else { pill.x + 6.5 }, cy, 4.5), &fill(if on { GROUND } else { DIM }, 1.0));
                Self::label(c, f, w, r.y + 30.0, d);
            }
        }
    }

    fn draw_footer(&self, c: &mut Canvas, f: Fonts) {
        let y = HEIGHT - 14.0;
        let mut x = 24.0;
        x += text(c, f.regular, 10.0, STORED_LABEL, 1.0, x, y, Align::Left, "Copper labels") + 4.0;
        for s in [
            "are stored with the voice and reach the Mask on Send",
            "Everything else is sent as you turn it",
            "Bitwig: HW Instrument (notes, audio back) → Oni",
            "The whole voice is saved with the project",
        ] {
            x += text(c, f.regular, 10.0, DIM, 1.0, x, y, Align::Left, s) + 22.0;
        }
    }
}

/// Works around a vizia bug (as Akmē's panel does): when the pointer leaves past the
/// window's right or bottom edge, vizia stops believing it's inside until the platform
/// reports it re-entering, which baseview on Windows never does.
fn keep_hover_alive(cx: &mut EventContext) {
    let bounds = cx.bounds();
    let (x, y) = (cx.mouse().cursorx, cx.mouse().cursory);
    if x >= bounds.x && y >= bounds.y && x < bounds.x + bounds.w && y < bounds.y + bounds.h {
        cx.emit_custom(Event::new(WindowEvent::MouseEnter).origin(Entity::root()).direct(Entity::root()));
    }
}

impl View for Panel {
    fn element(&self) -> Option<&'static str> {
        Some("oni-panel")
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|e: &PanelEvent, _| match e {
            PanelEvent::Tick => {
                keep_hover_alive(cx);
                let r = self.link.revision();
                if r != self.seen {
                    self.seen = r;
                    cx.needs_redraw();
                }
            }
        });
        event.map(|e: &WindowEvent, meta| {
            let (x, y) = Self::to_panel(cx, cx.mouse().cursorx, cx.mouse().cursory);
            match *e {
                WindowEvent::MouseMove(px, py) => {
                    let (x, y) = Self::to_panel(cx, px, py);
                    self.mouse_move(cx, x, y);
                    return;
                }
                WindowEvent::MouseDown(MouseButton::Left) => self.mouse_down(cx, x, y, false),
                WindowEvent::MouseDown(MouseButton::Right) => self.mouse_down(cx, x, y, true),
                WindowEvent::MouseDoubleClick(MouseButton::Left) => self.double_click(x, y),
                WindowEvent::MouseUp(MouseButton::Left) => self.mouse_up(cx),
                WindowEvent::MouseScroll(_, notches) => self.scroll(x, y, notches),
                WindowEvent::KeyDown(code, _) if self.editing.is_some() || self.picker.is_some() => self.key(code),
                WindowEvent::CharInput(ch) if self.editing.is_some() => self.typed(ch),
                _ => return,
            }
            meta.consume();
            cx.needs_redraw();
        });
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let (scale, ox, oy) = Self::transform(cx.bounds());
        let Some(f) = fonts(canvas) else { return };
        let voice = self.link.voice();
        canvas.save();
        canvas.translate(ox, oy);
        canvas.scale(scale, scale);
        canvas.fill_path(&rounded(Rect::new(0.0, 0.0, WIDTH, HEIGHT), 0.0), &fill(GROUND, 1.0));
        self.draw_header(canvas, f, &voice);
        self.draw_sections(canvas, f);
        self.draw_pictures(canvas, f, &voice);
        self.draw_controls(canvas, f, &voice);
        self.draw_footer(canvas, f);
        if let Some(p) = &self.picker {
            self.draw_picker(canvas, f, p, voice.get(table().defs[Self::mask_id(p.osc)].field));
        }
        canvas.restore();
    }
}
