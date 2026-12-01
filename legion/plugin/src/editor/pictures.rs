//! The plates' pictures, from live values: oscillator waves (drawn from the chosen shape, since
//! only Korg's mixed output reaches Legion), filter responses and LFO shapes. Pure functions
//! returning points in a rect, so they can be tested without a window.

use super::geometry::Rect;
use std::f32::consts::TAU;

const POINTS: usize = 160;

/// One cycle of a wave named like Korg's (Saw, Pulse, Triangle, Square, Sine, Random…), with
/// `width` (0..1) as the pulse width or the morph.
pub fn wave_by_name(name: &str, phase: f32, width: f32) -> f32 {
    let p = phase.rem_euclid(1.0);
    let n = name.to_lowercase();
    let saw = 1.0 - 2.0 * p;
    let pulse = if p < width.clamp(0.05, 0.95) { 1.0 } else { -1.0 };
    let tri = if p < 0.5 { 4.0 * p - 1.0 } else { 3.0 - 4.0 * p };
    let square = if p < 0.5 { 1.0 } else { -1.0 };
    let parts: Vec<f32> = n
        .split('/')
        .map(|part| {
            if part.contains("double saw") {
                0.5 * saw + 0.5 * (1.0 - 2.0 * (p * 2.0).fract())
            } else if part.contains("detuned saw") {
                0.6 * saw + 0.4 * (1.0 - 2.0 * (p * 1.02).fract())
            } else if part.contains("shark") {
                if p < 0.5 { (p * 2.0 * std::f32::consts::FRAC_PI_2).sin() * 2.0 - 1.0 } else { 1.0 - (p - 0.5) * 4.0 }
            } else if part.contains("saw") || part.contains("ramp") {
                saw
            } else if part.contains("pulse") {
                pulse
            } else if part.contains("square") {
                square
            } else if part.contains("tri") {
                tri
            } else if part.contains("random") || part.contains("s&h") || part.contains("step") {
                let step = (p * 8.0).floor();
                ((step * 12.9898).sin() * 43758.547).fract() * 2.0 - 1.0
            } else {
                (p * TAU).sin()
            }
        })
        .collect();
    parts.iter().sum::<f32>() / parts.len().max(1) as f32
}

/// A Digital oscillator's stand-in picture until the wavetables are drawn (v0.2): a few
/// harmonics that brighten as the position moves.
pub fn digital(phase: f32, position: f32) -> f32 {
    let p = phase * TAU;
    let k = 1.0 + position * 6.0;
    ((p).sin() + (p * 2.0).sin() * 0.5 * position + (p * k).sin() * 0.3 * position) / (1.0 + 0.8 * position)
}

/// A waveshaper's stand-in picture: a sine through a fold whose depth follows the gain.
pub fn shaped(phase: f32, gain: f32, offset: f32) -> f32 {
    let s = (phase * TAU).sin() * (1.0 + 3.0 * gain) + (offset - 0.5) * 2.0;
    ((s + 1.0).rem_euclid(4.0) - 2.0).abs() - 1.0
}

/// Two cycles of `f` across `r`, peaks at 80 % of its half height.
pub fn cycles(r: Rect, f: impl Fn(f32) -> f32) -> Vec<(f32, f32)> {
    (0..=POINTS)
        .map(|i| {
            let x = i as f32 / POINTS as f32;
            (r.x + x * r.w, r.y + r.h / 2.0 - f(x * 2.0).clamp(-1.25, 1.25) * r.h * 0.4)
        })
        .collect()
}

/// A low- (or band-) pass response across `r`: `cutoff` and `res` as the knobs' 0..1, the
/// frequency axis logarithmic from 20 Hz to 20 kHz, 0 dB a third of the way down.
pub fn response(r: Rect, cutoff: f32, res: f32, bandpass: bool) -> Vec<(f32, f32)> {
    let fc = cutoff.clamp(0.0, 1.0);
    let q = 0.7 + res.clamp(0.0, 1.0).powi(2) * 9.0;
    (0..=POINTS)
        .map(|i| {
            let x = i as f32 / POINTS as f32;
            let ratio = 2f32.powf((x - fc) * 10.0);
            let (re, im) = (1.0 - ratio * ratio, ratio / q);
            let mag = 1.0 / (re * re + im * im).sqrt();
            let mag = if bandpass { mag * ratio / q } else { mag };
            let db = 20.0 * mag.max(1e-4).log10();
            let y = r.y + r.h / 3.0 - db / 48.0 * r.h;
            (r.x + x * r.w, y.clamp(r.y + 1.0, r.bottom() - 1.0))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waves_stay_in_range() {
        for name in ["Saw", "Pulse", "Triangle", "Saw/Pulse", "Double Saw", "Shark Fin", "Random 1", "Sine"] {
            for i in 0..100 {
                let v = wave_by_name(name, i as f32 / 100.0, 0.3);
                assert!((-1.01..=1.01).contains(&v), "{name} gave {v}");
            }
        }
    }

    #[test]
    fn response_peaks_near_the_cutoff() {
        let r = Rect::new(0.0, 0.0, 100.0, 60.0);
        let pts = response(r, 0.5, 0.9, false);
        let (peak_x, _) = pts.iter().copied().fold((0.0, f32::MAX), |best, p| if p.1 < best.1 { p } else { best });
        assert!((peak_x - 50.0).abs() < 6.0, "peak at {peak_x}");
    }
}
