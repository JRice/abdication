//! Legion as a standalone app, for trying the panel without a host.
//! `cargo run --release --features standalone --bin legion-standalone`
//! With LEGION_PREVIEW set, the panel runs on stand-in values when multi/poly native isn't there.
fn main() {
    nih_plug::nih_export_standalone::<legion::Legion>();
}
