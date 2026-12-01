//! Snapshots of the plugin while you edit it in Korg's panel: both saved states and every
//! parameter value, written to disk and diffed against the previous one, plus a log of the
//! edits the panel reported to the host in between.

use crate::host::Edit;
use crate::perf::{routing_changes, Performance};
use crate::plugin::Plugin;
use crate::poke::routing_lines;
use crate::report::Report;
use crate::{csv, state, Result};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Receiver;
use std::time::Instant;
use vst3::Steinberg::Vst::ParamID;

struct Snapshot {
    component: Vec<u8>,
    controller: Vec<u8>,
    values: HashMap<ParamID, f64>,
}

pub struct Snapper {
    pub plugin: Plugin,
    report: Report,
    folder: PathBuf,
    titles: HashMap<ParamID, String>,
    order: Vec<ParamID>,
    previous: Option<Snapshot>,
    count: usize,
    edits: Receiver<(Instant, Edit)>,
    gestures: HashSet<ParamID>,
    pending: Vec<(ParamID, f64)>,
    started: Instant,
}

/// A state diff that looks inside the performance blob when both sides have one.
fn state_diff(old: &[u8], new: &[u8]) -> Vec<String> {
    let (Ok(a), Ok(b)) = (Performance::read(old), Performance::read(new)) else { return state::diff(old, new) };
    let indent = |lines: Vec<String>| lines.into_iter().map(|l| format!("  {l}"));
    let mut lines = vec!["routings:".to_string()];
    let routings = routing_changes(&a.routings(), &b.routings());
    lines.extend(indent(if routings.is_empty() { vec!["unchanged".into()] } else { routings }));
    lines.push("performance:".into());
    lines.extend(indent(if a.data == b.data { vec!["unchanged".into()] } else { state::diff_lines(&a.flatten(), &b.flatten()) }));
    lines.push("rest of the state:".into());
    lines.extend(indent(state::diff(&a.state_without_data(), &b.state_without_data())));
    lines
}

fn safe_label(label: &str) -> String {
    let cleaned: String = label.trim().chars().map(|c| if c.is_alphanumeric() || c == '-' { c } else { '_' }).collect();
    if cleaned.is_empty() { "snap".into() } else { cleaned.chars().take(40).collect() }
}

impl Snapper {
    pub fn new(plugin: Plugin, report: Report, folder: PathBuf, edits: Receiver<(Instant, Edit)>) -> Result<Self> {
        fs::create_dir_all(&folder)?;
        let params = plugin.parameters();
        Ok(Self {
            titles: params.iter().map(|p| (p.id, p.title.clone())).collect(),
            order: params.iter().map(|p| p.id).collect(),
            plugin,
            report,
            folder,
            previous: None,
            count: 0,
            edits,
            gestures: HashSet::new(),
            pending: Vec::new(),
            started: Instant::now(),
        })
    }

    pub fn report(&mut self) -> &mut Report {
        &mut self.report
    }

    fn title(&self, id: ParamID) -> String {
        self.titles.get(&id).cloned().unwrap_or_else(|| format!("param {id}"))
    }

    fn describe_value(&self, id: ParamID, value: f64) -> String {
        format!("{} = {} ({value:.4})", self.title(id), self.plugin.value_text(id, value))
    }

    /// Logs what the panel reported since last time, one line per finished gesture.
    pub fn drain_edits(&mut self) {
        while let Ok((at, edit)) = self.edits.try_recv() {
            let seconds = at.duration_since(self.started).as_secs_f64();
            match edit {
                Edit::Begin(id) => {
                    self.gestures.insert(id);
                }
                Edit::Perform(id, value) => {
                    self.pending.retain(|(p, _)| *p != id);
                    self.pending.push((id, value));
                }
                Edit::End(id) => {
                    self.gestures.remove(&id);
                }
                Edit::Restart(flags) => self.report.line(format!("  [{seconds:7.1} s] restartComponent(flags {flags:#x})")),
            }
            let (finished, open): (Vec<_>, Vec<_>) = self.pending.drain(..).partition(|(id, _)| !self.gestures.contains(id));
            self.pending = open;
            for (id, value) in finished {
                let line = format!("  [{seconds:7.1} s] edit: {} (id {id})", self.describe_value(id, value));
                self.report.line(line);
            }
        }
    }

