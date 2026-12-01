//! The panel, after the chosen "Plates" mock-up: cream plates on an umber ground, every
//! control live on multi/poly native's own parameters (Layer A).
//!
//! Knobs and faders drag up and down (Shift for fine; double-click centres a bipolar knob;
//! the wheel nudges). Choices: click for their list (two-way ones just flip), right-click (or
//! Shift-click) for the previous value, or the wheel. A wave screen opens its oscillator's
//! waves, shapers or (Digital) Korg's wavetables. The layer name opens Korg's library of
//! Programs; ‹ and › step through it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg;

use super::geometry::{self, Accent, Kind, Picture, Plate, Rect, Show, Widget, HEIGHT, WIDTH};
use super::paint::*;
use super::pictures;
use crate::controls::{id, table, Control, Look, CLASSIC, DIGITAL, LFOS, WAVESHAPER};
use crate::korg::{Korg, Library};
use mphost::library::{Entry, FRAME_LEN};

const TICK: Duration = Duration::from_millis(40);
const KNOB_R: f32 = 15.0;
const KNOB_TRAVEL: f32 = 200.0;
const FINE: f64 = 0.2;
const FADER_TRACK: f32 = 170.0;
const SHEET: Rect = Rect::new(180.0, 64.0, 520.0, 700.0);
const ROW: f32 = 22.0;
const MENU_ROWS: usize = 18;
const MENU_ITEM: f32 = 19.0;

enum PanelEvent {
    Tick,
}

/// A list over the panel: Korg's layer patches, or its wavetables for an oscillator.
#[derive(Clone, Copy, PartialEq)]
enum Sheet {
    Layers,
    Tables(usize),
}

/// A choice's values, open by it.
struct Menu {
    control: usize,
    items: Vec<usize>,
    rect: Rect,
    rows: usize,
    item_w: f32,
}

impl Menu {
    fn new(control: usize, anchor: Rect) -> Self {
        let items = table()[control].offered();
        let rows = items.len().clamp(1, MENU_ROWS);
        let cols = items.len().div_ceil(rows);
        let item_w = anchor.w.max(124.0);
        let (w, h) = (cols as f32 * item_w + 8.0, rows as f32 * MENU_ITEM + 8.0);
        let x = anchor.x.min(WIDTH - w - 8.0).max(8.0);
        let below = anchor.bottom() + 2.0;
        let y = if below + h <= HEIGHT - 8.0 { below } else { (anchor.y - h - 2.0).max(8.0) };
        Self { control, items, rect: Rect::new(x, y, w, h), rows, item_w }
    }

    fn item_rect(&self, k: usize) -> Rect {
        let (col, row) = (k / self.rows, k % self.rows);
        Rect::new(self.rect.x + 4.0 + col as f32 * self.item_w, self.rect.y + 4.0 + row as f32 * MENU_ITEM, self.item_w, MENU_ITEM)
    }

    fn hit(&self, x: f32, y: f32) -> Option<usize> {
        (0..self.items.len()).find(|&k| self.item_rect(k).contains(x, y)).map(|k| self.items[k])
    }
}

struct Drag {
    control: usize,
    anchor: f32,
    start: f64,
    per_px: f64,
    fine: bool,
}

pub struct Panel {
    korg: Arc<Korg>,
    layout: geometry::Panel,
    drag: Option<Drag>,
    /// The sheet open over the panel, with how far it's scrolled (rows).
    sheet: Option<(Sheet, f32)>,
    menu: Option<Menu>,
    ticking: Arc<AtomicBool>,
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.ticking.store(false, Ordering::Relaxed);
    }
}

impl Panel {
    pub fn new(cx: &mut Context, korg: Arc<Korg>) -> Handle<'_, Self> {
        let ticking = Arc::new(AtomicBool::new(true));
        let ticker = ticking.clone();
        Self { korg, layout: geometry::panel(), drag: None, sheet: None, menu: None, ticking }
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

    fn index(&self, control: usize) -> Option<usize> {
        self.korg.value(control).map(|v| table()[control].index(v))
    }

    fn shown(&self, w: &Widget) -> bool {
        match w.show {
            Show::Always => true,
            Show::When(control, indices) => self.index(control).is_some_and(|i| indices.contains(&i)),
        }
    }

