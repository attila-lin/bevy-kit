//! Headless demo: install shared diagnostics from an env var, then exit.
//!
//!   BEVY_KIT_DIAGNOSTICS=off cargo run -p bevy_kit_debug --example debug_install
//!
//! Unset, empty, or any value other than trimmed `off` / `0` / `false` enables
//! the plugins.
use bevy::diagnostic::{EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;
use bevy_kit_debug::{DebugInputGate, HiddenFpsOverlay, KitDiagnosticsPlugin, input_unblocked};

fn main() {
    let plugin = KitDiagnosticsPlugin::from_env("BEVY_KIT_DIAGNOSTICS");
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_plugins(plugin)
        .insert_resource(DebugInputGate::default())
        .add_systems(Update, report.run_if(input_unblocked));

    let overlay = HiddenFpsOverlay::hidden();
    println!(
        "frame_time={} entity_count={} fps_hidden={} input_blocked={}",
        app.is_plugin_added::<FrameTimeDiagnosticsPlugin>(),
        app.is_plugin_added::<EntityCountDiagnosticsPlugin>(),
        !overlay.enabled && !overlay.graph_enabled,
        app.world().resource::<DebugInputGate>().blocked
    );
    app.update();
}

fn report() {}
