use bevy::diagnostic::{EntityCountDiagnosticsPlugin, FrameTimeDiagnosticsPlugin};
use bevy::prelude::*;

/// True when a `*_DIAGNOSTICS` env value should skip shared diagnostics plugins.
///
/// Shared contract (from ride-ready `debug_tools::diagnostics_disabled`):
/// trimmed `off`, `0`, or `false` disable diagnostics. Unset, empty, and any
/// other value leave them enabled.
///
/// cyber-xiuxian-factory currently compares the raw value to `"off"` only, and
/// still installs `FrameTimeDiagnosticsPlugin` / `EntityCountDiagnosticsPlugin`
/// when that env is off (it only stops a project-specific JSON sampler).
/// Migrating to this helper also treats `0` and `false` as off, and
/// [`KitDiagnosticsPlugin`] does not add the plugins when disabled.
pub fn diagnostics_disabled(value: Option<&str>) -> bool {
    matches!(value.map(str::trim), Some("off" | "0" | "false"))
}

/// Adds Bevy frame-time and entity-count diagnostics when enabled.
///
/// Construct with [`KitDiagnosticsPlugin::from_env`] in a product binary, or
/// [`KitDiagnosticsPlugin::enabled`] in tests that must not touch process env.
///
/// This plugin has no `debug_assertions` gate. `from_env` adds the plugins in
/// debug and release whenever the env value is unset or not a disable token
/// (`off` / `0` / `false`). Release does not turn them off automatically.
/// To keep them out of a release binary, the consumer must not add the plugin
/// in release, call [`KitDiagnosticsPlugin::enabled`] with `false`, or set the
/// env to a disable token at runtime.
pub struct KitDiagnosticsPlugin {
    enabled: bool,
}

impl KitDiagnosticsPlugin {
    pub fn from_env(env_var: &'static str) -> Self {
        Self {
            enabled: !diagnostics_disabled(std::env::var(env_var).ok().as_deref()),
        }
    }

    pub fn enabled(enabled: bool) -> Self {
        Self { enabled }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

impl Plugin for KitDiagnosticsPlugin {
    fn build(&self, app: &mut App) {
        if !self.enabled {
            return;
        }
        if !app.is_plugin_added::<FrameTimeDiagnosticsPlugin>() {
            app.add_plugins(FrameTimeDiagnosticsPlugin::default());
        }
        if !app.is_plugin_added::<EntityCountDiagnosticsPlugin>() {
            app.add_plugins(EntityCountDiagnosticsPlugin::default());
        }
        add_render_diagnostics(app);
    }
}

#[cfg(feature = "render-diagnostics")]
fn add_render_diagnostics(app: &mut App) {
    use bevy::render::diagnostic::RenderDiagnosticsPlugin;
    if !app.is_plugin_added::<RenderDiagnosticsPlugin>() {
        app.add_plugins(RenderDiagnosticsPlugin);
    }
}

#[cfg(not(feature = "render-diagnostics"))]
fn add_render_diagnostics(_app: &mut App) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_env_off_values() {
        assert!(diagnostics_disabled(Some("off")));
        assert!(diagnostics_disabled(Some("0")));
        assert!(diagnostics_disabled(Some("false")));
        assert!(diagnostics_disabled(Some(" off ")));
        assert!(!diagnostics_disabled(Some("on")));
        assert!(!diagnostics_disabled(Some("")));
        assert!(!diagnostics_disabled(None));
        assert!(!diagnostics_disabled(Some("OFF")));
    }

    #[test]
    fn enabled_plugin_adds_frame_and_entity_diagnostics() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(KitDiagnosticsPlugin::enabled(true));
        assert!(app.is_plugin_added::<FrameTimeDiagnosticsPlugin>());
        assert!(app.is_plugin_added::<EntityCountDiagnosticsPlugin>());
        assert!(KitDiagnosticsPlugin::enabled(true).is_enabled());
    }

    #[test]
    fn disabled_plugin_adds_neither_diagnostic() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(KitDiagnosticsPlugin::enabled(false));
        assert!(!app.is_plugin_added::<FrameTimeDiagnosticsPlugin>());
        assert!(!app.is_plugin_added::<EntityCountDiagnosticsPlugin>());
        assert!(!KitDiagnosticsPlugin::enabled(false).is_enabled());
    }

    #[test]
    fn does_not_readd_existing_frame_time_plugin() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(FrameTimeDiagnosticsPlugin::default())
            .add_plugins(KitDiagnosticsPlugin::enabled(true));
        assert!(app.is_plugin_added::<FrameTimeDiagnosticsPlugin>());
        assert!(app.is_plugin_added::<EntityCountDiagnosticsPlugin>());
    }

    #[cfg(feature = "render-diagnostics")]
    #[test]
    fn enabled_plugin_adds_render_diagnostics() {
        use bevy::render::diagnostic::RenderDiagnosticsPlugin;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(KitDiagnosticsPlugin::enabled(true));
        assert!(app.is_plugin_added::<RenderDiagnosticsPlugin>());
    }

    #[cfg(feature = "render-diagnostics")]
    #[test]
    fn disabled_plugin_does_not_add_render_diagnostics() {
        use bevy::render::diagnostic::RenderDiagnosticsPlugin;
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_plugins(KitDiagnosticsPlugin::enabled(false));
        assert!(!app.is_plugin_added::<RenderDiagnosticsPlugin>());
    }
}
