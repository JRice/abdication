//! The layer-patch test: put a Program from Korg's library into Layer A of a saved state,
//! load it, and check the plugin took it (its saved state names the Program) and plays it
//! (a note before and a note after, compared).

use crate::analysis::{db, frames, write_wav, Take};
use crate::audio::Note;
use crate::library::{self, Entry};
use crate::messages::MessagePump;
use crate::perf::Performance;
use crate::plugin::Plugin;
use crate::report::Report;
use crate::Result;
use std::time::Duration;

const LAYER_A: usize = 0;
const NOTE: i16 = 48; // C3
const APPLY_LIMIT: Duration = Duration::from_secs(5);
const HELD: Duration = Duration::from_millis(1000);
const RELEASED: Duration = Duration::from_millis(700);
const WAV: &str = "layer.wav";
const LIST: &str = "multipoly-programs.txt";

fn performance(plugin: &Plugin) -> Option<Performance> {
    plugin.component_state().ok().and_then(|s| Performance::read(&s).ok())
}

fn ms(d: Duration) -> String {
    format!("{:.1} ms", d.as_secs_f64() * 1000.0)
}

/// Writes every Program's name to LIST, one per line.
fn list(report: &mut Report, programs: &[Entry]) -> Result<()> {
    let names: Vec<&str> = programs.iter().map(|p| p.name.trim()).collect();
    std::fs::write(LIST, names.join("\n"))?;
    report.line(format!("{} Programs; their names are in {LIST}.", programs.len()));
    report.line("Run again with one: layer STATE.bin \"Program name\"");
    Ok(())
}

/// Plays one note and answers where in the recording it started and ended.
fn play(messages: &mut MessagePump, plugin: &Plugin) -> (u64, u64) {
    let audio = plugin.audio().expect("audio is running");
    let start = audio.frames();
    audio.note(Note::On(NOTE));
    messages.wait(HELD);
    let end = audio.frames();
    audio.note(Note::Off(NOTE));
    messages.wait(RELEASED);
    (start, end)
}

fn describe_note(report: &mut Report, label: &str, take: &Take, (start, end): (u64, u64)) -> (f32, f32) {
    let held = take.windows(start + frames(Duration::from_millis(200)), end);
    let (level, brightness) = (take.median_of(held.clone(), Take::peak), take.median_of(held, Take::brightness));
    report.line(format!("{label}: level {:.1} dBFS, brightness {brightness:.4}", db(level)));
    (level, brightness)
}

pub fn run(report: &mut Report, messages: &mut MessagePump, plugin: &mut Plugin, state: &[u8], wanted: Option<&str>) -> Result<()> {
    let folder = library::default_folder();
    report.heading("Library");
    report.line(format!("Folder: {}", folder.display()));
    let programs = library::scan(&folder, "Program")?;
    let Some(wanted) = wanted else { return list(report, &programs) };
    let program = programs
        .iter()
        .find(|p| p.name.trim().eq_ignore_ascii_case(wanted.trim()))
        .ok_or_else(|| format!("no Program named \"{wanted}\" ({} in the library; see {LIST} after a run without a name)", programs.len()))?;
    report.line(format!("Program: \"{}\" ({})", program.name.trim(), program.path.display()));

    plugin.start_audio()?;
    report.heading("Load the saved state");
    let sent = Performance::read(state)?;
    plugin.set_state(state)?;
    let took = messages.wait_until(APPLY_LIMIT, || performance(plugin).is_some_and(|p| p.data == sent.data));
    report.line(match took {
        Some(t) => format!("Applied after {}; Layer A holds \"{}\"", ms(t), sent.layer_program_name(LAYER_A).unwrap_or_default().trim()),
        None => "The state never read back; the plugin didn't take it.".into(),
    });
    if took.is_none() {
        return Ok(());
    }

    report.heading("Swap Layer A's Program");
    let recording_start = plugin.audio().unwrap().start_recording();
    let before = play(messages, plugin);
    let swapped = sent.state_with_layer_program(LAYER_A, &program.data()?, &program.uuid)?;
    report.line(format!("setState returned after {}", ms(plugin.set_state(&swapped)?)));
    let name = program.name.clone();
    match messages.wait_until(APPLY_LIMIT, || performance(plugin).and_then(|p| p.layer_program_name(LAYER_A)).is_some_and(|n| n == name)) {
        Some(t) => report.line(format!("Taken: Layer A reads \"{}\" after {}", name.trim(), ms(t))),
        None => report.line(format!("Not taken: Layer A reads {:?}", performance(plugin).and_then(|p| p.layer_program_name(LAYER_A)))),
    }
    if let Some(now) = performance(plugin) {
        let ours = program.data()?.len();
        let theirs = now.layer_program(LAYER_A).map_or(0, |p| p.len());
        report.line(format!("Program as sent: {ours} bytes; as the plugin re-saved it: {theirs} bytes ({} routings in the Performance)", now.routings().len()));
        report.line(format!("Layer B still holds \"{}\"", now.layer_program_name(1).unwrap_or_default().trim()));
    }
    messages.wait(Duration::from_millis(300));
    let after = play(messages, plugin);
    let audio = plugin.audio().unwrap();
    let samples = audio.take_recording();
    let channels = audio.channels.max(1);

    report.heading("Listening");
    let take = Take { samples: &samples, channels };
    let offset = |(a, b): (u64, u64)| (a - recording_start, b - recording_start);
    let (l1, b1) = describe_note(report, "Note before", &take, offset(before));
    let (l2, b2) = describe_note(report, "Note after", &take, offset(after));
    let changed = (db(l2) - db(l1)).abs() > 1.0 || (db(b2) - db(b1)).abs() > 1.0;
    report.line(if db(l2) < -70.0 {
        "The note after the swap is silent.".to_string()
    } else if changed {
        "The sound changed with the swap.".to_string()
    } else {
        "The two notes measure alike; listen to the recording to be sure.".to_string()
    });
    write_wav(WAV, &samples, channels)?;
    std::fs::write("layer-state.bin", &swapped)?;
    report.line(format!("Recording: {WAV} (a note, the swap, a note); the state sent: layer-state.bin"));
    Ok(())
}
