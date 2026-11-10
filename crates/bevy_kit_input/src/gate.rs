//! Release gate: after a transition, drop edges until every observed button
//! is up.

use bevy::prelude::*;

/// Swallows presses after a transition until the held buttons are released.
///
/// The gate snapshots its armed state *before* it observes a release. Bevy
/// can report a just-pressed edge and an empty held set in the same frame
/// when a tap starts and ends inside one frame. That frame is still gated, so
/// the tap cannot leak into the next screen (relic-seeker #22). Only a later,
/// fresh press passes.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ReleaseGate {
    armed: bool,
    gated_this_frame: bool,
}

impl ReleaseGate {
    /// Arm the gate. Call this when a modal closes, a screen returns, or a
    /// blocking state ends. Edges are dropped from this point in the current
    /// frame as well.
    pub fn arm(&mut self) {
        self.armed = true;
        self.gated_this_frame = true;
    }

    /// Whether the gate is still waiting for a release.
    pub fn is_armed(&self) -> bool {
        self.armed
    }

    /// Whether edges must be dropped this frame (result of the last
    /// [`Self::observe`], or `true` after [`Self::arm`]).
    pub fn gated(&self) -> bool {
        self.gated_this_frame
    }

    /// Observe the held state once per frame and return whether this frame's
    /// edges must be dropped. `any_held` should cover every button the
    /// product maps to an action (or every button, if unsure).
    pub fn observe(&mut self, any_held: bool) -> bool {
        let gated = self.armed;
        if self.armed && !any_held {
            self.armed = false;
        }
        self.gated_this_frame = gated;
        gated
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snapshot_gates_the_release_frame() {
        let mut gate = ReleaseGate::default();
        assert!(!gate.observe(true));
        gate.arm();
        assert!(gate.gated());
        // Same-frame tap: edge present, nothing held. Still gated.
        assert!(gate.observe(false));
        assert!(!gate.is_armed());
        // Next fresh press passes.
        assert!(!gate.observe(true));
    }

    #[test]
    fn held_button_keeps_the_gate_armed() {
        let mut gate = ReleaseGate::default();
        gate.arm();
        assert!(gate.observe(true));
        assert!(gate.observe(true));
        assert!(gate.observe(false));
        assert!(!gate.observe(false));
    }
}
