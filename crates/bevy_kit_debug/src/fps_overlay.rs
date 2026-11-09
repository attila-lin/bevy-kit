//! Shared FPS overlay *state* contract.
//!
//! Both known consumers install official `FpsOverlayPlugin` only under
//! `debug_assertions`, starting hidden. The plugin type lives in
//! `bevy_dev_tools`; this crate does not depend on that feature (it pulls UI
//! and would inflate default test builds). Consumers keep the plugin install
//! local and use [`HiddenFpsOverlay`] so start-hidden and toggle-sync stay one
//! implementation.

/// Starts hidden. A toggle flips visibility and keeps the frame-time graph
/// in sync with the overlay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HiddenFpsOverlay {
    pub enabled: bool,
    pub graph_enabled: bool,
}

impl Default for HiddenFpsOverlay {
    fn default() -> Self {
        Self::hidden()
    }
}

impl HiddenFpsOverlay {
    pub fn hidden() -> Self {
        Self {
            enabled: false,
            graph_enabled: false,
        }
    }

    pub fn toggle(&mut self) {
        self.enabled = !self.enabled;
        self.graph_enabled = self.enabled;
    }

    /// Writes both flags into two independent `&mut bool`s.
    ///
    /// Prefer [`Self::flags`] when assigning into nested fields of one config
    /// (for example `FpsOverlayConfig.enabled` and
    /// `FpsOverlayConfig.frame_time_graph_config.enabled`): Rust rejects
    /// simultaneous mutable borrows of those fields through [`Self::apply_to`].
    pub fn apply_to(&self, enabled: &mut bool, graph_enabled: &mut bool) {
        *enabled = self.enabled;
        *graph_enabled = self.graph_enabled;
    }

    /// `(enabled, graph_enabled)` for assignment into nested fields of one
    /// config (avoids the disjoint mutable borrows that block
    /// [`Self::apply_to`]).
    pub const fn flags(self) -> (bool, bool) {
        (self.enabled, self.graph_enabled)
    }

    /// Applies both flags through independent setters (also avoids disjoint
    /// borrows of one nested config).
    pub fn apply_via(&self, mut set_enabled: impl FnMut(bool), mut set_graph: impl FnMut(bool)) {
        set_enabled(self.enabled);
        set_graph(self.graph_enabled);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_hidden_with_graph_off() {
        let overlay = HiddenFpsOverlay::hidden();
        assert!(!overlay.enabled);
        assert!(!overlay.graph_enabled);
    }

    #[test]
    fn toggle_keeps_graph_in_sync() {
        let mut overlay = HiddenFpsOverlay::hidden();
        overlay.toggle();
        assert!(overlay.enabled);
        assert!(overlay.graph_enabled);
        overlay.toggle();
        assert!(!overlay.enabled);
        assert!(!overlay.graph_enabled);
    }

    #[test]
    fn apply_to_writes_both_flags() {
        let overlay = HiddenFpsOverlay {
            enabled: true,
            graph_enabled: true,
        };
        let mut enabled = false;
        let mut graph = false;
        overlay.apply_to(&mut enabled, &mut graph);
        assert!(enabled);
        assert!(graph);
    }

    #[test]
    fn flags_returns_enabled_and_graph() {
        let overlay = HiddenFpsOverlay {
            enabled: true,
            graph_enabled: false,
        };
        assert_eq!(overlay.flags(), (true, false));

        // Mimic consumer assignment into nested fields of one config value.
        struct Nested {
            enabled: bool,
        }
        struct Config {
            enabled: bool,
            frame_time_graph_config: Nested,
        }
        let mut config = Config {
            enabled: false,
            frame_time_graph_config: Nested { enabled: true },
        };
        let (enabled, graph) = overlay.flags();
        config.enabled = enabled;
        config.frame_time_graph_config.enabled = graph;
        assert!(config.enabled);
        assert!(!config.frame_time_graph_config.enabled);
    }

    #[test]
    fn apply_via_writes_through_setters() {
        let overlay = HiddenFpsOverlay {
            enabled: true,
            graph_enabled: true,
        };
        let mut enabled = false;
        let mut graph = false;
        overlay.apply_via(|v| enabled = v, |v| graph = v);
        assert!(enabled);
        assert!(graph);
    }
}
