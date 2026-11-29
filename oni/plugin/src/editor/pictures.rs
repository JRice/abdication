//! The shapes the panel draws from a voice's settings: waveforms, envelopes, the filter's
//! response, LFO waves. Pure geometry, so it can be tested without a window.
//!
//! The filter curve is a schematic: the Mask's cutoff scale in Hz hasn't been measured.

use std::f32::consts::TAU;

use super::geometry::Rect;

const STEPS: usize = 96;
/// The filter picture spans three decades (20 Hz to 20 kHz) and this many dB.
const DECADES: f32 = 3.0;
const DB_TOP: f32 = 18.0;
const DB_BOTTOM: f32 = -42.0;
const BUTTERWORTH_Q: f32 = 0.707;

pub type Points = Vec<(f32, f32)>;

/// `f` over one unit of x, drawn across `r` with y in -1..1 around its middle.
fn plot(r: Rect, f: impl Fn(f32) -> f32) -> Points {
    (0..=STEPS)
        .map(|i| {
            let u = i as f32 / STEPS as f32;
            (r.x + u * r.w, r.y + r.h / 2.0 - f(u).clamp(-1.0, 1.0) * (r.h / 2.0 - 4.0))
        })
        .collect()
}

/// The outline of a recorded mask across `r`: its top edge left to right, then its bottom
/// edge right to left, so it can be filled as one shape.
pub fn band(r: Rect, columns: &[[i8; 2]]) -> Points {
    let x = |i: usize| r.x + (i as f32 + 0.5) / columns.len() as f32 * r.w;
    let y = |v: i8| r.y + r.h / 2.0 - v as f32 / 127.0 * (r.h / 2.0 - 4.0);
    let top = columns.iter().enumerate().map(|(i, c)| (x(i), y(c[1])));
    let bottom = columns.iter().enumerate().rev().map(|(i, c)| (x(i), y(c[0])));
    top.chain(bottom).collect()
}

