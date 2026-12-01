//! Reading the stand-in audio thread's recordings: levels, a brightness measure, WAV files.

use crate::audio::SAMPLE_RATE;
use crate::Result;
use std::time::Duration;

/// Level windows for the analyses.
pub const WINDOW: Duration = Duration::from_millis(5);

pub fn db(level: f32) -> f32 {
    20.0 * level.max(1e-6).log10()
}

pub fn frames(d: Duration) -> u64 {
    (d.as_secs_f64() * SAMPLE_RATE) as u64
}

pub fn median(mut values: Vec<f32>) -> f32 {
    values.sort_by(|a, b| a.partial_cmp(b).unwrap());
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

/// An interleaved recording, read in WINDOW-long pieces.
pub struct Take<'a> {
    pub samples: &'a [f32],
    pub channels: usize,
}

impl Take<'_> {
    fn window(&self, index: usize) -> &[f32] {
        let size = frames(WINDOW) as usize * self.channels;
        let start = (index * size).min(self.samples.len());
        &self.samples[start..(start + size).min(self.samples.len())]
    }

    pub fn windows(&self, from: u64, to: u64) -> std::ops::Range<usize> {
        (from / frames(WINDOW)) as usize..(to / frames(WINDOW)) as usize
    }

    pub fn peak(&self, index: usize) -> f32 {
        self.window(index).iter().fold(0.0f32, |m, s| m.max(s.abs()))
    }

    /// Sample-to-sample change relative to level on the first channel: rises as the sound
    /// gets brighter, which is what opening the filter should do.
    pub fn brightness(&self, index: usize) -> f32 {
        let first: Vec<f32> = self.window(index).iter().step_by(self.channels).copied().collect();
        let energy: f32 = first.iter().map(|s| s * s).sum();
        let change: f32 = first.windows(2).map(|p| (p[1] - p[0]).powi(2)).sum();
        if energy > 0.0 { (change / energy).sqrt() } else { 0.0 }
    }

    pub fn median_of(&self, range: std::ops::Range<usize>, measure: impl Fn(&Self, usize) -> f32) -> f32 {
        median(range.map(|i| measure(self, i)).collect())
    }
}

pub fn write_wav(path: &str, samples: &[f32], channels: usize) -> Result<()> {
    let spec = hound::WavSpec { channels: channels as u16, sample_rate: SAMPLE_RATE as u32, bits_per_sample: 32, sample_format: hound::SampleFormat::Float };
    let mut writer = hound::WavWriter::create(path, spec)?;
    samples.iter().try_for_each(|&s| writer.write_sample(s))?;
    writer.finalize()?;
    Ok(())
}

