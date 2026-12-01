//! The write test: load a saved state, rewrite one routing's intensity in it, load that back
//! while a note is held, then check the plugin took the new value (in its saved state and in
//! its sound) and listen for whether the reload cut the note.
//!
//! multi/poly's setState returns at once and applies the state later on the message thread,
//! so every wait here dispatches messages (see `messages`) and watches for the change.

use crate::analysis::{db, frames, write_wav, Take, WINDOW};
use crate::audio::{Note, SAMPLE_RATE};
use crate::messages::MessagePump;
use crate::perf::{Performance, Routing};
use crate::plugin::Plugin;
use crate::report::Report;
use crate::Result;
use std::time::{Duration, Instant};

const NOTE: i16 = 48; // C3
/// How long a loaded state may take to show up before we give up on it.
const APPLY_LIMIT: Duration = Duration::from_secs(5);
const SETTLE: Duration = Duration::from_millis(500);
const BEFORE: Duration = Duration::from_millis(1500);
const AFTER: Duration = Duration::from_millis(1500);
const RELEASE: Duration = Duration::from_millis(500);
const WAV: &str = "poke.wav";
const POKED_STATE: &str = "poke-state.bin";

pub struct Request {
    pub state: Vec<u8>,
    /// Which routing to rewrite; without one, the test lists them and stops.
    pub routing: Option<usize>,
    pub intensity: f32,
}

/// Every routing, with a guess at its destination's name from the host parameters.
pub fn routing_lines(plugin: &Plugin, routings: &[Routing]) -> Vec<String> {
    let params = plugin.parameters();
    routings
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let prefix = r.layer.map(|l| format!("{l}: ")).unwrap_or_default();
            let names: Vec<&str> = r
                .base
                .map(|base| {
                    params
                        .iter()
                        .filter(|p| p.title.starts_with(&prefix))
                        .filter(|p| plugin.value_text(p.id, plugin.value(p.id)).trim().parse::<f32>().is_ok_and(|v| (v - base).abs() < 1e-3))
                        .take(3)
                        .map(|p| p.title.as_str())
                        .collect()
                })
                .unwrap_or_default();
            let guess = if names.is_empty() { String::new() } else { format!("  maybe: {}", names.join(" | ")) };
            format!("  [{i:>2}] {}{guess}", r.describe())
        })
        .collect()
}

// ---- Listening -----------------------------------------------------------------------------

/// What the held note did around the reload, which ran from frame `start` until the plugin
/// showed the new value at frame `applied`.
fn listen(report: &mut Report, take: &Take, start: u64, applied: u64) {
    let before = take.windows(start.saturating_sub(frames(Duration::from_secs(1))), start);
    let after = take.windows(applied + frames(Duration::from_millis(300)), applied + frames(Duration::from_millis(1000)));
    let (level_before, level_after) = (take.median_of(before.clone(), Take::peak), take.median_of(after.clone(), Take::peak));
    report.line(format!("Level before the reload: {:.1} dBFS, after: {:.1} dBFS", db(level_before), db(level_after)));
    if db(level_before) < -70.0 {
        report.line("The held note made no sound, so this can't tell whether a reload cuts voices.");
        return;
    }
    let (bright_before, bright_after) = (take.median_of(before, Take::brightness), take.median_of(after, Take::brightness));
    report.line(format!("Brightness before: {bright_before:.4}, after: {bright_after:.4} ({:+.1} dB)", db(bright_after) - db(bright_before)));

    let around = take.windows(start, applied + frames(Duration::from_millis(300)));
    let dip = around.clone().map(|i| take.peak(i)).fold(f32::MAX, f32::min);
    let quiet = around.filter(|&i| db(take.peak(i)) < db(level_before) - 30.0).count();
    report.line(format!("Lowest level around the reload: {:.1} dBFS", db(dip)));
    report.line(format!("Time more than 30 dB below the held note: {:.0} ms", quiet as f64 * WINDOW.as_secs_f64() * 1000.0));
    let verdict = if quiet == 0 {
        "the note carried on through the reload"
    } else if db(level_after) < db(level_before) - 30.0 {
        "the reload cut the note and it didn't come back"
    } else {
        "the reload dropped the sound briefly, then the note came back"
    };
    report.line(format!("So: {verdict}."));
}

