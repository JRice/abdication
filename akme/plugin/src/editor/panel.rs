//! The panel, after the chosen mockup ("Instrument + contours"): dark hardware sections over
//! thin orange-brown contour lines, every Peak setting on show, the 16-slot mod matrix on one
//! page. Settings buried in the Peak's menus have copper labels (whole sections, a ring).
//!
//! Knobs drag up and down (Shift for fine, double-click returns a bipolar knob to zero, the
//! wheel nudges). Choices and numbers: click for the next value, right-click (or Shift-click)
//! for the previous, drag or the wheel to step. The matrix's depth bars drag sideways. Click
//! the patch name to retype it (Enter keeps it, Esc drops it).

use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use nih_plug_vizia::vizia::prelude::*;
use nih_plug_vizia::vizia::vg::Path;

use super::contours::{self, Line};
use super::geometry::{self, Accent, Action, Kind, Picture, Rect, Widget, HEIGHT, MATRIX_ROW, WIDTH};
use super::paint::*;
use crate::layout::{table, Def, Look};
use crate::link::{Connection, Link};
use crate::patch::Patch;

const TICK: Duration = Duration::from_millis(50);
const KNOB_R: f32 = 14.0;
const KNOB_TRAVEL: f32 = 200.0;
const STEP_PX: f32 = 7.0;
const FINE: f32 = 0.2;
const NAME_LEN: usize = 16;

enum PanelEvent {
    Tick,
}

enum Drag {
    /// Vertical (or, for a depth bar, horizontal) drag of a setting from where it was grabbed.
    Value { id: usize, anchor: f32, start: f32, per_px: f32, horizontal: bool, fine: bool },
}

pub struct Panel {
    link: Arc<Link>,
    layout: geometry::Panel,
    contours: Vec<Line>,
    tab: usize,
    drag: Option<Drag>,
    editing: Option<String>,
    seen: u64,
    ticking: Arc<AtomicBool>,
}

impl Drop for Panel {
    fn drop(&mut self) {
        self.ticking.store(false, Ordering::Relaxed);
        self.link.watch(false);
    }
}

impl Panel {
    pub fn new(cx: &mut Context, link: Arc<Link>) -> Handle<'_, Self> {
        let ticking = Arc::new(AtomicBool::new(true));
        let ticker = ticking.clone();
        link.watch(true);
        Self { link, layout: geometry::panel(), contours: contours::lines(), tab: 0, drag: None, editing: None, seen: 0, ticking }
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

    fn visible(&self, w: &Widget) -> bool {
        w.tab.is_none_or(|t| t == self.tab)
    }

    fn hit(&self, x: f32, y: f32) -> Option<Widget> {
        self.layout.widgets.iter().find(|w| self.visible(w) && w.rect.contains(x, y)).copied()
    }

    fn value(&self, id: usize) -> Option<u8> {
        self.link.patch().map(|p| p.get(&table().defs[id]))
    }

    fn step(&self, id: usize, by: i32, wrap: bool) {
        let d = &table().defs[id];
        let Some(v) = self.value(id) else { return };
        let span = (d.max - d.min) as i32 + 1;
        let next = if wrap { d.min as i32 + (v as i32 - d.min as i32 + by).rem_euclid(span) } else { v as i32 + by };
        self.link.set(id, d.clamp(next));
    }