    fn hit(&self, x: f32, y: f32) -> Option<Widget> {
        self.layout.widgets.iter().find(|w| self.shown(w) && w.rect.contains(x, y)).copied()
    }

    /// Steps a choice or toggle by `by` through the values it offers, wrapping.
    fn step(&self, control: usize, by: i32) {
        let c = &table()[control];
        let Some(i) = self.index(control) else { return };
        self.korg.set(control, c.value_of(c.stepped(i, by)));
    }

    /// Opens a choice's list by its widget (two-way choices just flip).
    fn open_menu(&mut self, control: usize, anchor: Rect) {
        if table()[control].offered().len() <= 2 {
            self.step(control, 1);
        } else if self.korg.value(control).is_some() {
            self.menu = Some(Menu::new(control, anchor));
        }
    }

    fn nudge(&self, control: usize, by: f64) {
        if let Some(v) = self.korg.value(control) {
            self.korg.set(control, v + by);
        }
    }

    // ---- input ------------------------------------------------------------------------

    fn mouse_down(&mut self, cx: &mut EventContext, x: f32, y: f32, right: bool) {
        self.drag = None;
        if self.sheet.is_some() {
            self.sheet_click(x, y);
            return;
        }
        if let Some(menu) = self.menu.take() {
            if let Some(index) = menu.hit(x, y) {
                self.korg.set(menu.control, table()[menu.control].value_of(index));
            }
            return;
        }
        let Some(w) = self.hit(x, y) else { return };
        let fine = cx.modifiers().contains(Modifiers::SHIFT);
        let back = if right || fine { -1 } else { 1 };
        match w.kind {
            Kind::Control(control) | Kind::Pill(control) => {
                let c = &table()[control];
                match c.look {
                    Look::Knob | Look::Bipolar | Look::Fader if !right => {
                        let span = if c.look == Look::Fader { FADER_TRACK } else { KNOB_TRAVEL };
                        if let Some(start) = self.korg.value(control) {
                            self.drag = Some(Drag { control, anchor: y, start, per_px: 1.0 / span as f64, fine });
                        }
                    }
                    Look::Steps(count) if !right => {
                        if let Some(start) = self.korg.value(control) {
                            // A step per 12 px, whatever the count.
                            let per_px = 1.0 / (12.0 * (count.max(2) - 1) as f64);
                            self.drag = Some(Drag { control, anchor: y, start, per_px, fine: false });
                        }
                    }
                    Look::Choice { .. } if !right && !fine => self.open_menu(control, w.rect),
                    Look::Toggle | Look::Choice { .. } => self.step(control, back),
                    _ => {}
                }
            }
            Kind::Screen(control) if !right && !fine => self.open_menu(control, w.rect),
            Kind::Screen(control) => self.step(control, back),
            Kind::Table(osc) => self.open_sheet(Sheet::Tables(osc)),
            Kind::LayerList => self.open_sheet(Sheet::Layers),
            Kind::LayerPrev => self.load_neighbour(-1),
            Kind::LayerNext => self.load_neighbour(1),
        }
        if self.drag.is_some() {
            cx.capture();
        }
    }

    fn mouse_move(&mut self, cx: &mut EventContext, y: f32) {
        let fine_now = cx.modifiers().contains(Modifiers::SHIFT);
        let Some(d) = self.drag.as_mut() else { return };
        if d.fine != fine_now {
            // Re-anchor so the value doesn't jump when Shift goes down or up.
            d.start = self.korg.value(d.control).unwrap_or(d.start);
            d.anchor = y;
            d.fine = fine_now;
        }
        let speed = if d.fine { FINE } else { 1.0 };
        let v = d.start + (d.anchor - y) as f64 * d.per_px * speed;
        let ctl = &table()[d.control];
        let v = if matches!(ctl.look, Look::Steps(_)) { ctl.value_of(ctl.index(v.clamp(0.0, 1.0))) } else { v };
        if self.korg.value(d.control) != Some(v) {
            self.korg.set(d.control, v);
        }
    }

    fn mouse_up(&mut self, cx: &mut EventContext) {
        if self.drag.take().is_some() {
            cx.release();
        }
    }