// ---- The test ------------------------------------------------------------------------------

fn performance(plugin: &Plugin) -> Option<Performance> {
    plugin.component_state().ok().and_then(|s| Performance::read(&s).ok())
}

fn ms(d: Duration) -> String {
    format!("{:.1} ms", d.as_secs_f64() * 1000.0)
}

pub fn run(report: &mut Report, messages: &mut MessagePump, plugin: &mut Plugin, request: Request) -> Result<()> {
    plugin.start_audio()?;
    let sent = Performance::read(&request.state)?;

    report.heading("Load the saved state");
    report.line(format!("setState returned after {}", ms(plugin.set_state(&request.state)?)));
    match messages.wait_until(APPLY_LIMIT, || performance(plugin).is_some_and(|p| p.data == sent.data)) {
        Some(took) => report.line(format!("The state read back {} later (identical performance data)", ms(took))),
        None => {
            let what = match performance(plugin) {
                Some(p) => format!("different performance data ({} bytes, sent {})", p.data.len(), sent.data.len()),
                None => "no performance at all".into(),
            };
            report.line(format!("After {} the state still reads back {what}; the plugin didn't take it.", ms(APPLY_LIMIT)));
            return Ok(());
        }
    }
    messages.wait(SETTLE);
    let routings = sent.routings();
    report.line(format!("Routings: {}", routings.len()));
    report.lines(routing_lines(plugin, &routings));
    let Some(index) = request.routing else {
        report.line("");
        report.line("Pick the routing to rewrite and run again: poke STATE.bin N [INTENSITY]");
        return Ok(());
    };
    let target = routings.get(index).ok_or_else(|| format!("there is no routing [{index}]"))?.clone();

    report.heading(&format!("Poke routing [{index}] to intensity {} while holding a note", request.intensity));
    let poked = sent.state_with_intensity(&target, request.intensity);
    std::fs::write(POKED_STATE, &poked)?;
    let audio = plugin.audio().expect("audio started above");
    let recording_start = audio.start_recording();
    audio.note(Note::On(NOTE));
    messages.wait(BEFORE);

    let (start, started) = (plugin.audio().unwrap().frames(), Instant::now());
    report.line(format!("setState returned after {}", ms(plugin.set_state(&poked)?)));
    let kept = |plugin: &Plugin| performance(plugin).and_then(|p| target.find_in(&p.routings()).map(|r| r.intensity));
    let applied_in = messages.wait_until(APPLY_LIMIT, || kept(plugin).is_some_and(|v| (v - request.intensity).abs() < 1e-4));
    let applied = plugin.audio().unwrap().frames();
    let wall = started.elapsed();
    match applied_in {
        Some(took) => report.line(format!("Kept: the routing reads {} after {}", request.intensity, ms(took))),
        None => report.line(format!("Not kept: after {} the routing reads {:?}", ms(APPLY_LIMIT), kept(plugin))),
    }
    let rendered = Duration::from_secs_f64((applied - start) as f64 / SAMPLE_RATE);
    if wall > Duration::from_millis(50) && rendered < wall / 2 {
        report.line(format!("Audio stalled: only {} rendered in {}", ms(rendered), ms(wall)));
    }

    messages.wait(AFTER);
    let audio = plugin.audio().unwrap();
    audio.note(Note::Off(NOTE));
    messages.wait(RELEASE);
    let samples = audio.take_recording();
    let channels = audio.channels.max(1);

    report.heading("Listening");
    let take = Take { samples: &samples, channels };
    listen(report, &take, start - recording_start, applied - recording_start);
    write_wav(WAV, &samples, channels)?;
    report.line(format!("Recording: {WAV}; the poked state: {POKED_STATE}"));
    Ok(())
}
