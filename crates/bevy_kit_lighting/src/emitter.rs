use bevy::prelude::*;

/// Authoring values that are copied onto a native [`PointLight`].
///
/// Keep this crate thin: visual glow (emissive materials, sprites, particles)
/// is not illumination and does not belong here.
///
/// The kit does not own the native light. Removing [`LightEmitter`] leaves any
/// existing [`PointLight`] in place so a separately authored light is not
/// deleted by accident. Despawn the entity (or its hierarchy parent) to drop
/// the light, or remove `PointLight` yourself after removing this component.
#[derive(Component, Clone, Debug)]
pub struct LightEmitter {
    /// Light color copied to [`PointLight::color`].
    pub color: Color,
    /// Base luminous power in lumens, copied to [`PointLight::intensity`]
    /// before flicker is applied.
    pub intensity: f32,
    /// Cut-off range copied to [`PointLight::range`].
    pub range: f32,
    /// Whether the generated [`PointLight`] should cast shadow maps.
    pub shadow_maps_enabled: bool,
}

impl Default for LightEmitter {
    fn default() -> Self {
        Self {
            color: Color::srgb(1.0, 0.82, 0.55),
            intensity: 400_000.0,
            range: 10.0,
            shadow_maps_enabled: false,
        }
    }
}