    fn double_click(&mut self, x: f32, y: f32) {
        if let Some(Widget { kind: Kind::Control(control), .. }) = self.hit(x, y) {
            if table()[control].look == Look::Bipolar {
                self.korg.set(control, 0.5);
            }
        }
    }

    fn scroll(&mut self, x: f32, y: f32, notches: f32) {
        if let Some((_, offset)) = self.sheet.as_mut() {
            *offset = (*offset - notches * 3.0).max(0.0);
            return;
        }
        if self.menu.is_some() {
            return;
        }
        let Some(w) = self.hit(x, y) else { return };
        let by = notches.signum() as i32;
        match w.kind {
            Kind::Control(c) | Kind::Pill(c) | Kind::Screen(c) => match table()[c].look {
                Look::Choice { .. } | Look::Toggle | Look::Steps(_) => self.step(c, by),
                _ => self.nudge(c, by as f64 * 0.01),
            },
            _ => {}
        }
    }

    // ---- the library sheets ---------------------------------------------------------------

    fn sheet_library(&self, sheet: Sheet) -> std::sync::MutexGuard<'_, Library> {
        match sheet {
            Sheet::Layers => self.korg.programs(),
            Sheet::Tables(_) => self.korg.tables(),
        }
    }

    /// The name the sheet marks as current: Layer A's Program, or the oscillator's table.
    fn sheet_current(&self, sheet: Sheet) -> Option<String> {
        match sheet {
            Sheet::Layers => Some(self.korg.layer().name),
            Sheet::Tables(osc) => self.korg.layer().wavetables[osc].and_then(|t| self.korg.table_name(&t)),
        }
    }

    fn current_row(&self, sheet: Sheet) -> Option<usize> {
        let name = self.sheet_current(sheet)?;
        match &*self.sheet_library(sheet) {
            Library::Ready(entries) => entries.iter().position(|e| e.name.trim() == name),
            _ => None,
        }
    }

    fn open_sheet(&mut self, sheet: Sheet) {
        let scroll = self.current_row(sheet).map_or(0.0, |r| (r as f32 - 10.0).max(0.0));
        self.sheet = Some((sheet, scroll));
    }

    fn pick(&self, sheet: Sheet, entry: &Entry) {
        match sheet {
            Sheet::Layers => self.korg.load_layer(entry),
            Sheet::Tables(osc) => self.korg.set_wavetable(osc, entry),
        }
    }

    fn load_neighbour(&mut self, by: i32) {
        let row = self.current_row(Sheet::Layers);
        let entry = match &*self.korg.programs() {
            Library::Ready(entries) if !entries.is_empty() => {
                let n = entries.len() as i32;
                let at = row.map_or(0, |r| (r as i32 + by).rem_euclid(n));
                entries[at as usize].clone()
            }
            _ => return,
        };
        self.korg.load_layer(&entry);
    }

    fn sheet_click(&mut self, x: f32, y: f32) {
        let Some((sheet, offset)) = self.sheet.take() else { return };
        if !SHEET.contains(x, y) || y < SHEET.y + 34.0 {
            return;
        }
        let row = ((y - SHEET.y - 34.0) / ROW + offset).floor() as usize;
        let entry = match &*self.sheet_library(sheet) {
            Library::Ready(entries) => entries.get(row).cloned(),
            _ => None,
        };
        if let Some(entry) = entry {
            self.pick(sheet, &entry);
        }
    }

    // ---- drawing -------------------------------------------------------------------------

    fn value_text(&self, control: usize, v: f64) -> String {
        let c = &table()[control];
        c.name(c.index(v)).map(str::to_string).unwrap_or_else(|| self.korg.text(control, v))
    }

    fn draw_header(&self, c: &mut Canvas, f: Fonts) {
        text(c, f.extrabold, 32.0, LIGHT, 1.0, 18.0, 52.0, Align::Left, "LEGION");
        let name = self.korg.layer().name;
        let r = self.layout.layer_name;
        c.fill_path(&rounded(Rect::new(r.x - 30.0, r.y - 4.0, r.w + 60.0, r.h + 8.0), 8.0), &fill(HEADER_CELL, 1.0));
        let shown = fitted(c, f.semibold, 14.0, r.w - 12.0, if name.is_empty() { "—" } else { &name });
        text(c, f.semibold, 14.0, LIGHT, 1.0, r.x + 6.0, r.y + 19.0, Align::Left, &shown);
        for w in self.layout.widgets.iter() {
            match w.kind {
                Kind::LayerPrev | Kind::LayerNext => {
                    let mark = if w.kind == Kind::LayerPrev { "‹" } else { "›" };
                    text(c, f.semibold, 18.0, LIGHT, 1.0, w.rect.x + 14.0, w.rect.y + 20.0, Align::Centre, mark);
                }
                Kind::Pill(control) => self.draw_pill(c, f, w, control),
                _ => {}
            }
        }
        self.draw_scope(c, f);
    }

    fn draw_pill(&self, c: &mut Canvas, f: Fonts, w: &Widget, control: usize) {
        let ctl = &table()[control];
        c.fill_path(&rounded(w.rect, 6.0), &fill(HEADER_CELL, 1.0));
        let value = self.korg.value(control).map(|v| self.value_text(control, v)).unwrap_or_else(|| "—".into());
        let lw = text(c, f.regular, 11.0, TRACE_DIM, 1.0, w.rect.x + 8.0, w.rect.y + 18.0, Align::Left, ctl.label);
        let shown = fitted(c, f.semibold, 12.0, w.rect.w - lw - 20.0, &value);
        text(c, f.semibold, 12.0, LIGHT, 1.0, w.rect.right() - 8.0, w.rect.y + 18.0, Align::Right, &shown);
    }

    fn draw_scope(&self, c: &mut Canvas, f: Fonts) {
        let r = self.layout.scope;
        c.fill_path(&rounded(r, 6.0), &fill(WELL, 1.0));
        text(c, f.semibold, 10.0, TRACE_DIM, 1.0, r.x + 8.0, r.y + 14.0, Align::Left, "OUT");
        let samples = self.korg.scope.lock().map(|s| s.recent(2048)).unwrap_or_default();
        let span = 600.min(samples.len());
        // Trigger on the last rising zero crossing that leaves a full window after it.
        let start = (1..samples.len().saturating_sub(span)).rev().find(|&i| samples[i - 1] < 0.0 && samples[i] >= 0.0).unwrap_or(0);
        let window = &samples[start..(start + span).min(samples.len())];
        let peak = window.iter().fold(0.05f32, |m, s| m.max(s.abs()));
        let inner = Rect::new(r.x + 34.0, r.y + 3.0, r.w - 40.0, r.h - 6.0);
        let pts: Vec<(f32, f32)> = window.iter().enumerate().map(|(i, s)| (inner.x + i as f32 / span.max(1) as f32 * inner.w, inner.y + inner.h / 2.0 - s / peak * inner.h * 0.45)).collect();
        c.stroke_path(&polyline(&pts), &pen(TRACE, 1.0, 1.4));
    }

    fn draw_plate(&self, c: &mut Canvas, f: Fonts, p: &Plate) {
        c.fill_path(&rounded(p.rect, 10.0), &fill(PLATE, 1.0));
        let ink = accent(p.accent);
        let (mut x, y) = (p.rect.x + 10.0, p.rect.y + 24.0);
        if p.title.starts_with("Osc ") {
            x += 24.0; // after the on/off light
        }
        if let Some(letter) = p.badge {
            c.fill_path(&rounded(Rect::new(x, p.rect.y + 7.0, 24.0, 24.0), 5.0), &fill(ink, 1.0));
            text(c, f.extrabold, 14.0, PLATE, 1.0, x + 12.0, p.rect.y + 24.0, Align::Centre, &letter.to_string());
            x += 32.0;
        }
        text(c, f.extrabold, 17.0, INK, 1.0, x, y, Align::Left, &p.title);
        for &(sub, sx, sy) in &p.subs {
            let mut rule = vg::Path::new();
            rule.move_to(sx, sy - 10.0);
            rule.line_to(p.rect.right() - 10.0, sy - 10.0);
            c.stroke_path(&rule, &pen(TRACK, 1.0, 1.0));
            text(c, f.semibold, 11.0, SOFT, 1.0, sx, sy + 4.0, Align::Left, sub);
        }
        if let Some((picture, r)) = p.picture {
            c.fill_path(&rounded(r, 6.0), &fill(WELL, 1.0));
            self.draw_picture(c, f, picture, r);
        }
    }

    fn draw_picture(&self, c: &mut Canvas, f: Fonts, picture: Picture, r: Rect) {
        let v = |key: &str| self.korg.value(id(key)).unwrap_or(0.0) as f32;
        let inner = Rect::new(r.x + 6.0, r.y + 4.0, r.w - 12.0, r.h - 18.0);
        let (points, caption): (Vec<(f32, f32)>, String) = match picture {
            Picture::Wave(n) => {
                let o = |k: &str| format!("Osc {n} {k}");
                let ty = self.index(id(&o("Osc Type"))).unwrap_or(CLASSIC);
                match ty {
                    DIGITAL => {
                        let pos = v(&o("Digital Position"));
                        let at = self.korg.text(id(&o("Digital Position")), pos as f64);
                        let table = self.korg.layer().wavetables[n - 1];
                        match table.and_then(|t| Some((self.korg.table_name(&t)?, self.korg.table_frame(&t, pos)?))) {
                            Some((name, frame)) => {
                                let peak = frame.iter().fold(1e-3f32, |m, s| m.max(s.abs()));
                                let read = |p: f32| frame[((p.rem_euclid(1.0)) * FRAME_LEN as f32) as usize % FRAME_LEN] / peak;
                                (pictures::cycles(inner, read), format!("{name} · {at}"))
                            }
                            None => (pictures::cycles(inner, |p| pictures::digital(p, pos)), format!("Digital · {at}")),
                        }
                    }
                    WAVESHAPER => {
                        let shaper = id(&o("Waveshaper Shaper"));
                        let caption = format!("Shaper {}", self.korg.value(shaper).map(|s| self.value_text(shaper, s)).unwrap_or_default());
                        let (gain, offset) = (v(&o("Waveshaper Gain")), v(&o("Waveshaper Offset")));
                        (pictures::cycles(inner, |p| pictures::shaped(p, gain, offset)), caption)
                    }
                    _ => {
                        let wave = id(&o("Classic Waveform"));
                        let name = self.korg.value(wave).map(|w| self.value_text(wave, w)).unwrap_or_default();
                        let width = v(&o("Classic PW/Morph"));
                        (pictures::cycles(inner, |p| pictures::wave_by_name(&name, p, width)), name)
                    }
                }
            }
            Picture::Response(i) => {
                let k = |s: &str| format!("Filter {} {s}", ["A", "B"][i]);
                let caption = format!("{} · res {}", self.korg.text(id(&k("Cutoff")), v(&k("Cutoff")) as f64), self.korg.text(id(&k("Resonance")), v(&k("Resonance")) as f64));
                let bp = v(&k("Bandpass")) >= 0.5;
                (pictures::response(inner, v(&k("Cutoff")), v(&k("Resonance")), bp), caption)
            }
            Picture::Lfo(i) => {
                let wave = id(&format!("{} Waveform", LFOS[i].1));
                let name = self.korg.value(wave).map(|w| self.value_text(wave, w)).unwrap_or_default();
                (pictures::cycles(inner, |p| pictures::wave_by_name(&name, p, 0.5)), name)
            }
        };
        c.stroke_path(&polyline(&points), &pen(TRACE, 1.0, 1.5));
        let shown = fitted(c, f.regular, 10.0, r.w - 12.0, &caption);
        text(c, f.regular, 10.0, TRACE_DIM, 1.0, r.x + 6.0, r.bottom() - 4.0, Align::Left, &shown);
    }

    fn draw_widget(&self, c: &mut Canvas, f: Fonts, w: &Widget) {
        let Kind::Control(control) = w.kind else { return };
        let ctl = &table()[control];
        let v = self.korg.value(control);
        let ink = accent(w.accent);
        let alpha = if v.is_some() { 1.0 } else { 0.35 };
        let r = w.rect;
        match ctl.look {
            Look::Knob | Look::Bipolar | Look::Steps(_) => self.draw_knob(c, f, r, ctl, control, v, ink, alpha),
            Look::Fader => {
                let track = Rect::new(r.x + r.w / 2.0 - 6.0, r.y, 12.0, FADER_TRACK);
                c.fill_path(&rounded(track, 6.0), &fill(TRACK, alpha));
                if let Some(v) = v {
                    let h = FADER_TRACK * v as f32;
                    c.fill_path(&rounded(Rect::new(track.x, track.bottom() - h, track.w, h.max(1.0)), 6.0), &fill(ink, 1.0));
                }
                let shown = v.map(|v| self.korg.text(control, v)).unwrap_or_default();
                let shown = fitted(c, f.regular, 9.5, r.w + 10.0, &shown);
                text(c, f.regular, 9.5, SOFT, 1.0, r.x + r.w / 2.0, track.bottom() + 14.0, Align::Centre, &shown);
                text(c, f.semibold, 10.0, INK, 1.0, r.x + r.w / 2.0, track.bottom() + 27.0, Align::Centre, ctl.label);
            }
            Look::Toggle => {
                let on = v.is_some_and(|v| v >= 0.5);
                if r.w <= 20.0 {
                    // The oscillators' on/off light.
                    c.fill_path(&circle(r.x + r.w / 2.0, r.y + r.h / 2.0, 6.0), &fill(if on { ALERT } else { TRACK }, alpha));
                    return;
                }
                c.fill_path(&rounded(r, 5.0), &fill(if on { ink } else { TRACK }, alpha));
                let s = fitted(c, f.semibold, 10.5, r.w - 6.0, ctl.label);
                text(c, f.semibold, 10.5, if on { PLATE } else { INK }, 1.0, r.x + r.w / 2.0, r.y + 13.0, Align::Centre, &s);
            }
            Look::Choice { .. } => {
                c.fill_path(&rounded(r, 5.0), &fill(BUTTON, alpha));
                let shown = v.map(|v| self.value_text(control, v)).unwrap_or_else(|| "—".into());
                let label = format!("{} ", ctl.label);
                let lw = text(c, f.regular, 10.0, TRACE_DIM, 1.0, r.x + 6.0, r.y + 14.0, Align::Left, &label);
                // A caret only where a click opens a list; two-way choices just flip.
                let list = ctl.offered().len() > 2;
                let end = if list { r.right() - 16.0 } else { r.right() - 7.0 };
                let s = fitted(c, f.semibold, 11.0, end - r.x - lw - 10.0, &shown);
                text(c, f.semibold, 11.0, PLATE, 1.0, end, r.y + 14.0, Align::Right, &s);
                if list {
                    caret(c, r.right() - 9.0, r.y + r.h / 2.0, alpha);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_knob(&self, c: &mut Canvas, f: Fonts, r: Rect, ctl: &Control, control: usize, v: Option<f64>, ink: u32, alpha: f32) {
        let (cx, cy) = (r.x + r.w / 2.0, r.y + 18.0);
        c.stroke_path(&arc(cx, cy, KNOB_R, knob_angle(0.0), knob_angle(1.0)), &pen(TRACK, alpha, 3.5));
        let frac = v.unwrap_or(0.0) as f32;
        let from = if matches!(ctl.look, Look::Bipolar | Look::Steps(_)) { knob_angle(0.5) } else { knob_angle(0.0) };
        let a = knob_angle(frac);
        if v.is_some() && (a - from).abs() > 0.01 {
            c.stroke_path(&arc(cx, cy, KNOB_R, from, a), &pen(ink, 1.0, 3.5));
        }
        c.fill_path(&circle(cx, cy, 11.0), &fill(CAP, alpha));
        let mut pointer = vg::Path::new();
        pointer.move_to(cx + a.sin() * 3.0, cy - a.cos() * 3.0);
        pointer.line_to(cx + a.sin() * 9.5, cy - a.cos() * 9.5);
        c.stroke_path(&pointer, &pen(PLATE, alpha, 1.8));
        let shown = v.map(|v| self.korg.text(control, v)).unwrap_or_else(|| "—".into());
        let shown = fitted(c, f.regular, 9.5, r.w + 2.0, &shown);
        text(c, f.regular, 9.5, SOFT, 1.0, cx, r.y + 46.0, Align::Centre, &shown);
        let label = fitted(c, f.semibold, 10.0, r.w + 2.0, ctl.label);
        text(c, f.semibold, 10.0, INK, 1.0, cx, r.y + 57.0, Align::Centre, &label);
    }

    fn draw_routings(&self, c: &mut Canvas, f: Fonts) {
        let r = self.layout.routings;
        let routings = self.korg.layer().routings;
        let mut y = r.y + 50.0;
        text(c, f.regular, 10.0, SOFT, 1.0, r.x + 10.0, r.y + 40.0, Align::Left, &format!("{} in Korg's matrix · editing comes in v0.2", routings.len()));
        for line in routings.iter().take(((r.h - 70.0) / 18.0) as usize) {
            let s = fitted(c, f.regular, 11.0, r.w - 20.0, line);
            text(c, f.regular, 11.0, INK, 1.0, r.x + 10.0, y + 12.0, Align::Left, &s);
            y += 18.0;
        }
    }

    fn draw_sheet(&self, c: &mut Canvas, f: Fonts, sheet: Sheet, offset: f32) {
        c.fill_path(&rounded(Rect::new(0.0, 0.0, WIDTH, HEIGHT), 0.0), &fill(GROUND, 0.55));
        c.fill_path(&rounded(SHEET, 10.0), &fill(PLATE, 1.0));
        let (title, hint) = match sheet {
            Sheet::Layers => ("Layer patches".to_string(), "click one to load it into Layer A · wheel to scroll"),
            Sheet::Tables(osc) => (format!("Wavetables · Osc {}", osc + 1), "click one for the oscillator · wheel to scroll"),
        };
        text(c, f.extrabold, 16.0, INK, 1.0, SHEET.x + 14.0, SHEET.y + 24.0, Align::Left, &title);
        text(c, f.regular, 10.5, SOFT, 1.0, SHEET.right() - 14.0, SHEET.y + 24.0, Align::Right, hint);
        let current = self.sheet_current(sheet).unwrap_or_default();
        match &*self.sheet_library(sheet) {
            Library::Ready(entries) => {
                let rows = ((SHEET.h - 44.0) / ROW) as usize;
                let first = offset as usize;
                for (i, e) in entries.iter().enumerate().skip(first).take(rows) {
                    let y = SHEET.y + 34.0 + (i - first) as f32 * ROW;
                    let name = e.name.trim();
                    if name == current {
                        c.fill_path(&rounded(Rect::new(SHEET.x + 8.0, y, SHEET.w - 16.0, ROW), 4.0), &fill(accent(Accent::Voice), 0.35));
                    }
                    text(c, f.regular, 12.0, INK, 1.0, SHEET.x + 16.0, y + 15.0, Align::Left, name);
                }
            }
            Library::Failed(e) => {
                let lines = wrap(c, f.regular, 12.0, SHEET.w - 32.0, &format!("Couldn't read Korg's library: {e}"));
                for (i, line) in lines.iter().enumerate() {
                    text(c, f.regular, 12.0, ALERT, 1.0, SHEET.x + 16.0, SHEET.y + 60.0 + i as f32 * 17.0, Align::Left, line);
                }
            }
            _ => {
                text(c, f.regular, 12.0, SOFT, 1.0, SHEET.x + 16.0, SHEET.y + 60.0, Align::Left, "Reading Korg's library…");
            }
        }
    }

    fn draw_menu(&self, c: &mut Canvas, f: Fonts, menu: &Menu) {
        c.fill_path(&rounded(menu.rect, 6.0), &fill(WELL, 1.0));
        let current = self.index(menu.control);
        for (k, &index) in menu.items.iter().enumerate() {
            let r = menu.item_rect(k);
            if Some(index) == current {
                c.fill_path(&rounded(r, 3.0), &fill(accent(Accent::Voice), 0.45));
            }
            let name = self.value_text(menu.control, table()[menu.control].value_of(index));
            let s = fitted(c, f.regular, 11.0, r.w - 12.0, &name);
            text(c, f.regular, 11.0, PLATE, 1.0, r.x + 6.0, r.y + 13.5, Align::Left, &s);
        }
    }
}

/// The small downward caret at the end of a choice.
fn caret(c: &mut Canvas, x: f32, y: f32, alpha: f32) {
    c.stroke_path(&polyline(&[(x - 3.5, y - 1.5), (x, y + 2.0), (x + 3.5, y - 1.5)]), &pen(TRACE_DIM, alpha, 1.4));
}

/// `s` broken into lines no wider than `w`, at spaces.
fn wrap(c: &mut Canvas, font: vg::FontId, size: f32, w: f32, s: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in s.split_whitespace() {
        let joined = lines.last().map(|l| format!("{l} {word}"));
        match joined {
            Some(j) if fitted(c, font, size, w, &j) == j => *lines.last_mut().unwrap() = j,
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

fn keep_hover_alive(cx: &mut EventContext) {
    let bounds = cx.bounds();
    let (x, y) = (cx.mouse().cursorx, cx.mouse().cursory);
    if x >= bounds.x && y >= bounds.y && x < bounds.x + bounds.w && y < bounds.y + bounds.h {
        cx.emit_custom(Event::new(WindowEvent::MouseEnter).origin(Entity::root()).direct(Entity::root()));
    }
}

impl View for Panel {
    fn element(&self) -> Option<&'static str> {
        Some("legion-panel")
    }

    fn event(&mut self, cx: &mut EventContext, event: &mut Event) {
        event.map(|e: &PanelEvent, _| match e {
            PanelEvent::Tick => {
                self.korg.tick();
                keep_hover_alive(cx);
                cx.needs_redraw();
            }
        });
        event.map(|e: &WindowEvent, meta| {
            let (x, y) = Self::to_panel(cx, cx.mouse().cursorx, cx.mouse().cursory);
            match *e {
                WindowEvent::MouseMove(px, py) => {
                    let (_, y) = Self::to_panel(cx, px, py);
                    self.mouse_move(cx, y);
                    return;
                }
                WindowEvent::MouseDown(MouseButton::Left) => self.mouse_down(cx, x, y, false),
                WindowEvent::MouseDown(MouseButton::Right) => self.mouse_down(cx, x, y, true),
                WindowEvent::MouseDoubleClick(MouseButton::Left) => self.double_click(x, y),
                WindowEvent::MouseUp(MouseButton::Left) => self.mouse_up(cx),
                WindowEvent::MouseScroll(_, notches) => self.scroll(x, y, notches),
                WindowEvent::KeyDown(Code::Escape, _) => {
                    self.sheet = None;
                    self.menu = None;
                }
                _ => return,
            }
            meta.consume();
            cx.needs_redraw();
        });
    }

    fn draw(&self, cx: &mut DrawContext, canvas: &mut Canvas) {
        let (scale, ox, oy) = Self::transform(cx.bounds());
        let Some(f) = fonts(canvas) else { return };
        canvas.save();
        canvas.translate(ox, oy);
        canvas.scale(scale, scale);
        canvas.fill_path(&rounded(Rect::new(0.0, 0.0, WIDTH, HEIGHT), 0.0), &fill(GROUND, 1.0));
        self.draw_header(canvas, f);
        for p in &self.layout.plates {
            self.draw_plate(canvas, f, p);
        }
        for w in self.layout.widgets.iter().filter(|w| self.shown(w)) {
            self.draw_widget(canvas, f, w);
        }
        self.draw_routings(canvas, f);
        if let Some(problem) = self.korg.problem() {
            let r = self.layout.routings;
            let lines = wrap(canvas, f.semibold, 12.0, r.w - 28.0, &problem);
            let box_h = 16.0 + lines.len() as f32 * 16.0;
            let b = Rect::new(r.x + 8.0, r.bottom() - 8.0 - box_h, r.w - 16.0, box_h);
            canvas.fill_path(&rounded(b, 6.0), &fill(WELL, 1.0));
            for (i, line) in lines.iter().enumerate() {
                text(canvas, f.semibold, 12.0, ALERT, 1.0, b.x + 6.0, b.y + 20.0 + i as f32 * 16.0, Align::Left, line);
            }
        }
        if let Some(menu) = &self.menu {
            self.draw_menu(canvas, f, menu);
        }
        if let Some((sheet, offset)) = self.sheet {
            self.draw_sheet(canvas, f, sheet, offset);
        }
        canvas.restore();
    }
}
