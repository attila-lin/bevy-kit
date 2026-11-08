//! Thin helpers around Bevy's native 3D `PointLight`.
//!
//! This crate does not implement a 2D lighting backend and does not depend on
//! `bevy_light_2d` or `bevy_sprite3d`. Scene instantiation belongs in callers
//! via native `bsn!` / `bsn_list!`.

mod emitter;
mod flicker;
mod plugin;

pub use emitter::LightEmitter;
pub use flicker::{LightFlicker, flicker_factor};
pub use plugin::LightingKitPlugin;
