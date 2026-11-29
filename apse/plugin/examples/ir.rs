//! Runs a WAV through Apse, wet only, to a 32-bit float WAV: for comparing Apse against
//! another reverb fed the same dry signal (character/spire.md's dry renders).
//! cargo run --release --example ir -- <in.wav> <out.wav> [mode name] [setting=value...]
//! Settings: time (s), size, predelay (s), diffusion, modulation, damp, color (-1..1),
//! width, mix (default 1), tail (seconds of silence added after the input, default 30).
use std::path::Path;

use apse::dsp::engine::{Controls, Engine};
use apse::dsp::modes::MODES;

/// A WAV's frames as stereo floats (mono is doubled), and its sample rate.
fn read_wav(path: &Path) -> (Vec<[f32; 2]>, f32) {
    let bytes = std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let word = |at: usize, n: usize| bytes[at..at + n].iter().rev().fold(0u32, |acc, b| acc << 8 | *b as u32);
    assert!(&bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE", "not a WAV");
    let (mut format, mut channels, mut rate, mut bits, mut data) = (0, 0, 0, 0, None);
    let mut at = 12;
    while at + 8 <= bytes.len() {
        let (id, len) = (&bytes[at..at + 4], word(at + 4, 4) as usize);
        let body = at + 8;
        match id {
            b"fmt " => {
                format = word(body, 2);
                channels = word(body + 2, 2) as usize;
                rate = word(body + 4, 4);
                bits = word(body + 14, 2) as usize;
                if format == 0xFFFE {
                    format = word(body + 24, 2); // the extensible format's sub-format
                }
            }
            b"data" => data = Some(&bytes[body..(body + len).min(bytes.len())]),
            _ => {}
        }
        at = body + len + (len & 1);
    }
    let data = data.expect("no data chunk");
    let width = bits / 8;
    let sample = |s: &[u8]| -> f32 {
        match (format, bits) {
            (3, 32) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
            (1, 16) => i16::from_le_bytes([s[0], s[1]]) as f32 / 32_768.0,
            (1, 24) => ((i32::from_le_bytes([0, s[0], s[1], s[2]])) >> 8) as f32 / 8_388_608.0,
            (1, 32) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2_147_483_648.0,
            other => panic!("unsupported WAV format {other:?}"),
        }
    };
    let frames = data
        .chunks_exact(width * channels)
        .map(|f| {
            let l = sample(&f[..width]);
            let r = if channels > 1 { sample(&f[width..2 * width]) } else { l };
            [l, r]
        })
        .collect();
    (frames, rate as f32)
}

fn write_wav(path: &Path, frames: &[[f32; 2]], rate: f32) {
    let data_len = (frames.len() * 8) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&3u16.to_le_bytes()); // IEEE float
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&(rate as u32).to_le_bytes());
    out.extend_from_slice(&(rate as u32 * 8).to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    frames.iter().flatten().for_each(|x| out.extend_from_slice(&x.to_le_bytes()));
    std::fs::write(path, out).unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (input, output) = (Path::new(&args[1]), Path::new(&args[2]));
    let slug = |name: &str| name.to_lowercase().replace(' ', "-");
    let mode_name = args.get(3).map_or("plate", |s| s.as_str());
    let mode = MODES.iter().position(|m| slug(m.name) == slug(mode_name)).unwrap_or_else(|| panic!("no mode {mode_name}"));
    let mut c = Controls { mix: 1.0, predelay_s: 0.0, ..Default::default() };
    let mut tail_s = 30.0;
    for setting in args.iter().skip(4) {
        let (key, value) = setting.split_once('=').expect("settings look like damp=0.5");
        let value: f32 = value.parse().unwrap();
        let slot = match key {
            "time" => &mut c.time_s,
            "size" => &mut c.size,
            "predelay" => &mut c.predelay_s,
            "diffusion" => &mut c.diffusion,
            "modulation" => &mut c.modulation,
            "damp" => &mut c.damp,
            "color" => &mut c.color,
            "width" => &mut c.width,
            "mix" => &mut c.mix,
            "tail" => &mut tail_s,
            other => panic!("no such setting: {other}"),
        };
        *slot = value;
    }
    let (dry, rate) = read_wav(input);
    let mut engine = Engine::new(rate);
    engine.set_mode(mode);
    // Let the mode change's fade settle before the input arrives.
    for _ in 0..(0.05 * rate) as usize {
        engine.process([0.0; 2], &c);
    }
    let silence = std::iter::repeat([0.0; 2]).take((tail_s * rate) as usize);
    let wet: Vec<[f32; 2]> = dry.into_iter().chain(silence).map(|x| engine.process(x, &c)).collect();
    write_wav(output, &wet, rate);
}
