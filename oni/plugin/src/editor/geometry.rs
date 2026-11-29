//! Where everything sits on the 1920 x 900 panel (logical px), after the mock-up Jeremy
//! approved. Pure data, so the layout can be tested without a window.

use crate::layout::{table, Look, ARPS, FILTER_MODES, FX1_FAMILIES, FX2_FAMILIES, LAYER_MODES, VARIANTS};

pub const WIDTH: f32 = 1920.0;
pub const HEIGHT: f32 = 900.0;

const EDGE: f32 = 24.0;
const GAP: f32 = 12.0;
const PAD: f32 = 12.0;
const TOP: f32 = 36.0;
const ROW_A: (f32, f32) = (82.0, 388.0);
const ROW_B: (f32, f32) = (482.0, 380.0);
/// Section widths, left to right; each row fills the panel between its edges.
const ROW_A_WIDTHS: [f32; 4] = [470.0, 470.0, 368.0, 528.0];
const ROW_B_WIDTHS: [f32; 4] = [560.0, 600.0, 400.0, 276.0];
const KNOB: (f32, f32) = (58.0, 58.0);
const CELL_H: f32 = 40.0;
const TOGGLE: (f32, f32) = (44.0, 34.0);
const CHIP_H: f32 = 22.0;
const STEP: f32 = 4.0;
const MOD_ROW: f32 = 58.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    #[cfg(test)]
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    Osc1,
    Osc2,
    Noise,
    Filter,
    Motion,
    Effects,
    Plain,
    /// Stored with the voice only.
    Stored,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    /// One cycle of an oscillator's mask (0 or 1).
    Wave(usize),
    /// Where the mask envelope travels across 0-511.
    MaskTravel(usize),
    /// An envelope's shape, from the settings under this key prefix.
    Env(&'static str),
    Pitch,
    Filter,
    Lfo(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A control with its label underneath, drawn by its look.
    Control(usize),
    /// A choice or number in a row, without a label.
    Cell(usize),
    /// A horizontal amount bar.
    Bar(usize),
    /// A chip that sets a choice to one value.
    Pick(usize, i16),
    /// A chip that picks an effect's family, keeping its variant.
    Family(usize, i16),
    /// A chip that picks an effect's variant within its family.
    Variant(usize, i16),
    Send,
    Name,
}

#[derive(Clone, Copy, Debug)]
pub struct Widget {
    pub kind: Kind,
    pub rect: Rect,
    pub accent: Accent,
}

#[derive(Clone, Debug)]
pub struct Section {
    pub title: &'static str,
    pub rect: Rect,
    pub accent: Accent,
}

/// A fixed piece of text: (x, baseline y, words, a heading rather than a quiet label).
pub type Caption = (f32, f32, &'static str, bool);

#[derive(Default)]
pub struct Panel {
    pub sections: Vec<Section>,
    pub widgets: Vec<Widget>,
    pub pictures: Vec<(Picture, Rect, Accent)>,
    pub captions: Vec<(Caption, Accent)>,
    /// Where each effect's one-line description goes: (type setting, x, baseline y).
    pub effect_notes: Vec<(usize, f32, f32)>,
}

impl Panel {
    fn section(&mut self, title: &'static str, rect: Rect, accent: Accent) {
        self.sections.push(Section { title, rect, accent });
    }

    fn widget(&mut self, kind: Kind, rect: Rect, accent: Accent) {
        self.widgets.push(Widget { kind, rect, accent });
    }

    /// Labelled controls left to right from (x, y); choices and numbers take `cell_w`.
    fn controls(&mut self, keys: &[String], x: f32, y: f32, cell_w: f32, accent: Accent) {
        let mut x = x;
        for key in keys {
            let id = table().id(key);
            let (w, h) = match table().defs[id].look {
                Look::Knob | Look::Bipolar => KNOB,
                Look::Toggle => TOGGLE,
                Look::Choice(_) | Look::Number => (cell_w, CELL_H),
            };
            self.widget(Kind::Control(id), Rect::new(x, y, w, h), accent);
            x += w + STEP;
        }
    }

    /// A row of equal chips from (x, y); returns where the row ends.
    fn chips(&mut self, kinds: impl Iterator<Item = Kind>, x: f32, y: f32, w: f32, per_row: usize, accent: Accent) -> f32 {
        let mut bottom = y;
        for (i, kind) in kinds.enumerate() {
            let rect = Rect::new(x + (i % per_row) as f32 * (w + STEP), y + (i / per_row) as f32 * (CHIP_H + STEP), w, CHIP_H);
            bottom = rect.bottom();
            self.widget(kind, rect, accent);
        }
        bottom
    }

    fn caption(&mut self, x: f32, y: f32, words: &'static str, heading: bool, accent: Accent) {
        self.captions.push(((x, y, words, heading), accent));
    }
}

fn keys(prefix: &str, names: &[&str]) -> Vec<String> {
    names.iter().map(|n| format!("{prefix}.{n}")).collect()
}

/// Section rectangles for a row of the given widths.
fn row(top: (f32, f32), widths: [f32; 4]) -> [Rect; 4] {
    let mut x = EDGE;
    widths.map(|w| {
        let rect = Rect::new(x, top.0, w, top.1);
        x += w + GAP;
        rect
    })
}

fn header(p: &mut Panel) {
    p.widget(Kind::Name, Rect::new(330.0, 20.0, 190.0, 34.0), Accent::Plain);
    p.controls(&keys("voice", &["mode"]), 560.0, 20.0, 110.0, Accent::Plain);
    p.controls(&keys("voice", &["volume", "transpose", "porta", "spread", "rate"]), 700.0, 8.0, 0.0, Accent::Plain);
    p.widget(Kind::Send, Rect::new(WIDTH - EDGE - 150.0, 20.0, 150.0, 34.0), Accent::Stored);
}

fn oscillator(p: &mut Panel, n: usize, r: Rect, accent: Accent) {
    let prefix = format!("osc{}", n + 1);
    let (x, w) = (r.x + PAD, r.w - 2.0 * PAD);
    p.section(["Oscillator 1", "Oscillator 2"][n], r, accent);
    p.pictures.push((Picture::Wave(n), Rect::new(x, r.y + TOP, w, 110.0), accent));
    p.pictures.push((Picture::MaskTravel(n), Rect::new(x, r.y + 152.0, w, 16.0), accent));
    p.controls(&keys(&prefix, &["mask", "semi", "tune", "mask_start", "mask_speed", "mask_loop"]), x, r.y + 178.0, 64.0, accent);
    p.pictures.push((Picture::Env(["osc1", "osc2"][n]), Rect::new(x, r.y + 246.0, w, 60.0), accent));
    p.controls(&keys(&prefix, &["attack", "decay", "sustain", "release", "level", "loop"]), x, r.y + 316.0, 0.0, accent);
}

fn noise_and_pitch(p: &mut Panel, r: Rect) {
    let (x, w, a) = (r.x + PAD, r.w - 2.0 * PAD, Accent::Noise);
    p.section("Noise", r, a);
    p.pictures.push((Picture::Env("noise"), Rect::new(x, r.y + TOP, w, 44.0), a));
    p.controls(&keys("noise", &["freq", "track", "attack", "decay", "sustain"]), x, r.y + 88.0, 0.0, a);
    p.controls(&keys("noise", &["release", "level", "loop"]), x, r.y + 150.0, 0.0, a);
    p.caption(x, r.y + 230.0, "PITCH ENVELOPE", true, a);
    p.pictures.push((Picture::Pitch, Rect::new(x, r.y + 240.0, w, 50.0), a));
    p.controls(&keys("pitch", &["start", "speed", "end"]), x, r.y + 300.0, 0.0, a);
}

fn filter(p: &mut Panel, r: Rect) {
    let (x, w, a) = (r.x + PAD, r.w - 2.0 * PAD, Accent::Filter);
    let mode = table().id("filter.mode");
    p.section("Filter", r, a);
    p.pictures.push((Picture::Filter, Rect::new(x, r.y + TOP, w, 130.0), a));
    p.chips((0..FILTER_MODES.len() as i16).map(|v| Kind::Pick(mode, v)), x, r.y + 176.0, 60.0, 4, a);
    p.caption(r.right() - PAD - 150.0, r.y + 191.0, "Second filter", false, a);
    p.widget(Kind::Cell(table().id("filter.extra")), Rect::new(r.right() - PAD - 70.0, r.y + 176.0, 70.0, CHIP_H), a);
    p.controls(&keys("filter", &["cutoff", "reso", "track"]), x, r.y + 210.0, 0.0, a);
    p.pictures.push((Picture::Env("filter"), Rect::new(x + 3.0 * (KNOB.0 + STEP) + 8.0, r.y + 210.0, w - 3.0 * (KNOB.0 + STEP) - 8.0, 54.0), a));
    p.controls(&keys("filter", &["attack", "decay", "sustain", "release", "level", "loop"]), x, r.y + 276.0, 0.0, a);
}

fn modulation(p: &mut Panel, r: Rect) {
    let (x, a) = (r.x + PAD, Accent::Motion);
    p.section("Modulation", r, a);
    let rows: [(&'static str, &str, Option<usize>); 5] =
        [("Velocity", "velocity", None), ("Mod wheel", "wheel", None), ("Aftertouch", "touch", None), ("LFO 1", "lfo1", Some(0)), ("LFO 2", "lfo2", Some(1))];
    for (i, (name, prefix, lfo)) in rows.into_iter().enumerate() {
        let y = r.y + TOP + 6.0 + i as f32 * MOD_ROW;
        let id = |s: &str| table().id(&format!("{prefix}.{s}"));
        // The three fixed routes travel with the voice (copper); the LFOs are live.
        p.caption(x, y + 15.0, name, true, if lfo.is_some() { Accent::Plain } else { Accent::Stored });
        p.caption(x + 84.0, y + 15.0, "→", false, Accent::Plain);
        p.widget(Kind::Cell(id("dest")), Rect::new(x + 102.0, y, 90.0, CHIP_H), a);
        p.widget(Kind::Bar(id("amount")), Rect::new(x + 204.0, y + 3.0, 120.0, 16.0), a);
        if let Some(n) = lfo {
            p.controls(&keys(prefix, &["wave", "speed", "delay", "decay"]), x + 364.0, y, 38.0, a);
            p.pictures.push((Picture::Lfo(n), Rect::new(x + 204.0, y + 26.0, 120.0, 20.0), a));
        }
    }
}

fn effects(p: &mut Panel, r: Rect) {
    let (x, a) = (r.x + PAD, Accent::Effects);
    p.section("Effects", r, a);
    p.caption(x, r.bottom() - 16.0, "Signal path: filter → FX 1 → FX 2 → out", false, Accent::Plain);
    for (n, (title, families)) in [("FX 1", FX1_FAMILIES), ("FX 2", FX2_FAMILIES)].into_iter().enumerate() {
        let y = r.y + TOP + 8.0 + n as f32 * 160.0;
        let (kind, mix) = (table().id(&format!("fx{}.type", n + 1)), table().id(&format!("fx{}.mix", n + 1)));
        p.caption(x, y + 15.0, title, true, Accent::Plain);
        p.chips((0..families.len() as i16).map(|f| Kind::Family(kind, f)), x + 50.0, y, 84.0, 4, a);
        p.caption(x + 410.0, y + 15.0, "Mix", false, Accent::Plain);
        p.widget(Kind::Bar(mix), Rect::new(x + 440.0, y + 3.0, 96.0, 16.0), a);
        let bottom = p.chips((0..VARIANTS).map(|v| Kind::Variant(kind, v)), x, y + 34.0, 32.0, VARIANTS as usize, a);
        p.effect_notes.push((kind, x, bottom + 22.0));
    }
}

fn arp(p: &mut Panel, r: Rect) {
    let (x, a) = (r.x + PAD, Accent::Plain);
    let pattern = table().id("arp.type");
    p.section("Arpeggiator", r, a);
    p.controls(&keys("arp", &["tempo", "hold", "retrig"]), x, r.y + TOP + 4.0, 70.0, a);
    p.chips((0..ARPS.len() as i16).map(|v| Kind::Pick(pattern, v)), x, r.y + 96.0, 59.0, 6, a);
}

fn layer(p: &mut Panel, r: Rect) {
    let (x, a) = (r.x + PAD, Accent::Stored);
    let mode = table().id("layer.mode");
    p.section("Layer / split", r, a);
    p.chips((0..LAYER_MODES.len() as i16).map(|v| Kind::Pick(mode, v)), x, r.y + TOP + 4.0, 80.0, 3, a);
    p.controls(&keys("layer", &["voice", "semi", "tune"]), x, r.y + 82.0, 80.0, a);
    p.controls(&keys("layer", &["balance", "pan"]), x, r.y + 132.0, 80.0, a);
}

pub fn panel() -> Panel {
    let mut p = Panel::default();
    header(&mut p);
    let [osc1, osc2, noise, filt] = row(ROW_A, ROW_A_WIDTHS);
    oscillator(&mut p, 0, osc1, Accent::Osc1);
    oscillator(&mut p, 1, osc2, Accent::Osc2);
    noise_and_pitch(&mut p, noise);
    filter(&mut p, filt);
    let [mods, fx, arps, layers] = row(ROW_B, ROW_B_WIDTHS);
    modulation(&mut p, mods);
    effects(&mut p, fx);
    arp(&mut p, arps);
    layer(&mut p, layers);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn rows_fill_the_panel_exactly() {
        for widths in [ROW_A_WIDTHS, ROW_B_WIDTHS] {
            assert_eq!(row(ROW_A, widths)[3].right(), WIDTH - EDGE);
        }
        assert!(ROW_B.0 + ROW_B.1 <= HEIGHT - 30.0);
    }

    #[test]
    fn nothing_overlaps_or_leaves_its_section() {
        let p = panel();
        let boxes: Vec<Rect> = p.widgets.iter().map(|w| w.rect).chain(p.pictures.iter().map(|x| x.1)).collect();
        for (i, a) in boxes.iter().enumerate() {
            for b in &boxes[i + 1..] {
                assert!(!a.overlaps(b), "{a:?} overlaps {b:?}");
            }
            let in_header = a.bottom() <= ROW_A.0;
            let in_section = p.sections.iter().any(|s| a.x >= s.rect.x + PAD - 1.0 && a.right() <= s.rect.right() - PAD + 1.0 && a.y >= s.rect.y && a.bottom() <= s.rect.bottom() - 6.0);
            assert!(in_header || in_section, "{a:?} is outside every section");
        }
    }

    #[test]
    fn every_setting_has_exactly_one_home() {
        let p = panel();
        let t = table();
        let mut seen = HashSet::new();
        for w in &p.widgets {
            if let Kind::Control(id) | Kind::Cell(id) | Kind::Bar(id) = w.kind {
                assert!(seen.insert(id), "{} appears twice", t.defs[id].key);
            }
        }
        let by_chips: HashSet<usize> = p.widgets.iter().filter_map(|w| match w.kind {
            Kind::Pick(id, _) | Kind::Family(id, _) => Some(id),
            _ => None,
        }).collect();
        for (id, d) in t.defs.iter().enumerate() {
            assert!(seen.contains(&id) ^ by_chips.contains(&id), "{} has {} homes", d.key, if seen.contains(&id) { "two" } else { "no" });
        }
    }
}
