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

    pub fn apply_to(&self, enabled: &mut bool, graph_enabled: &mut bool) {
        *enabled = self.enabled;
        *graph_enabled = self.graph_enabled;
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
}