    /// Ends typing; `keep` stores what was typed as the patch name.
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
        let fine = cx.modifiers().contains(Modifiers::SHIFT);
        let hit = self.hit(x, y);
        if self.editing.is_some() && !matches!(hit.map(|w| w.kind), Some(Kind::Name)) {
            self.end_name_edit(true);
        }
        let Some(w) = hit else { return };
        let back = right || fine;
        match w.kind {
            Kind::Control(id) | Kind::Cell(id) => {
                let d = &table().defs[id];
                let Some(v) = self.value(id) else { return };
                match d.look {
                    Look::Knob | Look::Bipolar(_) if !right => {
                        self.drag = Some(Drag::Value { id, anchor: y, start: v as f32, per_px: d.span() / KNOB_TRAVEL, horizontal: false, fine });
                    }
                    Look::Toggle => self.link.set(id, if v > d.min { d.min } else { d.max }),
                    Look::Choice(_) => self.step(id, if back { -1 } else { 1 }, true),
                    Look::Number { .. } => {
                        if right {
                            self.step(id, -1, false);
                        } else {
                            let per_px = (1.0 / STEP_PX).max(d.span() / 300.0);
                            self.drag = Some(Drag::Value { id, anchor: y, start: v as f32, per_px, horizontal: false, fine });
                        }
                    }
                    _ => {}
                }
            }
            Kind::Depth(id) => {
                let d = &table().defs[id];
                let v = d.min as f32 + (x - w.rect.x) / w.rect.w * d.span();
                self.link.set(id, d.clamp(v.round() as i32));
                self.drag = Some(Drag::Value { id, anchor: x, start: v, per_px: d.span() / w.rect.w, horizontal: true, fine });
            }
            Kind::Button(Action::Pull) => self.link.pull(),
            Kind::Button(Action::Push) => self.link.push(),
            Kind::Tab(t) => self.tab = t,
            Kind::Animate(i) => self.link.animate(i, !self.link.animate_on(i)),
            Kind::Name => {
                if self.editing.is_none() {
                    self.editing = self.link.patch().map(|p| p.name());
                }
                cx.focus();
                keyfocus::take("Akmē");
            }
        }
        if self.drag.is_some() {
            cx.capture();
        }
    }

    fn mouse_move(&mut self, cx: &mut EventContext, x: f32, y: f32) {
        let fine_now = cx.modifiers().contains(Modifiers::SHIFT);
        let Some(Drag::Value { id, anchor, start, per_px, horizontal, fine }) = self.drag.as_mut() else { return };
        let at = if *horizontal { x } else { y };
        if *fine != fine_now {
            // Re-anchor so the value doesn't jump when Shift goes down or up.
            *start = self.link.patch().map(|p| p.get(&table().defs[*id]) as f32).unwrap_or(*start);
            *anchor = at;
            *fine = fine_now;
        }
        let travel = if *horizontal { at - *anchor } else { *anchor - at };
        let speed = if *fine { FINE } else { 1.0 };
        let v = *start + travel * *per_px * speed;
        let d = &table().defs[*id];
        let id = *id;
        if self.value(id) != Some(d.clamp(v.round() as i32)) {
            self.link.set(id, d.clamp(v.round() as i32));
        }
    }

    fn mouse_up(&mut self, cx: &mut EventContext) {
        if self.drag.take().is_some() {
            cx.release();
        }
    }

    fn double_click(&mut self, x: f32, y: f32) {
        let Some(w) = self.hit(x, y) else { return };
        if let Kind::Control(id) | Kind::Depth(id) = w.kind {
            if let Some(rest) = table().defs[id].rest() {
                self.link.set(id, rest);
            }
        }
    }

    fn scroll(&mut self, x: f32, y: f32, notches: f32) {
        let Some(w) = self.hit(x, y) else { return };
        let by = if notches > 0.0 { 1 } else if notches < 0.0 { -1 } else { return };
        match w.kind {
            Kind::Control(id) | Kind::Cell(id) | Kind::Depth(id) => {
                let wrap = matches!(table().defs[id].look, Look::Choice(_));
                self.step(id, by, wrap);
            }
            _ => {}
        }
    }

    fn key(&mut self, code: Code) {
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
                s.push(c);
            }
        }
    }

    // ---- drawing ----------------------------------------------------------------

    fn draw_ground(&self, c: &mut Canvas) {
        c.fill_path(&rounded(Rect::new(0.0, 0.0, WIDTH, HEIGHT), 0.0), &fill(GROUND, 1.0));
        let (thin, thick) = (pen(CONTOUR, CONTOUR_ALPHA, 0.7), pen(CONTOUR, CONTOUR_ALPHA, 1.3));
        for l in &self.contours {
            c.stroke_path(&polyline(&l.points), if l.index { &thick } else { &thin });
        }
    }

    fn draw_header(&self, c: &mut Canvas, f: Fonts, patch: Option<&Patch>) {
        let w = text(c, f.extrabold, 28.0, BRIGHT, 1.0, 24.0, 54.0, Align::Left, "AKMĒ");
        text(c, f.regular, 12.0, LABEL, 1.0, 24.0 + w + 18.0, 52.0, Align::Left, "Novation Peak editor");
        let link = self.link.status();
        let (dot, words) = match (link.connection, link.synced, link.standby) {
            (Connection::Searching, ..) => (AWAY, "Looking for the Peak on USB…"),
            (_, _, true) => (AWAY, "Peak connected · another Akmē is listening"),
            (_, false, _) => (AWAY, "Peak connected · reading its patch…"),
            (_, true, _) => (LIVE, "Peak connected · in sync"),
        };
        let buttons_x = self.layout.widgets.iter().filter(|w| matches!(w.kind, Kind::Button(_))).map(|w| w.rect.x).fold(WIDTH, f32::min);
        let tw = text(c, f.regular, 11.0, LABEL, 1.0, buttons_x - 16.0, 48.0, Align::Right, words);
        c.fill_path(&circle(buttons_x - 16.0 - tw - 10.0, 44.0, 3.5), &fill(dot, 1.0));

        for wdg in self.layout.widgets.iter().filter(|w| matches!(w.kind, Kind::Button(_) | Kind::Name)) {
            let r = wdg.rect;
            match wdg.kind {
                Kind::Button(a) => {
                    c.fill_path(&rounded(r, 6.0), &fill(BUTTON, 1.0));
                    let label = if a == Action::Pull { "Pull from Peak" } else { "Send to Peak" };
                    text(c, f.semibold, 12.0, INK, 1.0, r.x + r.w / 2.0, r.y + r.h / 2.0 + 4.5, Align::Centre, label);
                }
                Kind::Name => {
                    let editing = self.editing.is_some();
                    c.fill_path(&rounded(r, 6.0), &fill(if editing { WELL } else { CARD }, 1.0));
                    if editing {
                        c.stroke_path(&rounded(r, 6.0), &pen(accent(Accent::Voice), 0.9, 1.2));
                    }
                    let name = self.editing.clone().or_else(|| patch.map(|p| p.name())).unwrap_or_else(|| "—".into());
                    let nw = text(c, f.semibold, 16.0, INK, 1.0, r.x + 12.0, r.y + 23.0, Align::Left, &name);
                    if editing {
                        let x = r.x + 13.0 + nw;
                        let mut caret = Path::new();
                        caret.move_to(x, r.y + 9.0);
                        caret.line_to(x, r.y + 26.0);
                        c.stroke_path(&caret, &pen(accent(Accent::Voice), 1.0, 1.4));
                    } else {
                        text(c, f.regular, 10.0, DIM, 1.0, r.right() - 10.0, r.y + 22.0, Align::Right, "edit buffer");
                    }
                }
                _ => {}
            }
        }
    }

    fn draw_sections(&self, c: &mut Canvas, f: Fonts, patch: Option<&Patch>) {
        for s in &self.layout.sections {
            c.fill_path(&rounded(s.rect, 6.0), &fill(CARD, CARD_ALPHA));
            let (x, y) = (s.rect.x + 12.0, s.rect.y + 12.0 + 12.0);
            let w = text(c, f.semibold, 12.0, BRIGHT, 1.0, x, y, Align::Left, &s.title.to_uppercase());
            let mut end = x + w;
            if s.menu {
                menu_mark(c, end + 7.0, y - 4.0);
                end += 12.0;
            }
            let mut rule = Path::new();
            rule.move_to(end + 8.0, y - 4.0);
            rule.line_to(s.rect.right() - 12.0, y - 4.0);
            c.stroke_path(&rule, &pen(accent(s.accent), 0.9, 2.0));
            for &(title, sx, sy) in &s.subs {
                text(c, f.semibold, 10.5, accent(s.accent), 1.0, sx, sy + 11.0, Align::Left, &title.to_uppercase());
            }
            if let (Some((pic, r)), Some(p)) = (s.picture, patch) {
                self.draw_picture(c, pic, r, p, s.accent);
            }
        }
    }

    fn draw_picture(&self, c: &mut Canvas, pic: Picture, r: Rect, p: &Patch, a: Accent) {
        let t = table();
        let v = |k: String| p.get(&t.defs[t.id(&k)]) as f32 / 127.0;
        let points: Vec<(f32, f32)> = match pic {
            Picture::Env(prefix) => {
                let get = |s: &str| v(format!("{prefix}.{s}"));
                let seg = |x: f32| 4.0 + x * (r.w - 30.0) / 4.0;
                let (top, bottom) = (r.y + 2.0, r.bottom() - 1.0);
                let sustain = top + (1.0 - get("sustain")) * (bottom - top);
                let mut x = r.x;
                let mut pts = vec![(x, bottom)];
                x += seg(get("delay")) - 4.0;
                pts.push((x, bottom));
                x += seg(get("attack"));
                pts.push((x, top));
                x += seg(get("hold")) - 4.0;
                pts.push((x, top));
                x += seg(get("decay"));
                pts.push((x, sustain));
                x = (x + 14.0).max(r.x + r.w * 0.62);
                pts.push((x, sustain));
                x += seg(get("release"));
                pts.push((x.min(r.right()), bottom));
                pts
            }
            Picture::Lfo(prefix) => {
                let wave = p.get(&t.defs[t.id(&format!("{prefix}.wave"))]);
                (0..=48)
                    .map(|i| {
                        let u = i as f32 / 48.0;
                        let ph = (u * 2.0).fract();
                        let y = match wave {
                            0 => 1.0 - 4.0 * (ph - 0.5).abs(),
                            1 => (ph * TAU).sin(),
                            2 => 1.0 - 2.0 * ph,
                            _ => if ph < 0.5 { 1.0 } else { -1.0 },
                        };
                        (r.x + u * r.w, r.y + r.h / 2.0 - y * (r.h / 2.0 - 2.0))
                    })
                    .collect()
            }
        };
        c.stroke_path(&polyline(&points), &pen(accent(a), 0.95, 1.6));
    }

    fn draw_controls(&self, c: &mut Canvas, f: Fonts, patch: Option<&Patch>) {
        let t = table();
        for w in self.layout.widgets.iter().filter(|w| self.visible(w)) {
            match w.kind {
                Kind::Control(id) => {
                    let d = &t.defs[id];
                    let v = patch.map(|p| p.get(d));
                    self.draw_control(c, f, w, d, v);
                }
                Kind::Animate(i) => {
                    let label = ["Animate 1", "Animate 2"][i];
                    self.draw_toggle(c, f, w, label, self.link.animate_on(i), false, true);
                }
                Kind::Tab(i) => {
                    let on = i == self.tab;
                    c.fill_path(&rounded(w.rect, 5.0), &fill(if on { accent(Accent::Matrix) } else { BUTTON }, 1.0));
                    let label = ["Mod matrix · 16", "FX matrix · 4"][i];
                    let ink = if on { CAP } else { LABEL };
                    let tw = text(c, f.semibold, 11.0, ink, 1.0, w.rect.x + 11.0, w.rect.y + 18.0, Align::Left, label);
                    if i == 1 {
                        let x = w.rect.x + 11.0 + tw + 7.0;
                        if on {
                            c.stroke_path(&circle(x, w.rect.y + 14.0, 2.4), &pen(CAP, 0.9, 1.3));
                        } else {
                            menu_mark(c, x, w.rect.y + 14.0);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// The label under a control, tinted when the setting is buried in the Peak's menus.
    fn label(c: &mut Canvas, f: Fonts, w: &Widget, y: f32, label: &str, menu: bool) {
        let s = fitted(c, f.regular, 10.0, w.rect.w + 2.0, label);
        text(c, f.regular, 10.0, if menu { MENU_LABEL } else { LABEL }, 1.0, w.rect.x + w.rect.w / 2.0, y, Align::Centre, &s);
    }

    fn draw_control(&self, c: &mut Canvas, f: Fonts, w: &Widget, d: &Def, v: Option<u8>) {
        let r = w.rect;
        let ink = accent(w.accent);
        let alpha = if v.is_some() { 1.0 } else { 0.35 };
        match d.look {
            Look::Knob | Look::Bipolar(_) => {
                let (cx, cy) = (r.x + r.w / 2.0, r.y + 18.0);
                c.stroke_path(&arc(cx, cy, KNOB_R, knob_angle(0.0), knob_angle(1.0)), &pen(TRACK, alpha, 3.0));
                if let Some(v) = v {
                    let a = knob_angle(d.fraction(v));
                    let from = match d.look {
                        Look::Bipolar(centre) => knob_angle(d.fraction(centre)),
                        _ => knob_angle(0.0),
                    };
                    if (a - from).abs() > 0.01 {
                        c.stroke_path(&arc(cx, cy, KNOB_R, from, a), &pen(ink, 1.0, 3.0));
                    }
                }
                c.fill_path(&circle(cx, cy, 9.5), &fill(CAP, 1.0));
                c.stroke_path(&circle(cx, cy, 9.5), &pen(CAP_RIM, alpha, 1.0));
                let a = knob_angle(v.map(|v| d.fraction(v)).unwrap_or(0.0));
                let mut pointer = Path::new();
                pointer.move_to(cx + a.sin() * 2.5, cy - a.cos() * 2.5);
                pointer.line_to(cx + a.sin() * 8.5, cy - a.cos() * 8.5);
                c.stroke_path(&pointer, &pen(BRIGHT, alpha, 1.8));
                let shown = v.map(|v| d.text(v)).unwrap_or_else(|| "—".into());
                text(c, f.regular, 10.0, DIM, 1.0, cx, r.y + 45.0, Align::Centre, &shown);
                Self::label(c, f, w, r.y + 56.0, &d.label, d.menu);
            }
            Look::Choice(_) | Look::Number { .. } => {
                let bx = Rect::new(r.x + 1.0, r.y, r.w - 2.0, 21.0);
                c.fill_path(&rounded(bx, 4.0), &fill(WELL, 1.0));
                let shown = v.map(|v| d.text(v)).unwrap_or_else(|| "—".into());
                // A size smaller before giving up and cutting the text.
                let (mut size, mut s) = (10.5, fitted(c, f.regular, 10.5, bx.w - 6.0, &shown));
                if s != shown {
                    size = 9.5;
                    s = fitted(c, f.regular, size, bx.w - 4.0, &shown);
                }
                text(c, f.regular, size, INK, alpha, bx.x + bx.w / 2.0, bx.y + 14.5, Align::Centre, &s);
                Self::label(c, f, w, r.y + 35.0, &d.label, d.menu);
            }
            Look::Toggle => {
                let on = v.is_some_and(|v| v > d.min);
                self.draw_toggle(c, f, w, &d.label, on, d.menu, v.is_some());
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_toggle(&self, c: &mut Canvas, f: Fonts, w: &Widget, label: &str, on: bool, menu: bool, live: bool) {
        let r = w.rect;
        let (cx, cy) = (r.x + r.w / 2.0, r.y + 9.0);
        let pill = Rect::new(cx - 12.0, cy - 6.5, 24.0, 13.0);
        let alpha = if live { 1.0 } else { 0.35 };
        c.fill_path(&rounded(pill, 6.5), &fill(if on { accent(w.accent) } else { TRACK }, alpha));
        let knob_x = if on { pill.right() - 6.5 } else { pill.x + 6.5 };
        c.fill_path(&circle(knob_x, cy, 4.5), &fill(if on { GROUND } else { DIM }, alpha));
        Self::label(c, f, w, r.y + 30.0, label, menu);
    }

    fn draw_matrix(&self, c: &mut Canvas, f: Fonts, patch: Option<&Patch>) {
        let xs = self.layout.matrix_x;
        let hy = self.layout.matrix_head_y + 12.0;
        for (i, h) in ["#", "Source A", "Source B", "Depth", "Destination"].iter().enumerate() {
            text(c, f.semibold, 9.5, DIM, 1.0, xs[i], hy, Align::Left, &h.to_uppercase());
        }
        let t = table();
        let right = xs[5] - 8.0;
        for &(tab, n, y) in self.layout.matrix_rows.iter().filter(|r| r.0 == self.tab) {
            let row = Rect::new(xs[0] - 6.0, y, right - xs[0] + 12.0, MATRIX_ROW);
            c.fill_path(&rounded(row, 3.0), &fill(ROW, 1.0));
            text(c, f.regular, 10.5, DIM, 1.0, xs[0], y + 12.5, Align::Left, &format!("{n:02}"));
            let prefix = if tab == 0 { "mod" } else { "fxmod" };
            let get = |s: &str| {
                let d = &t.defs[t.id(&format!("{prefix}{n}.{s}"))];
                (d, patch.map(|p| p.get(d)))
            };
            let (depth_def, depth) = get("depth");
            let (_, dest) = get("dest");
            let empty = depth == depth_def.rest() && dest.is_none_or(|v| v == 0);
            for (col, field) in [(1, "src_a"), (2, "src_b"), (4, "dest")] {
                let (d, v) = get(field);
                let mut shown = v.map(|v| d.text(v)).unwrap_or_else(|| "—".into());
                // An unused slot, or no second source: a dash rather than "Direct".
                if empty || (field == "src_b" && v == Some(0)) {
                    shown = "—".into();
                }
                let width = xs[col + 1] - xs[col] - 8.0;
                let s = fitted(c, f.regular, 10.5, width, &shown);
                text(c, f.regular, 10.5, if empty { FAINT } else { INK }, 1.0, xs[col], y + 12.5, Align::Left, &s);
            }
            // The depth bar: zero in the middle.
            let (bx, bw) = (xs[3], xs[4] - xs[3] - 8.0);
            let mid = bx + bw / 2.0;
            c.fill_path(&rounded(Rect::new(bx, y + 7.5, bw, 2.0), 1.0), &fill(TRACK, 1.0));
            if let Some(v) = depth {
                let off = (v as f32 - 64.0) / 64.0 * (bw / 2.0);
                let bar = if off >= 0.0 { Rect::new(mid, y + 4.5, off, 8.0) } else { Rect::new(mid + off, y + 4.5, -off, 8.0) };
                c.fill_path(&rounded(bar, 1.5), &fill(accent(Accent::Matrix), if empty { 0.4 } else { 1.0 }));
            }
            c.fill_path(&rounded(Rect::new(mid - 0.5, y + 3.0, 1.0, 11.0), 0.0), &fill(DIM, 1.0));
            if let Some(v) = depth {
                let s = depth_def.text(v);
                text(c, f.regular, 10.5, accent(Accent::Matrix), if empty { 0.4 } else { 1.0 }, right, y + 12.5, Align::Right, &s);
            }
        }
    }

    fn draw_footer(&self, c: &mut Canvas, f: Fonts) {
        let y = HEIGHT - 14.0;
        let mut x = 24.0;
        x += text(c, f.regular, 10.0, MENU_LABEL, 1.0, x, y, Align::Left, "Tinted labels") + 4.0;
        x += text(c, f.regular, 10.0, DIM, 1.0, x, y, Align::Left, "(and ringed sections):") + 4.0;
        for s in ["menu-only on the Peak", "Bitwig: HW Instrument (notes, audio back) → Akmē", "The whole patch is saved with the project"] {
            x += text(c, f.regular, 10.0, DIM, 1.0, x, y, Align::Left, s) + 22.0;
        }
    }
}

/// Works around a vizia bug (as Apse's panel does): when the pointer leaves past the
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
        Some("akme-panel")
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
                WindowEvent::KeyDown(code, _) if self.editing.is_some() => self.key(code),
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
        let patch = self.link.patch();
        canvas.save();
        canvas.translate(ox, oy);
        canvas.scale(scale, scale);
        self.draw_ground(canvas);
        self.draw_header(canvas, f, patch.as_ref());
        self.draw_sections(canvas, f, patch.as_ref());
        self.draw_controls(canvas, f, patch.as_ref());
        self.draw_matrix(canvas, f, patch.as_ref());
        self.draw_footer(canvas, f);
        canvas.restore();
    }
}