    fn take(&self) -> Result<Snapshot> {
        Ok(Snapshot {
            component: self.plugin.component_state()?,
            controller: if self.plugin.separate_controller { self.plugin.controller_state().unwrap_or_default() } else { Vec::new() },
            values: self.order.iter().map(|&id| (id, self.plugin.value(id))).collect(),
        })
    }

    fn save(&self, snapshot: &Snapshot, folder: &Path) -> Result<()> {
        fs::create_dir_all(folder)?;
        for (name, bytes) in [("component", &snapshot.component), ("controller", &snapshot.controller)] {
            if bytes.is_empty() {
                continue;
            }
            fs::write(folder.join(format!("{name}.bin")), bytes)?;
            if let Some(decoded) = state::decode(bytes) {
                fs::write(folder.join(format!("{name}.{}", decoded.extension)), &decoded.text)?;
            }
        }
        let mut table = String::from("id,title,normalized,text\n");
        for &id in &self.order {
            let value = snapshot.values[&id];
            table += &format!("{id},{},{value:.6},{}\n", csv(self.title(id)), csv(self.plugin.value_text(id, value)));
        }
        fs::write(folder.join("params.csv"), table)?;
        Ok(())
    }

    /// Console commands (lines starting with ':'), which act on the plugin and then snapshot.
    pub fn command(&mut self, line: &str) -> Result<()> {
        let words: Vec<&str> = line.trim().trim_start_matches(':').split_whitespace().collect();
        match words.as_slice() {
            ["routings"] => {
                let routings = Performance::read(&self.plugin.component_state()?)?.routings();
                let lines = routing_lines(&self.plugin, &routings);
                self.report.heading(&format!("Routings ({})", routings.len()));
                self.report.lines(lines);
            }
            ["poke", index, intensity] => {
                let (index, intensity): (usize, f32) = (index.parse()?, intensity.parse()?);
                let perf = Performance::read(&self.plugin.component_state()?)?;
                let routing = perf.routings().get(index).cloned().ok_or_else(|| format!("there is no routing [{index}]; see :routings"))?;
                let took = self.plugin.set_state(&perf.state_with_intensity(&routing, intensity))?;
                self.report.line(format!("Poked routing [{index}] to {intensity}: setState took {:.1} ms", took.as_secs_f64() * 1000.0));
                self.snap(&format!("poke-{index}-{intensity}"))?;
            }
            ["load", path @ ..] if !path.is_empty() => {
                let took = self.plugin.set_state(&fs::read(path.join(" "))?)?;
                self.report.line(format!("Loaded {}: setState took {:.1} ms", path.join(" "), took.as_secs_f64() * 1000.0));
                self.snap("load")?;
            }
            _ => self.report.line("Commands: :routings   :poke N INTENSITY   :load FILE"),
        }
        Ok(())
    }

    /// Takes, saves and reports a snapshot, diffed against the previous one.
    pub fn snap(&mut self, label: &str) -> Result<()> {
        self.drain_edits();
        let snapshot = self.take()?;
        let name = format!("{:02}-{}", self.count, safe_label(label));
        self.count += 1;
        let folder = self.folder.join(&name);
        self.save(&snapshot, &folder)?;
        self.report.heading(&format!("Snapshot {name}  ({})", folder.display()));

        match self.previous.take() {
            None => {
                self.report.line("Component state:");
                self.report.lines(state::describe(&snapshot.component).iter().map(|l| format!("  {l}")));
            }
            Some(previous) => {
                let changed: Vec<String> = self
                    .order
                    .iter()
                    .filter(|id| (previous.values[id] - snapshot.values[id]).abs() > 1e-9)
                    .map(|&id| {
                        let (was, now) = (previous.values[&id], snapshot.values[&id]);
                        format!("  {}: {} → {}", self.title(id), self.plugin.value_text(id, was), self.plugin.value_text(id, now))
                    })
                    .collect();
                self.report.line(format!("Parameters changed: {}", changed.len()));
                self.report.lines(changed);
                self.report.line("Component state:");
                self.report.lines(state_diff(&previous.component, &snapshot.component).iter().map(|l| format!("  {l}")));
                if !snapshot.controller.is_empty() {
                    self.report.line("Controller state:");
                    self.report.lines(state::diff(&previous.controller, &snapshot.controller).iter().map(|l| format!("  {l}")));
                }
            }
        }
        self.previous = Some(snapshot);
        Ok(())
    }
}
