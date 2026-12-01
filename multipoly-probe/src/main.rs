//! multi/poly probe: answers what a custom panel around KORG multi/poly native could reach,
//! before any of that panel is built.
//!
//! 1. Which parameters does the plugin expose to a host, how are they named and grouped,
//!    and which are automatable? (Korg's manual says mod routings aren't.)
//! 2. What does its saved state look like, and does it unwrap to something readable?
//! 3. When you change one thing in Korg's own panel (a routing, an oscillator type), which
//!    parameters and which part of the saved state change?
//! 4. Can a shell write routings: does the plugin accept a state with a routing's intensity
//!    rewritten, and does loading it cut a held note?
//!
//! Usage (from this folder):
//!   cargo run --release -- params
//!       writes multipoly-params-report.txt, multipoly-params.csv, init-component.bin (+ decoded)
//!   cargo run --release -- snap
//!       opens Korg's editor with audio running; type a label + Enter after each change to
//!       snapshot it; :routings, :poke N INTENSITY and :load FILE act on the plugin; q quits.
//!       Writes multipoly-snap-report.txt and snaps\<time>\NN-label\...
//!   cargo run --release -- poke STATE.bin [ROUTING [INTENSITY]]
//!       loads a saved component.bin and lists its routings; with ROUTING, rewrites that one to
//!       INTENSITY (default 50) while a note is held, and reports whether it stuck and whether
//!       the sound dropped. Writes multipoly-poke-report.txt, poke.wav, poke-state.bin.
//!   cargo run --release -- layer STATE.bin ["Program name"]
//!       without a name, lists the library's Programs (layer patches) to multipoly-programs.txt;
//!       with one, puts it into Layer A of STATE.bin, loads it between two notes and reports
//!       whether it took. Writes multipoly-layer-report.txt, layer.wav, layer-state.bin.
//! Add `--plugin "path\to\multipoly native.vst3"` if it isn't found in the VST3 folders.

use multipoly_probe::host::Edit;
use multipoly_probe::messages::MessagePump;
use multipoly_probe::module::{find_multipoly, Module};
use multipoly_probe::plugin::{Param, Plugin, Unit};
use multipoly_probe::report::Report;
use multipoly_probe::snapshot::Snapper;
use multipoly_probe::{csv, editor, layer, poke, state, Result};
use std::collections::BTreeMap;
use vst3::Steinberg::Vst::ParameterInfo_::ParameterFlags_::{kIsHidden, kIsList, kIsReadOnly};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const PARAMS_REPORT: &str = "multipoly-params-report.txt";
const PARAMS_CSV: &str = "multipoly-params.csv";
const SNAP_REPORT: &str = "multipoly-snap-report.txt";
const POKE_REPORT: &str = "multipoly-poke-report.txt";
const LAYER_REPORT: &str = "multipoly-layer-report.txt";

/// Words worth counting in parameter titles, to see how much of the modulation is exposed.
const KEYWORDS: [&str; 18] = [
    "Layer", "Osc", "Filter", "Amp", "EG", "Env", "LFO", "Mod", "Knob", "Intensity", "Amount", "Processor", "Kaoss", "Motion",
    "Arp", "FX", "Effect", "Perf",
];

fn main() {
    if let Err(e) = run() {
        eprintln!("\nError: {e}");
        std::process::exit(1);
    }
}

/// The command line: a command, its positional arguments, and `--plugin PATH` anywhere.
struct Args {
    command: String,
    positional: Vec<String>,
    plugin: Option<PathBuf>,
}

impl Args {
    fn parse() -> Self {
        let (mut positional, mut plugin) = (Vec::new(), None);
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--plugin" => plugin = args.next().map(PathBuf::from),
                _ => positional.push(arg),
            }
        }
        let command = if positional.is_empty() { "params".to_string() } else { positional.remove(0) };
        Self { command, positional, plugin }
    }

    fn bundle(&self) -> Result<PathBuf> {
        self.plugin.clone().or_else(find_multipoly).ok_or_else(|| "couldn't find multi/poly native in the VST3 folders; pass --plugin PATH".into())
    }

    /// Positional argument `index`, parsed, or `default` when it's absent.
    fn number<T: std::str::FromStr>(&self, index: usize, default: T) -> Result<T> {
        match self.positional.get(index) {
            Some(text) => text.parse().map_err(|_| format!("\"{text}\" isn't a number").into()),
            None => Ok(default),
        }
    }
}

