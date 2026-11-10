//! Input ownership stack. The top entry owns input; products decide what the
//! entries mean.

use crate::gate::ReleaseGate;
use bevy::prelude::*;

/// Ordered owners of input. The last pushed entry is the owner. `K` is a
/// product type (for example a focus enum). `push` is idempotent so per-frame
/// systems can call it.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct InputOwnership<K: Send + Sync + 'static> {
    stack: Vec<K>,
}

impl<K: Send + Sync + 'static> Default for InputOwnership<K> {
    fn default() -> Self {
        Self { stack: Vec::new() }
    }
}

impl<K: PartialEq + Send + Sync + 'static> InputOwnership<K> {
    /// Push an owner on top. No-op when it is already present anywhere.
    pub fn push(&mut self, owner: K) {
        if !self.stack.contains(&owner) {
            self.stack.push(owner);
        }
    }

    /// Remove an owner wherever it is. Returns whether it was present.
    pub fn remove(&mut self, owner: &K) -> bool {
        let before = self.stack.len();
        self.stack.retain(|entry| entry != owner);
        before != self.stack.len()
    }

    /// Remove an owner and arm the release gate when it was present, so the
    /// press that closed it cannot also act on the screen below.
    pub fn close(&mut self, owner: &K, gate: &mut ReleaseGate) -> bool {
        let removed = self.remove(owner);
        if removed {
            gate.arm();
        }
        removed
    }

    /// The current owner (top of the stack).
    pub fn top(&self) -> Option<&K> {
        self.stack.last()
    }

    /// Whether `owner` is the top entry. Route input only when this is true.
    pub fn owns(&self, owner: &K) -> bool {
        self.top() == Some(owner)
    }

    pub fn contains(&self, owner: &K) -> bool {
        self.stack.contains(owner)
    }

    pub fn is_empty(&self) -> bool {
        self.stack.is_empty()
    }

    pub fn len(&self) -> usize {
        self.stack.len()
    }

    /// Drop every owner without arming the gate (for scene teardown).
    pub fn clear(&mut self) {
        self.stack.clear();
    }

    /// Owners from bottom to top.
    pub fn iter(&self) -> impl Iterator<Item = &K> {
        self.stack.iter()
    }
}
