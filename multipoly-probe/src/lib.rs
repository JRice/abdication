//! The multi/poly probe's tools: the stand-in audio thread, the window that holds Korg's
//! editor for snapshots, the poke and layer tests and their reports. The hosting itself
//! (module, instance, saved state, library) is the shared `mphost` crate.

pub mod analysis;
pub mod audio;
pub mod editor;
pub mod layer;
pub mod messages;
pub mod plugin;
pub mod poke;
pub mod report;
pub mod snapshot;
pub mod state;

pub use mphost::{check, host, library, module, perf, strings, Result};

/// Quotes a CSV field when it needs it.
pub fn csv(field: impl AsRef<str>) -> String {
    let field = field.as_ref();
    if field.contains([',', '"', '\n']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field.to_string()
    }
}