fn run() -> Result<()> {
    let args = Args::parse();
    let bundle = args.bundle()?;
    match args.command.as_str() {
        "params" => params(&bundle),
        "snap" => snap(&bundle),
        "poke" => {
            let file = args.positional.first().ok_or("poke needs a saved state: poke STATE.bin [ROUTING] [INTENSITY]")?;
            let routing = args.positional.get(1).map(|_| args.number(1, 0)).transpose()?;
            let request = poke::Request { state: std::fs::read(file)?, routing, intensity: args.number(2, 50.0)? };
            let mut report = Report::create(POKE_REPORT)?;
            let mut messages = MessagePump::new()?;
            let (edits, _ignored) = mpsc::channel();
            let mut plugin = open(&mut report, &bundle, edits)?;
            report.line(format!("State file: {file}"));
            poke::run(&mut report, &mut messages, &mut plugin, request)?;
            report.line("");
            report.line(format!("Done. Send back {POKE_REPORT} (and have a listen to poke.wav)."));
            Ok(())
        }
        "layer" => {
            let file = args.positional.first().ok_or("layer needs a saved state: layer STATE.bin [\"Program name\"]")?;
            let state = std::fs::read(file)?;
            let mut report = Report::create(LAYER_REPORT)?;
            let mut messages = MessagePump::new()?;
            let (edits, _ignored) = mpsc::channel();
            let mut plugin = open(&mut report, &bundle, edits)?;
            report.line(format!("State file: {file}"));
            let wanted = args.positional.get(1).map(String::as_str);
            layer::run(&mut report, &mut messages, &mut plugin, &state, wanted)?;
            report.line("");
            report.line(format!("Done. Send back {LAYER_REPORT}."));
            Ok(())
        }
        other => Err(format!("unknown command \"{other}\" (use params, snap, poke or layer)").into()),
    }
}

/// Loads the module, opens one instance, and reports how it went.
fn open(report: &mut Report, bundle: &Path, edits: mpsc::Sender<(Instant, Edit)>) -> Result<Plugin> {
    report.line(format!("multipoly-probe {}  ({})", env!("CARGO_PKG_VERSION"), std::env::consts::OS));
    report.heading("Module");
    report.line(format!("Bundle: {}", bundle.display()));
    let module = Module::load(bundle)?;
    report.line(format!("Binary: {}", module.binary.display()));
    report.line(format!("Vendor: {}", module.vendor()));
    for class in module.classes() {
        report.line(format!("  class {}", class.describe()));
    }

    report.heading("Instance");
    let plugin = Plugin::open(module, edits)?;
    report.line(format!("Opened \"{}\"", plugin.class_name));
    let shape = if plugin.separate_controller { "separate component and controller (connected)" } else { "single object (component is its own controller)" };
    report.line(format!("Shape: {shape}"));
    if plugin.warnings.is_empty() {
        report.line("Setup calls: all OK");
    }
    for warning in &plugin.warnings {
        report.line(format!("Warning: {warning}"));
    }
    Ok(plugin)
}

fn params(bundle: &Path) -> Result<()> {
    let mut report = Report::create(PARAMS_REPORT)?;
    let (edits, _ignored) = mpsc::channel();
    let plugin = open(&mut report, bundle, edits)?;

    let units = plugin.units();
    let params = plugin.parameters();
    report_units(&mut report, &units, &params);
    report_summary(&mut report, &params);
    report_keywords(&mut report, &params);
    write_params_csv(&plugin, &params)?;
    report.line(format!("\nEvery parameter, with its text at 0, ½, 1 and now: {PARAMS_CSV}"));

    report.heading("Saved state (init)");
    for (name, bytes) in [("component", plugin.component_state()), ("controller", plugin.controller_state())] {
        match bytes {
            Ok(bytes) if !bytes.is_empty() => {
                let file = format!("init-{name}.bin");
                std::fs::write(&file, &bytes)?;
                report.line(format!("{name} → {file}"));
                report.lines(state::describe(&bytes).iter().map(|l| format!("  {l}")));
                if let Some(decoded) = state::decode(&bytes) {
                    let text_file = format!("init-{name}.{}", decoded.extension);
                    std::fs::write(&text_file, &decoded.text)?;
                    report.line(format!("  decoded → {text_file}"));
                }
            }
            Ok(_) => report.line(format!("{name}: empty")),
            Err(e) => report.line(format!("{name}: {e}")),
        }
    }

    report.line("");
    report.line(format!("Done. Send back {PARAMS_REPORT} and {PARAMS_CSV}; next, run `snap`."));
    Ok(())
}

