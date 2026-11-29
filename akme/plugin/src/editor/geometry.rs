//! Where everything sits on the 1920 x 900 panel (logical px), after the chosen mockup
//! ("Instrument + contours"). Pure data, so the layout can be tested without a window.

use crate::layout::{table, Look};

pub const WIDTH: f32 = 1920.0;
pub const HEIGHT: f32 = 900.0;

const PAD: f32 = 12.0;
const HEADING: f32 = 30.0;
const ROW_GAP: f32 = 8.0;
const COL_GAP: f32 = 4.0;
const KNOB_CELL: f32 = 58.0;
const SELECT_CELL: f32 = 40.0;
const TOGGLE_CELL: f32 = 34.0;
const ENV_PICTURE: f32 = 34.0;
const LFO_PICTURE: f32 = 26.0;
const LEFT_X: f32 = 24.0;
const RIGHT_X: f32 = 1396.0;
const RIGHT_W: f32 = 500.0;
const ROW_A: (f32, f32) = (82.0, 461.0);
const ROW_B: (f32, f32) = (475.0, 854.0);
const MOD_SECTION: (f32, f32) = (82.0, 472.0);
const FX_SECTION: (f32, f32) = (486.0, 854.0);
pub const MATRIX_ROW: f32 = 17.0;
/// The matrix's columns: number, source A, source B, depth, destination.
pub const MATRIX_COLS: [f32; 5] = [26.0, 1.0, 1.0, 96.0, 1.0];
const GAP: f32 = 12.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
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
    Voice,
    Shape,
    Motion,
    Effects,
    Matrix,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    /// The envelope's shape, from the settings under this key prefix.
    Env(&'static str),
    Lfo(&'static str),
}

#[derive(Clone, Debug)]
pub struct Section {
    pub title: &'static str,
    pub rect: Rect,
    pub accent: Accent,
    pub menu: bool,
    pub picture: Option<(Picture, Rect)>,
    /// Small headings inside the section (the effects' groups).
    pub subs: Vec<(&'static str, f32, f32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Pull,
    Push,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A control for one Peak setting, drawn by its look.
    Control(usize),
    /// A matrix cell: a choice (drawn as text) or the depth bar.
    Cell(usize),
    Depth(usize),
    Button(Action),
    Tab(usize),
    Animate(usize),
    Name,
}

#[derive(Clone, Copy, Debug)]
pub struct Widget {
    pub kind: Kind,
    pub rect: Rect,
    pub accent: Accent,
    /// For matrix rows: which tab shows it.
    pub tab: Option<usize>,
}

pub struct Panel {
    pub sections: Vec<Section>,
    pub widgets: Vec<Widget>,
    /// Matrix row labels: (tab, row number, y).
    pub matrix_rows: Vec<(usize, usize, f32)>,
    pub matrix_head_y: f32,
    pub matrix_x: [f32; 6],
}

/// A grid entry: a Peak setting, or one of the Animate buttons.
#[derive(Clone, Copy)]
enum Item {
    Setting(usize),
    Animate(usize),
}
use Item::{Animate, Setting};

fn key(k: &str) -> Item {
    Setting(table().id(k))
}

fn keys(ks: &[&str]) -> Vec<Item> {
    ks.iter().map(|k| key(k)).collect()
}

/// `prefix.name` for each name.
fn prefixed(prefix: &str, names: &[&str]) -> Vec<Item> {
    names.iter().map(|n| key(&format!("{prefix}.{n}"))).collect()
}

fn cell_height(item: Item) -> f32 {
    match item {
        Animate(_) => TOGGLE_CELL,
        Setting(id) => {
            match table().defs[id].look {
                Look::Knob | Look::Bipolar(_) => KNOB_CELL,
                Look::Toggle => TOGGLE_CELL,
                Look::Choice(_) | Look::Number { .. } => SELECT_CELL,
            }
        }
    }
}

/// Lays `items` out `cols` across from (x, y), `w` wide; returns the bottom.
fn grid(out: &mut Vec<Widget>, items: &[Item], cols: usize, x: f32, y: f32, w: f32, accent: Accent) -> f32 {
    let cw = (w - COL_GAP * (cols - 1) as f32) / cols as f32;
    let mut top = y;
    for row in items.chunks(cols) {
        let h = row.iter().map(|&i| cell_height(i)).fold(0.0, f32::max);
        for (c, &item) in row.iter().enumerate() {
            let rect = Rect::new(x + c as f32 * (cw + COL_GAP), top, cw, cell_height(item));
            let kind = match item {
                Setting(id) => Kind::Control(id),
                Animate(i) => Kind::Animate(i),
            };
            out.push(Widget { kind, rect, accent, tab: None });
        }
        top += h + ROW_GAP;
    }
    top - ROW_GAP
}

struct Spec {
    title: &'static str,
    width: f32,
    cols: usize,
    accent: Accent,
    menu: bool,
    picture: Option<Picture>,
    items: Vec<Item>,
}

fn spec(title: &'static str, width: f32, cols: usize, accent: Accent, items: Vec<Item>) -> Spec {
    Spec { title, width, cols, accent, menu: false, picture: None, items }
}

const OSC_TITLES: [&str; 3] = ["Osc 1", "Osc 2", "Osc 3"];
const ENV_PREFIXES: [&str; 3] = ["amp", "env1", "env2"];
const LFO_PREFIXES: [&str; 4] = ["lfo1", "lfo2", "lfo3", "lfo4"];
const LFO_TITLES: [&str; 4] = ["LFO 1", "LFO 2", "LFO 3", "LFO 4"];

fn osc(n: usize) -> Spec {
    let names = ["wave", "range", "shape_src", "fixed", "coarse", "fine", "shape", "vsync", "env1_shape", "lfo1_shape", "env2_pitch", "lfo2_pitch", "density", "density_detune", "bend", "table"];
    spec(OSC_TITLES[n - 1], 230.0, 4, Accent::Voice, prefixed(&format!("osc{n}"), &names))
}

fn env(title: &'static str, n: usize) -> Spec {
    let prefix = ENV_PREFIXES[n];
    let items = prefixed(prefix, &["delay", "attack", "hold", "decay", "sustain", "release", "velocity", "mono_trig", "repeats"]);
    Spec { picture: Some(Picture::Env(prefix)), ..spec(title, 150.0, 3, Accent::Motion, items) }
}

fn lfo(n: usize) -> Spec {
    let prefix = LFO_PREFIXES[n - 1];
    let (width, cols, names): (f32, usize, &[&str]) = if n <= 2 {
        (150.0, 3, &["wave", "range", "sync", "rate", "phase", "slew", "fade", "fade_mode", "fade_sync", "mono_trig", "one_shot", "common"])
    } else {
        (112.0, 2, &["wave", "sync_on", "rate", "phase", "slew", "fade"])
    };
    Spec { picture: Some(Picture::Lfo(prefix)), menu: n > 2, ..spec(LFO_TITLES[n - 1], width, cols, Accent::Motion, prefixed(prefix, names)) }
}

fn arp() -> Spec {
    let mut items = keys(&["arp.on", "arp.type", "arp.rhythm", "arp.octaves", "arp.gate", "arp.swing", "arp.chance", "arp.sync", "arp.latch", "arp.key_sync", "clock.bpm"]);
    items.extend([Animate(0), Animate(1)]);
    items.extend(keys(&["animate1.attack", "animate1.release", "animate2.attack", "animate2.release"]));
    Spec { title: "Arp · Clock · Animate", width: 0.0, cols: 4, accent: Accent::Motion, menu: false, picture: None, items }
}

fn place(out: &mut Panel, s: Spec, x: f32, (y0, y1): (f32, f32)) -> f32 {
    let rect = Rect::new(x, y0, s.width, y1 - y0);
    let inner_x = x + PAD;
    let inner_w = s.width - 2.0 * PAD;
    let mut y = y0 + PAD + HEADING;
    let picture = s.picture.map(|p| {
        let h = match p {
            Picture::Env(_) => ENV_PICTURE,
            Picture::Lfo(_) => LFO_PICTURE,
        };
        let r = Rect::new(inner_x, y, inner_w, h);
        y += h + ROW_GAP;
        (p, r)
    });
    grid(&mut out.widgets, &s.items, s.cols, inner_x, y, inner_w, s.accent);
    out.sections.push(Section { title: s.title, rect, accent: s.accent, menu: s.menu, picture, subs: Vec::new() });
    x + s.width + GAP
}

fn effects(out: &mut Panel) {
    let (y0, y1) = FX_SECTION;
    let rect = Rect::new(RIGHT_X, y0, RIGHT_W, y1 - y0);
    let groups: [(&'static str, f32, usize, Vec<Item>); 4] = [
        ("Global", 0.75, 2, keys(&["fx.routing", "fx.bypass", "fx.dry", "fx.wet", "fx.distortion"])),
        ("Chorus", 1.0, 2, prefixed("chorus", &["type", "mode", "level", "rate", "depth", "feedback", "lp", "hp"])),
        ("Delay", 1.2, 3, prefixed("delay", &["sync_on", "sync", "type", "level", "time", "feedback", "width", "lp", "hp", "slew", "ratio", "time_mode", "output"])),
        ("Reverb", 1.2, 3, prefixed("reverb", &["type", "level", "time", "size", "predelay", "mod", "mod_rate", "lp_damp", "hp_damp", "lp", "hp"])),
    ];
    let inner_w = RIGHT_W - 2.0 * PAD;
    let group_gap = 10.0;
    let total: f32 = groups.iter().map(|g| g.1).sum();
    let unit = (inner_w - group_gap * 3.0) / total;
    let mut x = RIGHT_X + PAD;
    let y = y0 + PAD + HEADING;
    let mut subs = Vec::new();
    for (title, fr, cols, items) in groups {
        let w = unit * fr;
        subs.push((title, x, y));
        grid(&mut out.widgets, &items, cols, x, y + 20.0, w, Accent::Effects);
        x += w + group_gap;
    }
    out.sections.push(Section { title: "Effects", rect, accent: Accent::Effects, menu: false, picture: None, subs });
}

fn modulation(out: &mut Panel) {
    let (y0, y1) = MOD_SECTION;
    out.sections.push(Section { title: "Modulation", rect: Rect::new(RIGHT_X, y0, RIGHT_W, y1 - y0), accent: Accent::Matrix, menu: false, picture: None, subs: Vec::new() });
    let x0 = RIGHT_X + PAD;
    let tabs_y = y0 + PAD + HEADING;
    for (i, w) in [(0usize, 136.0), (1, 112.0)] {
        let x = x0 + if i == 0 { 0.0 } else { 136.0 + 6.0 };
        out.widgets.push(Widget { kind: Kind::Tab(i), rect: Rect::new(x, tabs_y, w, 28.0), accent: Accent::Matrix, tab: None });
    }
    let inner_w = RIGHT_W - 2.0 * PAD;
    let gap = 8.0;
    let fixed: f32 = MATRIX_COLS[0] + MATRIX_COLS[3];
    let fr = (inner_w - fixed - gap * 4.0) / 3.0;
    let widths = [MATRIX_COLS[0], fr, fr, MATRIX_COLS[3], fr];
    let mut xs = [x0; 6];
    for i in 0..5 {
        xs[i + 1] = xs[i] + widths[i] + gap;
    }
    out.matrix_x = xs;
    out.matrix_head_y = tabs_y + 34.0;
    let first = out.matrix_head_y + 16.0;
    let t = table();
    for (tab, slots, prefix) in [(0usize, 16usize, "mod"), (1, 4, "fxmod")] {
        for s in 0..slots {
            let y = first + s as f32 * (MATRIX_ROW + 1.0);
            out.matrix_rows.push((tab, s + 1, y));
            let id = |f: &str| t.id(&format!("{prefix}{}.{f}", s + 1));
            let cells = [(Kind::Cell(id("src_a")), 1), (Kind::Cell(id("src_b")), 2), (Kind::Depth(id("depth")), 3), (Kind::Cell(id("dest")), 4)];
            for (kind, col) in cells {
                let rect = Rect::new(xs[col], y, widths[col], MATRIX_ROW);
                out.widgets.push(Widget { kind, rect, accent: Accent::Matrix, tab: Some(tab) });
            }
        }
    }
}

fn header(out: &mut Panel) {
    let y = 30.0;
    out.widgets.push(Widget { kind: Kind::Name, rect: Rect::new(300.0, y - 4.0, 210.0, 34.0), accent: Accent::Voice, tab: None });
    let t = table();
    out.widgets.push(Widget { kind: Kind::Control(t.id("patch.category")), rect: Rect::new(524.0, y - 4.0, 92.0, SELECT_CELL), accent: Accent::Voice, tab: None });
    out.widgets.push(Widget { kind: Kind::Control(t.id("patch.genre")), rect: Rect::new(624.0, y - 4.0, 92.0, SELECT_CELL), accent: Accent::Voice, tab: None });
    let mut x = WIDTH - 24.0;
    for (action, w) in [(Action::Push, 118.0), (Action::Pull, 128.0)] {
        x -= w;
        out.widgets.push(Widget { kind: Kind::Button(action), rect: Rect::new(x, y - 6.0, w, 36.0), accent: Accent::Voice, tab: None });
        x -= 8.0;
    }
}

pub fn panel() -> Panel {
    let mut p = Panel { sections: Vec::new(), widgets: Vec::new(), matrix_rows: Vec::new(), matrix_head_y: 0.0, matrix_x: [0.0; 6] };
    header(&mut p);

    let voice = spec("Voice", 170.0, 3, Accent::Voice, keys(&["voice.mode", "voice.unison", "voice.octave", "voice.detune", "voice.spread", "voice.pan", "voice.glide", "voice.glide_on", "voice.preglide", "voice.spread_mode", "osc.divergence"]));
    let mixer = spec("Mixer", 170.0, 3, Accent::Shape, keys(&["mix.osc1", "mix.osc2", "mix.osc3", "mix.ring", "mix.noise", "noise.lpf", "noise.hpf", "mix.vca", "mix.patch", "osc.drift"]));
    let filter = spec("Filter", 262.0, 3, Accent::Shape, keys(&["filter.freq", "filter.res", "filter.shape", "filter.overdrive", "filter.postdrive", "filter.slope", "filter.env1", "filter.amp", "filter.keytrack", "filter.lfo1", "filter.osc3", "filter.divergence"]));
    let mut x = LEFT_X;
    for s in [voice, osc(1), osc(2), osc(3), mixer, filter] {
        x = place(&mut p, s, x, ROW_A);
    }
    let mut x = LEFT_X;
    for s in [env("Amp Env", 0), env("Mod Env 1", 1), env("Mod Env 2", 2), lfo(1), lfo(2), lfo(3), lfo(4)] {
        x = place(&mut p, s, x, ROW_B);
    }
    let left_end = LEFT_X + 1352.0;
    let mut a = arp();
    a.width = left_end - x;
    place(&mut p, a, x, ROW_B);

    modulation(&mut p);
    effects(&mut p);
    p
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::Wire;
    use std::collections::HashSet;

    #[test]
    fn everything_fits_and_nothing_overlaps() {
        let p = panel();
        for (i, a) in p.sections.iter().enumerate() {
            assert!(a.rect.x >= 0.0 && a.rect.right() <= WIDTH && a.rect.bottom() <= HEIGHT, "{} is off the panel", a.title);
            for b in &p.sections[i + 1..] {
                assert!(!a.rect.overlaps(&b.rect), "{} overlaps {}", a.title, b.title);
            }
        }
        for (i, a) in p.widgets.iter().enumerate() {
            let home = p.sections.iter().find(|s| s.rect.contains(a.rect.x + 1.0, a.rect.y + 1.0));
            if let Some(s) = home {
                assert!(a.rect.right() <= s.rect.right() + 0.01 && a.rect.bottom() <= s.rect.bottom() - 6.0, "{:?} spills out of {}", a.kind, s.title);
            }
            for b in &p.widgets[i + 1..] {
                if a.tab.is_some() && b.tab.is_some() && a.tab != b.tab {
                    continue;
                }
                assert!(!a.rect.overlaps(&b.rect), "{:?} overlaps {:?}", a.kind, b.kind);
            }
        }
    }

    #[test]
    fn every_setting_has_one_control() {
        let p = panel();
        let mut seen = HashSet::new();
        for w in &p.widgets {
            if let Kind::Control(id) | Kind::Cell(id) | Kind::Depth(id) = w.kind {
                assert!(seen.insert(id), "{} appears twice", table().defs[id].key);
            }
        }
        let missing: Vec<&str> = table().defs.iter().enumerate().filter(|(i, _)| !seen.contains(i)).map(|(_, d)| d.key.as_str()).collect();
        assert!(missing.is_empty(), "no control for {missing:?}");
        // Every whole-patch setting is reachable too.
        assert!(table().defs.iter().any(|d| d.wire == Wire::Patch));
    }
}
