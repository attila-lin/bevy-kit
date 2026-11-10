//! Loading / blocked sink: while any reason is active, player input is
//! dropped.

use bevy::prelude::*;
use std::collections::BTreeSet;

/// Named reasons that block player input (for example "loading" or
/// "inspector"). Input is blocked while the set is non-empty. When the last
/// reason clears, the plugin arms the [`crate::ReleaseGate`] so a key held
/// during loading does not fire on the first playable frame.
#[derive(Resource, Debug, Default, Clone, PartialEq, Eq)]
pub struct InputBlockers {
    reasons: BTreeSet<&'static str>,
}

impl InputBlockers {
    /// Add a blocking reason. Returns whether it was newly added.
    pub fn block(&mut self, reason: &'static str) -> bool {
        self.reasons.insert(reason)
    }

    /// Remove a blocking reason. Returns whether it was present.
    pub fn unblock(&mut self, reason: &'static str) -> bool {
        self.reasons.remove(reason)
    }

    /// Set or clear one reason from a boolean (for example a loading flag).
    pub fn set(&mut self, reason: &'static str, blocked: bool) {
        if blocked {
            self.block(reason);
        } else {
            self.unblock(reason);
        }
    }

    pub fn is_blocked(&self) -> bool {
        !self.reasons.is_empty()
    }

    pub fn is_blocked_by(&self, reason: &'static str) -> bool {
        self.reasons.contains(reason)
    }

    pub fn reasons(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.reasons.iter().copied()
    }
}