/// The unit tree with how many parameters sit in each unit.
fn report_units(report: &mut Report, units: &[Unit], params: &[Param]) {
    report.heading(&format!("Units ({})", units.len()));
    let mut per_unit: BTreeMap<i32, usize> = BTreeMap::new();
    params.iter().for_each(|p| *per_unit.entry(p.unit).or_default() += 1);
    fn walk(report: &mut Report, units: &[Unit], per_unit: &BTreeMap<i32, usize>, parent: i32, depth: usize) {
        for unit in units.iter().filter(|u| u.parent == parent && u.id != parent) {
            let count = per_unit.get(&unit.id).copied().unwrap_or(0);
            report.line(format!("{}{} (unit {}): {count} params", "  ".repeat(depth), unit.name, unit.id));
            walk(report, units, per_unit, unit.id, depth + 1);
        }
    }
    let root = units.iter().find(|u| u.parent == -1 || u.id == 0).map_or(0, |u| u.id);
    report.line(format!("root (unit {root}): {} params", per_unit.get(&root).copied().unwrap_or(0)));
    walk(report, units, &per_unit, root, 1);
}

fn report_summary(report: &mut Report, params: &[Param]) {
    report.heading(&format!("Parameters ({})", params.len()));
    let count = |pred: &dyn Fn(&Param) -> bool| params.iter().filter(|p| pred(p)).count();
    report.line(format!("automatable:  {}", count(&|p| p.automatable())));
    report.line(format!("read-only:    {}", count(&|p| p.has(kIsReadOnly))));
    report.line(format!("hidden:       {}", count(&|p| p.has(kIsHidden))));
    report.line(format!("lists:        {}", count(&|p| p.has(kIsList))));
    report.line(format!("stepped:      {}", count(&|p| p.steps > 0)));
    report.line(format!("continuous:   {}", count(&|p| p.steps == 0)));
    report.line("First 40:");
    for p in params.iter().take(40) {
        report.line(format!("  [{:>4}] id {:>10}  {}  ({})", p.index, p.id, p.title, p.flag_names()));
    }
}

fn report_keywords(report: &mut Report, params: &[Param]) {
    report.heading("Title keywords");
    for keyword in KEYWORDS {
        let matching: Vec<&Param> = params
            .iter()
            .filter(|p| p.title.split(|c: char| !c.is_alphanumeric()).any(|w| w.eq_ignore_ascii_case(keyword)))
            .collect();
        if matching.is_empty() {
            report.line(format!("{keyword:<10} 0"));
            continue;
        }
        let examples: Vec<&str> = matching.iter().take(4).map(|p| p.title.as_str()).collect();
        report.line(format!("{keyword:<10} {:>4}  e.g. {}", matching.len(), examples.join(" | ")));
    }
}

fn write_params_csv(plugin: &Plugin, params: &[Param]) -> Result<()> {
    let mut table = String::from("index,id,title,short_title,units,steps,default,unit,flags,at_0,at_half,at_1,now\n");
    for p in params {
        let text = |v: f64| csv(plugin.value_text(p.id, v));
        let now = plugin.value(p.id);
        table += &format!(
            "{},{},{},{},{},{},{:.6},{},{},{},{},{},{}\n",
            p.index,
            p.id,
            csv(&p.title),
            csv(&p.short_title),
            csv(&p.units),
            p.steps,
            p.default,
            p.unit,
            csv(p.flag_names()),
            text(0.0),
            text(0.5),
            text(1.0),
            text(now),
        );
    }
    std::fs::write(PARAMS_CSV, table)?;
    Ok(())
}

fn snap(bundle: &Path) -> Result<()> {
    let mut report = Report::create(SNAP_REPORT)?;
    let (edits, recorded) = mpsc::channel();
    let mut plugin = open(&mut report, bundle, edits)?;
    let outputs = plugin.audio_layout().outputs.clone();
    plugin.start_audio()?;
    report.line(format!("Audio running: {} output bus(es) {outputs:?} channels, no device (rendered and dropped)", outputs.len()));
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs();
    let folder = PathBuf::from("snaps").join(stamp.to_string());
    report.heading("Snapshots");
    report.line("Korg's editor opens in a window. Change ONE thing there (add a mod routing, change its");
    report.line("intensity, switch an oscillator type…), then type a short label here and press Enter.");
    report.line("Edits the panel reports to the host are logged as you make them. q + Enter quits.");
    report.line(":routings lists the routings in the current state; :poke N INTENSITY rewrites one and reloads;");
    report.line(":load FILE loads a saved component.bin.");
    editor::run(Snapper::new(plugin, report, folder, recorded)?)
}
