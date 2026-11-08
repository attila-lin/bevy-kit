//! Thin helpers around Bevy's native 3D `PointLight`.
//!
//! This crate does not implement a 2D lighting backend and does not depend on
//! `bevy_light_2d` or `bevy_sprite3d`. Scene instantiation belongs in callers
//! via native `bsn!` / `bsn_list!`.
//!
//! # Lifecycle
//!
//! While [`LightEmitter`] is present, [`LightingKitPlugin`] inserts a missing
//! [`bevy::prelude::PointLight`] or overwrites its synced fields. Removing
//! [`LightFlicker`] restores the emitter base intensity on the next update.
//! Removing [`LightEmitter`] does **not** remove `PointLight`; the kit will not
//! delete a native light that may have been authored separately. Turn a light
//! off or leave a scene by despawning the entity (Bevy 0.20 `despawn` also
//! despawns [`bevy::prelude::Children`]) or by removing both components yourself.

mod emitter;
mod flicker;
mod plugin;

pub use emitter::LightEmitter;
pub use flicker::{LightFlicker, flicker_factor};
pub use plugin::LightingKitPlugin;
