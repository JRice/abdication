//! Where everything sits on the 1600 x 840 panel (logical px), after the chosen "Plates"
//! mock-up: oscillator plates, noise and cross-mod, the two filters with routing and amp along
//! the top; envelopes A/B/C, LFOs W/X/Y/Z and Layer A's routings underneath. Pure data, so the
//! layout can be tested without a window.

use crate::controls::{id, ENVELOPES, FADERS, LFOS, CLASSIC, DIGITAL, WAVESHAPER};

pub const WIDTH: f32 = 1600.0;
pub const HEIGHT: f32 = 840.0;

pub const KNOB_W: f32 = 46.0;
pub const KNOB_H: f32 = 58.0;
const TOGGLE: (f32, f32) = (40.0, 18.0);
const CHOICE_H: f32 = 20.0;
const FADER_W: f32 = 26.0;
const PAD: f32 = 10.0;
const GAP: f32 = 12.0;
const TOP: f32 = 78.0;
const ROW_H: f32 = 398.0;
const LOWER: f32 = TOP + ROW_H + GAP;
const LOWER_H: f32 = HEIGHT - LOWER - 14.0;
const OSC_W: f32 = 206.0;
const NOISE_W: f32 = 150.0;
const ENV_W: f32 = 228.0;
const LFO_W: f32 = 132.0;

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

/// Each section's ink (earth tones, as in the mock-up).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accent {
    Osc,
    Mix,
    Filter,
    Amp,
    EnvB,
    EnvC,
    Lfo(usize),
    Voice,
}

/// A plate's picture, drawn from the live values.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Picture {
    /// Oscillator n's wave (by its type), in this rect.
    Wave(usize),
    /// Filter A (0) or B (1)'s response.
    Response(usize),
    /// LFO i's shape.
    Lfo(usize),
}

#[derive(Clone, Debug)]
pub struct Plate {
    pub title: String,
    pub rect: Rect,
    pub accent: Accent,
    /// A source letter in a square (A/B/C, W/X/Y/Z), with its job beside it.
    pub badge: Option<char>,
    pub picture: Option<(Picture, Rect)>,
    /// Small headings inside the plate: (text, x, y).
    pub subs: Vec<(&'static str, f32, f32)>,
}

/// When a widget is on show: always, or while a choice control sits at one of some indices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Show {
    Always,
    When(usize, &'static [usize]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A control drawn by its look.
    Control(usize),
    /// A choice drawn as a small header value (the voice settings in the top bar).
    Pill(usize),
    /// A choice that is also its plate's picture: click for its list.
    Screen(usize),
    /// A Digital oscillator's screen (0–3): click for Korg's wavetables.
    Table(usize),
    LayerPrev,
    LayerNext,
    LayerList,
}

#[derive(Clone, Copy, Debug)]
pub struct Widget {
    pub kind: Kind,
    pub rect: Rect,
    pub accent: Accent,
    pub show: Show,
}

pub struct Panel {
    pub plates: Vec<Plate>,
    pub widgets: Vec<Widget>,
    pub scope: Rect,
    pub layer_name: Rect,
    pub routings: Rect,
}

struct Builder {
    plates: Vec<Plate>,
    widgets: Vec<Widget>,
}

impl Builder {
    fn add(&mut self, kind: Kind, rect: Rect, accent: Accent, show: Show) {
        self.widgets.push(Widget { kind, rect, accent, show });
    }

    fn control(&mut self, key: &str, rect: Rect, accent: Accent, show: Show) {
        self.add(Kind::Control(id(key)), rect, accent, show);
    }

    /// A row of knob-sized cells from (x, y), `KNOB_W` apart.
    fn knobs(&mut self, keys: &[String], x: f32, y: f32, accent: Accent, show: Show) {
        for (i, k) in keys.iter().enumerate() {
            self.control(k, Rect::new(x + i as f32 * KNOB_W, y, KNOB_W, KNOB_H), accent, show);
        }
    }

