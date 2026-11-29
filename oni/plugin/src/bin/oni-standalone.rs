//! Oni as a standalone app, for trying the panel without a host.
//! `cargo run --release --features standalone --bin oni-standalone`
fn main() {
    nih_plug::nih_export_standalone::<oni::Oni>();
}
