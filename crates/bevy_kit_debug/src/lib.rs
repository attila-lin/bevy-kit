//! Shared Bevy 0.20.1 debug helpers: diagnostics env, plugin install, input gate.
//!
//! This crate is the single implementation for those helpers. Consumers should
//! depend on it and pin a git revision. A fix here does not reach a product
//! until that product bumps its pin and ships the upgrade.
//!
//! Frame/entity diagnostics are not gated on `debug_assertions`. They are
//! skipped only when the project env value is a disable token, including in
//! release. FPS overlay is not installed here; consumers should keep
//! `FpsOverlayPlugin` behind `#[cfg(debug_assertions)]`. Inspector, schedule
//! dump, and chrome trace stay optional consumer features.
//!
//! The crate does not depend on `bevy-inspector-egui`, `bevy_egui`, or
//! `bevy_mod_debugdump`. Those versions are documented for consumers that
//! already use them; they are not pulled in here.

mod diagnostics;
mod fps_overlay;
mod input_gate;

pub use diagnostics::{KitDiagnosticsPlugin, diagnostics_disabled};
pub use fps_overlay::HiddenFpsOverlay;
pub use input_gate::{DebugInputGate, input_allowed, input_unblocked};