    fn plate(&mut self, title: impl Into<String>, rect: Rect, accent: Accent) -> &mut Plate {
        self.plates.push(Plate { title: title.into(), rect, accent, badge: None, picture: None, subs: Vec::new() });
        self.plates.last_mut().unwrap()
    }
}

fn keys(prefix: &str, names: &[&str]) -> Vec<String> {
    names.iter().map(|n| format!("{prefix} {n}")).collect()
}

fn header(b: &mut Builder) {
    let y = 26.0;
    b.add(Kind::LayerPrev, Rect::new(176.0, y, 28.0, 28.0), Accent::Voice, Show::Always);
    b.add(Kind::LayerList, Rect::new(204.0, y, 200.0, 28.0), Accent::Voice, Show::Always);
    b.add(Kind::LayerNext, Rect::new(404.0, y, 28.0, 28.0), Accent::Voice, Show::Always);
    let pills: [(&str, f32); 8] = [
        ("Prog Voice Assign Mode", 92.0),
        ("Prog Unison Voices", 92.0),
        ("Prog Unison Detune", 92.0),
        ("Prog Unison Stereo Spread", 92.0),
        ("CommonPortamento", 76.0),
        ("CommonPortamento Type", 132.0),
        ("CommonPortamento Time %", 112.0),
        ("Voice Variation Scale All", 96.0),
    ];
    let mut x = 452.0;
    for (k, w) in pills {
        b.add(Kind::Pill(id(k)), Rect::new(x, y, w, 28.0), Accent::Voice, Show::Always);
        x += w + 6.0;
    }
    b.add(Kind::Pill(id("Prog Volume %")), Rect::new(x, y, 92.0, 28.0), Accent::Voice, Show::Always);
}

fn oscillator(b: &mut Builder, n: usize, x: f32) {
    let o = |k: &str| format!("Osc {n} {k}");
    let r = Rect::new(x, TOP, OSC_W, ROW_H);
    let screen = Rect::new(x + PAD, TOP + 36.0, OSC_W - 2.0 * PAD, 66.0);
    let p = b.plate(format!("Osc {n}"), r, Accent::Osc);
    p.picture = Some((Picture::Wave(n), screen));
    p.subs.push(("MIX", x + PAD, TOP + 246.0));
    let ty = id(&o("Osc Type"));
    let (inner, row1, row2, mix) = (x + PAD + 2.0, TOP + 108.0, TOP + 172.0, TOP + 262.0);
    b.control(&o("Enable"), Rect::new(x + PAD, TOP + 9.0, 18.0, 18.0), Accent::Osc, Show::Always);
    b.control(&o("Osc Type"), Rect::new(r.right() - PAD - 96.0, TOP + 8.0, 96.0, CHOICE_H), Accent::Osc, Show::Always);
    // The screen picks the wave: Classic's shapes, the Waveshaper's shapers, Digital's tables.
    let classic = Show::When(ty, &[CLASSIC, 1]);
    let digital = Show::When(ty, &[DIGITAL]);
    let shaper = Show::When(ty, &[WAVESHAPER]);
    b.add(Kind::Screen(id(&o("Classic Waveform"))), screen, Accent::Osc, classic);
    b.add(Kind::Screen(id(&o("Waveshaper Shaper"))), screen, Accent::Osc, shaper);
    b.add(Kind::Table(n - 1), screen, Accent::Osc, digital);
    b.knobs(&keys(&format!("Osc {n}"), &["Classic Wave Blend", "Classic PW/Morph", "Classic PW LFO", "Classic Detune"]), inner, row1, Accent::Osc, classic);
    b.knobs(&keys(&format!("Osc {n}"), &["Classic 2nd Saw Lvl", "Classic Detune LFO"]), inner, row2, Accent::Osc, classic);
    b.knobs(&keys(&format!("Osc {n}"), &["Digital Position", "Digital Morph", "Digital Xfade Width", "Digital Morph LFO"]), inner, row1, Accent::Osc, digital);
    b.control(&o("Digital Mod"), Rect::new(inner, row2 + 8.0, 2.0 * KNOB_W - 4.0, CHOICE_H), Accent::Osc, digital);
    b.control(&o("Digital Morph Type"), Rect::new(inner, row2 + 34.0, 2.0 * KNOB_W - 4.0, CHOICE_H), Accent::Osc, digital);
    b.knobs(&keys(&format!("Osc {n}"), &["Waveshaper Gain", "Waveshaper Offset", "Waveshaper Pre LPF", "Waveshaper PW LFO"]), inner, row1, Accent::Osc, shaper);
    b.control(&o("Waveshaper Input"), Rect::new(inner, row2 + 20.0, 2.0 * KNOB_W - 4.0, CHOICE_H), Accent::Osc, shaper);
    b.knobs(&keys(&format!("Osc {n}"), &["Octave", "Transpose"]), inner + 2.0 * KNOB_W, row2, Accent::Osc, Show::Always);
    b.knobs(&keys(&format!("Osc {n}"), &["Level", "Pan", "Filter A/B", "Tune"]), inner, mix, Accent::Mix, Show::Always);
}

fn noise_and_cross(b: &mut Builder, x: f32) {
    let r = Rect::new(x, TOP, NOISE_W, ROW_H);
    let p = b.plate("Noise", r, Accent::Mix);
    p.subs.push(("CROSS", x + PAD, TOP + 196.0));
    let w = (NOISE_W - 2.0 * PAD) / 3.0;
    b.control("Noise Enable", Rect::new(r.right() - PAD - TOGGLE.0, TOP + 9.0, TOGGLE.0, TOGGLE.1), Accent::Mix, Show::Always);
    b.control("Noise Source", Rect::new(x + PAD, TOP + 36.0, NOISE_W - 2.0 * PAD, CHOICE_H), Accent::Mix, Show::Always);
    for (i, k) in ["Noise Level", "Noise Cutoff", "Noise Speckle"].iter().enumerate() {
        b.control(k, Rect::new(x + PAD + i as f32 * w, TOP + 64.0, w, KNOB_H), Accent::Mix, Show::Always);
    }
    for (i, k) in ["Noise Pan", "Noise Filter A/B"].iter().enumerate() {
        b.control(k, Rect::new(x + PAD + i as f32 * w, TOP + 126.0, w, KNOB_H), Accent::Mix, Show::Always);
    }
    let toggles = [("Sync Enable", 0.0, 212.0), ("Sync 1->2", 1.0, 212.0), ("Sync 3->4", 2.0, 212.0), ("Ring Mod Enable", 0.0, 266.0), ("X-Mod Enable", 1.0, 266.0)];
    for (k, col, y) in toggles {
        b.control(k, Rect::new(x + PAD + col * w + 1.0, TOP + y, w - 4.0, TOGGLE.1), Accent::Mix, Show::Always);
    }
    b.control("Sync Mode", Rect::new(x + PAD, TOP + 238.0, NOISE_W - 2.0 * PAD, CHOICE_H), Accent::Mix, Show::Always);
    for (i, k) in ["Ring Mod Level", "X-Mod 1->2 Amount", "X-Mod 3->4 Amount"].iter().enumerate() {
        b.control(k, Rect::new(x + PAD + i as f32 * w, TOP + 292.0, w, KNOB_H), Accent::Mix, Show::Always);
    }
}

fn filters_and_amp(b: &mut Builder, x: f32) {
    let w = WIDTH - 16.0 - x;
    let h = 150.0;
    for (i, f) in ["A", "B"].iter().enumerate() {
        let y = TOP + i as f32 * (h + GAP);
        let p = b.plate(format!("Filter {f}"), Rect::new(x, y, w, h), Accent::Filter);
        let screen = Rect::new(x + PAD, y + 34.0, w - 2.0 * PAD, 44.0);
        p.picture = Some((Picture::Response(i), screen));
        let k = |s: &str| format!("Filter {f} {s}");
        b.control(&k("Enable"), Rect::new(x + w - PAD - TOGGLE.0, y + 9.0, TOGGLE.0, TOGGLE.1), Accent::Filter, Show::Always);
        b.control(&k("Resonance Type"), Rect::new(x + w - PAD - TOGGLE.0 - 100.0, y + 8.0, 92.0, CHOICE_H), Accent::Filter, Show::Always);
        b.control(&k("Bandpass"), Rect::new(x + w - PAD - TOGGLE.0 - 152.0, y + 9.0, 44.0, TOGGLE.1), Accent::Filter, Show::Always);
        let env = if i == 0 { Accent::EnvB } else { Accent::EnvC };
        let lfo = Accent::Lfo(i);
        let row = [(k("Cutoff"), Accent::Filter), (k("Resonance"), Accent::Filter), (k("Envelope"), env), (k("Vel->Env"), env), (k("Key Track %"), Accent::Filter), (k("LFO"), lfo)];
        for (j, (key, accent)) in row.iter().enumerate() {
            b.control(key, Rect::new(x + PAD + j as f32 * (KNOB_W + 8.0), y + 88.0, KNOB_W + 8.0, KNOB_H), *accent, Show::Always);
        }
    }
    let y = TOP + 2.0 * (h + GAP);
    b.plate("Amp", Rect::new(x, y, w, ROW_H - 2.0 * (h + GAP)), Accent::Amp);
    b.control("Filter Routing", Rect::new(x + w - PAD - 110.0, y + 8.0, 110.0, CHOICE_H), Accent::Filter, Show::Always);
    b.control("Amp VCA Type", Rect::new(x + w - PAD - 230.0, y + 8.0, 110.0, CHOICE_H), Accent::Amp, Show::Always);
    let amp: Vec<String> = ["Amp Level", "Amp Velocity", "Amp Drive", "Amp Key Track"].iter().map(|s| s.to_string()).collect();
    b.knobs(&amp, x + 90.0, y + 8.0, Accent::Amp, Show::Always);
}

fn envelopes(b: &mut Builder) {
    for (i, (letter, prefix, job)) in ENVELOPES.iter().enumerate() {
        let x = 16.0 + i as f32 * (ENV_W + GAP);
        let accent = [Accent::Amp, Accent::EnvB, Accent::EnvC][i];
        let p = b.plate(*job, Rect::new(x, LOWER, ENV_W, LOWER_H), accent);
        p.badge = Some(*letter);
        b.control(&format!("{prefix} Loop"), Rect::new(x + ENV_W - PAD - TOGGLE.0 - 4.0, LOWER + 9.0, TOGGLE.0 + 4.0, TOGGLE.1), accent, Show::Always);
        let span = (ENV_W - 2.0 * PAD - FADER_W) / (FADERS.len() - 1) as f32;
        for (j, (k, _)) in FADERS.iter().enumerate() {
            b.control(&format!("{prefix} {k}"), Rect::new(x + PAD + j as f32 * span, LOWER + 40.0, FADER_W, 210.0), accent, Show::Always);
        }
        b.control(&format!("{prefix} Preset"), Rect::new(x + PAD, LOWER + LOWER_H - 34.0, ENV_W - 2.0 * PAD, CHOICE_H), accent, Show::Always);
    }
}

fn lfos(b: &mut Builder) {
    let x0 = 16.0 + 3.0 * (ENV_W + GAP);
    for (i, (letter, prefix, job)) in LFOS.iter().enumerate() {
        let x = x0 + i as f32 * (LFO_W + GAP);
        let accent = Accent::Lfo(i);
        let screen = Rect::new(x + PAD, LOWER + 36.0, LFO_W - 2.0 * PAD, 40.0);
        let p = b.plate(*job, Rect::new(x, LOWER, LFO_W, LOWER_H), accent);
        p.badge = Some(*letter);
        p.picture = Some((Picture::Lfo(i), screen));
        let k = |s: &str| format!("{prefix} {s}");
        b.add(Kind::Screen(id(&k("Waveform"))), screen, accent, Show::Always);
        let sync = id(&k("Tempo Sync"));
        let (left, right) = (x + PAD + 2.0, x + PAD + 2.0 + KNOB_W + 12.0);
        b.control(&k("Frequency %"), Rect::new(left, LOWER + 84.0, KNOB_W, KNOB_H), accent, Show::When(sync, &[0]));
        b.control(&k("Note Length"), Rect::new(left, LOWER + 100.0, KNOB_W + 4.0, CHOICE_H), accent, Show::When(sync, &[1]));
        b.control(&k("Curve"), Rect::new(right, LOWER + 84.0, KNOB_W, KNOB_H), accent, Show::Always);
        b.control(&k("Fade"), Rect::new(left, LOWER + 146.0, KNOB_W, KNOB_H), accent, Show::Always);
        b.control(&k("Delay"), Rect::new(right, LOWER + 146.0, KNOB_W, KNOB_H), accent, Show::Always);
        b.control(&k("Tempo Sync"), Rect::new(x + PAD, LOWER + 212.0, LFO_W - 2.0 * PAD, TOGGLE.1), accent, Show::Always);
        b.control(&k("Sync Notes Mode"), Rect::new(x + PAD, LOWER + 236.0, LFO_W - 2.0 * PAD, CHOICE_H), accent, Show::Always);
        // Each LFO's built-in depth: W and X on their filter's cutoff, Z on pitch (and the wheel).
        let depths: &[&str] = match letter {
            'W' => &["Filter A LFO"],
            'X' => &["Filter B LFO"],
            'Z' => &["CommonTune LFO %", "CommonTune LFO Mod Wheel"],
            _ => &[],
        };
        for (j, d) in depths.iter().enumerate() {
            b.control(d, Rect::new(if j == 0 { left } else { right }, LOWER + 262.0, KNOB_W, KNOB_H), accent, Show::Always);
        }
    }
}

pub fn panel() -> Panel {
    let mut b = Builder { plates: Vec::new(), widgets: Vec::new() };
    header(&mut b);
    for n in 1..=4 {
        oscillator(&mut b, n, 16.0 + (n - 1) as f32 * (OSC_W + GAP));
    }
    let noise_x = 16.0 + 4.0 * (OSC_W + GAP);
    noise_and_cross(&mut b, noise_x);
    filters_and_amp(&mut b, noise_x + NOISE_W + GAP);
    envelopes(&mut b);
    lfos(&mut b);
    let rx = 16.0 + 3.0 * (ENV_W + GAP) + 4.0 * (LFO_W + GAP);
    let routings = Rect::new(rx, LOWER, WIDTH - 16.0 - rx, LOWER_H);
    b.plate("Layer A routings", routings, Accent::Voice);
    Panel { plates: b.plates, widgets: b.widgets, scope: Rect::new(WIDTH - 16.0 - 200.0, 20.0, 200.0, 40.0), layer_name: Rect::new(204.0, 26.0, 200.0, 28.0), routings }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown_together(a: &Show, b: &Show) -> bool {
        match (a, b) {
            (Show::When(c1, i1), Show::When(c2, i2)) if c1 == c2 => i1.iter().any(|i| i2.contains(i)),
            _ => true,
        }
    }

    #[test]
    fn widgets_fit_the_panel_and_dont_overlap() {
        let p = panel();
        for w in &p.widgets {
            assert!(w.rect.x >= 0.0 && w.rect.y >= 0.0 && w.rect.right() <= WIDTH && w.rect.bottom() <= HEIGHT, "{w:?} off the panel");
        }
        for (i, a) in p.widgets.iter().enumerate() {
            for b in &p.widgets[i + 1..] {
                let screen = matches!(a.kind, Kind::Screen(_) | Kind::Table(_)) || matches!(b.kind, Kind::Screen(_) | Kind::Table(_));
                if !screen && shown_together(&a.show, &b.show) {
                    assert!(!a.rect.overlaps(&b.rect), "{a:?} overlaps {b:?}");
                }
            }
        }
    }

    #[test]
    fn widgets_sit_inside_their_plates() {
        let p = panel();
        for w in p.widgets.iter().filter(|w| w.rect.y > TOP) {
            assert!(p.plates.iter().any(|pl| pl.rect.contains(w.rect.x, w.rect.y) && pl.rect.contains(w.rect.right() - 0.1, w.rect.bottom() - 0.1)), "{w:?} outside every plate");
        }
    }
}
