//! Hosting KORG multi/poly native, shared by multipoly-probe and Legion: finding and loading
//! its VST3 module, the host-side COM objects it needs, an instance of it (component and
//! controller), its audio side, what's inside its saved state, and its sound library.

pub mod engine;
pub mod host;
pub mod instance;
pub mod library;
pub mod module;
pub mod perf;
pub mod strings;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// Turns a VST3 result code into an error naming the call that failed.
pub fn check(result: vst3::Steinberg::tresult, what: &str) -> Result<()> {
    if result == vst3::Steinberg::kResultOk {
        Ok(())
    } else {
        Err(format!("{what} failed (result {result:#x})").into())
    }
}