/// Attack, decay, sustain and release as the Mask counts them (0-15 each).
pub fn envelope(r: Rect, attack: i16, decay: i16, sustain: i16, release: i16) -> Points {
    let unit = r.w / 60.0;
    let (top, bottom) = (r.y + 4.0, r.bottom() - 3.0);
    let level = bottom - (bottom - top) * sustain as f32 / 15.0;
    let x1 = r.x + 2.0 + attack as f32 * unit;
    let x2 = x1 + (decay as f32 + 1.0) * unit;
    let x3 = (x2 + 8.0 * unit).max(r.x + r.w * 0.55);
    let x4 = (x3 + (release as f32 + 1.0) * unit).min(r.right());
    vec![(r.x, bottom), (x1, top), (x2, level), (x3, level), (x4, bottom)]
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Response {
    LowPass,
    HighPass,
    BandPass,
    Notch,
}

impl Response {
    pub fn of_mode(mode: i16) -> Self {
        [Self::LowPass, Self::HighPass, Self::BandPass, Self::Notch][mode.clamp(0, 3) as usize]
    }
}

/// Gain in dB of a two-pole filter at frequency ratio `f` (1 = cutoff).
fn gain_db(response: Response, f: f32, q: f32) -> f32 {
    let through = (1.0 - f * f).abs();
    let denominator = ((1.0 - f * f).powi(2) + (f / q).powi(2)).sqrt();
    let numerator = match response {
        Response::LowPass => 1.0,
        Response::HighPass => f * f,
        Response::BandPass => f / q,
        Response::Notch => through,
    };
    20.0 * (numerator / denominator).max(1e-6).log10()
}

/// Resonance 0-30 as a Q, from flat to a tall peak.
pub fn q_of(reso: i16) -> f32 {
    BUTTERWORTH_Q * 2f32.powf(reso as f32 / 30.0 * 4.5)
}

/// The curve of one filter with its cutoff at `position` (0..1 across the picture);
/// `poles` is 1 for 12 dB/octave, 2 for the same filter twice.
pub fn response(r: Rect, response: Response, position: f32, q: f32, poles: f32) -> Points {
    (0..=STEPS)
        .map(|i| {
            let u = i as f32 / STEPS as f32;
            let db = gain_db(response, 10f32.powf(DECADES * (u - position)), q) * poles;
            let height = (DB_TOP - db.clamp(DB_BOTTOM, DB_TOP)) / (DB_TOP - DB_BOTTOM);
            (r.x + u * r.w, r.y + 2.0 + height * (r.h - 4.0))
        })
        .collect()
}

/// The second filter when it sits at a fixed frequency: LP1-LP7 or HP1-HP7 of the EXTRA
/// setting (2-15). Their real frequencies are unknown: they are spread evenly here.
pub fn fixed_second(extra: i16) -> Option<(Response, f32)> {
    let spread = |n: i16| 0.2 + 0.1 * n as f32;
    match extra {
        2..=8 => Some((Response::LowPass, spread(extra - 2))),
        9..=15 => Some((Response::HighPass, spread(extra - 9))),
        _ => None,
    }
}

/// Two cycles of an LFO wave, in the Mask's order: sine, square, up, down, saws, step,
/// half sine, random.
pub fn lfo(r: Rect, wave: i16) -> Points {
    let stepped = |u: f32, values: &[f32]| values[((u * values.len() as f32) as usize).min(values.len() - 1)];
    plot(r, |x| {
        let u = (x * 2.0).fract();
        match wave {
            0 => (u * TAU).sin(),
            1 => if u < 0.5 { 1.0 } else { -1.0 },
            2 => 2.0 * u - 1.0,
            3 => 1.0 - 2.0 * u,
            4 => 1.0 - 2.0 * (u * 2.0).fract(),
            5 => stepped(u, &[-1.0, -0.33, 0.33, 1.0]),
            6 => (u * TAU / 2.0).sin() * 2.0 - 1.0,
            _ => stepped(u, &[0.3, -0.8, 0.9, -0.2, 0.6, -0.6, 0.1, -1.0]),
        }
    })
}

/// Pitch gliding from the start offset to the note, then to the end offset on release
/// (offsets in semitones, -60..60).
pub fn pitch(r: Rect, start: i16, end: i16) -> Points {
    let y = |semis: i16| r.y + r.h / 2.0 - semis as f32 / 60.0 * (r.h / 2.0 - 4.0);
    vec![(r.x, y(start)), (r.x + r.w * 0.3, y(0)), (r.x + r.w * 0.7, y(0)), (r.right(), y(end))]
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Rect = Rect::new(100.0, 50.0, 300.0, 100.0);

    fn inside(points: &Points) -> bool {
        points.iter().all(|&(x, y)| x >= BOX.x - 0.01 && x <= BOX.right() + 0.01 && y >= BOX.y - 0.01 && y <= BOX.bottom() + 0.01 && y.is_finite())
    }

    #[test]
    fn every_picture_stays_in_its_box() {
        assert!(inside(&band(BOX, &[[-127, 127], [0, 0], [127, 127]])));
        for v in [0, 7, 15] {
            assert!(inside(&envelope(BOX, v, v, v, v)));
            assert!(inside(&lfo(BOX, v % 8)));
        }
        for mode in 0..4 {
            for reso in [0, 30] {
                assert!(inside(&response(BOX, Response::of_mode(mode), 0.5, q_of(reso), 2.0)));
            }
        }
        assert!(inside(&pitch(BOX, -60, 60)));
    }

    #[test]
    fn a_low_pass_passes_lows_and_cuts_highs_twice_as_fast_with_four_poles() {
        let at = |f: f32, poles: f32| gain_db(Response::LowPass, f, BUTTERWORTH_Q) * poles;
        assert!(at(0.1, 1.0).abs() < 0.1);
        assert!((at(10.0, 1.0) + 40.0).abs() < 0.5, "12 dB/octave is 40 dB/decade");
        assert!((at(10.0, 2.0) + 80.0).abs() < 1.0);
        assert!(gain_db(Response::LowPass, 1.0, q_of(30)) > 20.0, "full resonance peaks at the cutoff");
        assert!(gain_db(Response::Notch, 1.0, BUTTERWORTH_Q) < -100.0);
    }

    #[test]
    fn second_filter_positions() {
        assert_eq!(fixed_second(1), None, "24 dB is the same filter again, not a fixed one");
        assert_eq!(fixed_second(9).unwrap().0, Response::HighPass);
    }
}
