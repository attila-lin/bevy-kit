//! Shared Bevy 0.20.1 input mechanics: ownership stack, release gate,
//! gamepad disconnect latch, and a loading/blocked sink.
//!
//! Extracted from three products that each shipped (and then fixed) their own
//! version of the same rules:
//!
//! - cyber-xiuxian-factory #117: require stick recentre after a gamepad
//!   change; swallow input on the frame a settings screen returns.
//! - relic-seeker #18 / #22: focus stack plus modal ownership; a same-frame
//!   press+release leaked past the release gate; pause-on-disconnect replayed
//!   the paused wall time on resume.
//! - ride-ready #120: drop player input while loading.
//!
//! This crate owns the *mechanics* only. Products keep their key bindings,
//! action maps, focus targets, and UI widgets.
//!
//! Systems run in [`PreUpdate`] after Bevy's `InputSystems` in the
//! [`KitInputSystems`] set and publish an [`InputVerdict`]. Gameplay systems
//! read the verdict or use the [`gameplay_input_allowed`] run condition.

mod gate;
mod latch;
mod ownership;
mod plugin;
mod sink;
pub mod testing;

pub use gate::ReleaseGate;
pub use latch::{DisconnectLatch, pad_is_neutral};
pub use ownership::InputOwnership;
pub use plugin::{
    InputVerdict, KitInputPlugin, KitInputSystems, ReleaseObserve, gameplay_input_allowed,
    ui_input_allowed,
};
pub use sink::InputBlockers;
