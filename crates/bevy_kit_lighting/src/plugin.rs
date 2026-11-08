use bevy::prelude::*;

use crate::{LightEmitter, LightFlicker, flicker::flickered_intensity};

/// Registers the systems that keep native [`PointLight`]s in sync with kit configs.
pub struct LightingKitPlugin;

impl Plugin for LightingKitPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, sync_emitter_lights);
    }
}

fn sync_emitter_lights(
    mut commands: Commands,
    time: Res<Time>,
    mut lights: Query<(
        Entity,
        &LightEmitter,
        Option<&LightFlicker>,
        Option<&mut PointLight>,
    )>,
) {
    let elapsed = time.elapsed_secs();
    for (entity, emitter, flicker, point_light) in &mut lights {
        let intensity = flickered_intensity(elapsed, emitter, flicker);
        if let Some(mut point_light) = point_light {
            apply_emitter(emitter, intensity, &mut point_light);
        } else {
            let mut point_light = PointLight {
                color: emitter.color,
                intensity,
                range: emitter.range,
                shadow_maps_enabled: emitter.shadow_maps_enabled,
                ..default()
            };
            apply_emitter(emitter, intensity, &mut point_light);
            commands.entity(entity).insert(point_light);
        }
    }
}

fn apply_emitter(emitter: &LightEmitter, intensity: f32, point_light: &mut PointLight) {
    point_light.color = emitter.color;
    point_light.intensity = intensity;
    point_light.range = emitter.range;
    point_light.shadow_maps_enabled = emitter.shadow_maps_enabled;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app_with_plugin() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        app.add_plugins(LightingKitPlugin);
        app
    }

    #[test]
    fn inserts_a_point_light_from_emitter() {
        let mut app = app_with_plugin();
        let entity = app
            .world_mut()
            .spawn(LightEmitter {
                color: Color::srgb(1.0, 0.5, 0.2),
                intensity: 12_345.0,
                range: 7.5,
                shadow_maps_enabled: false,
            })
            .id();

        app.update();

        let light = app
            .world()
            .get::<PointLight>(entity)
            .expect("LightEmitter should insert a PointLight");
        assert_eq!(light.color, Color::srgb(1.0, 0.5, 0.2));
        assert!((light.intensity - 12_345.0).abs() < f32::EPSILON);
        assert!((light.range - 7.5).abs() < f32::EPSILON);
        assert!(!light.shadow_maps_enabled);
    }

    #[test]
    fn flicker_uses_base_intensity_and_is_deterministic() {
        let mut app = app_with_plugin();
        let flicker = LightFlicker {
            amplitude: 0.2,
            frequency: 6.0,
            seed: 21,
        };
        let emitter = LightEmitter {
            intensity: 50_000.0,
            ..default()
        };
        let entity = app
            .world_mut()
            .spawn((emitter.clone(), flicker.clone()))
            .id();

        app.update();
        let elapsed = app.world().resource::<Time>().elapsed_secs();
        let expected = flickered_intensity(elapsed, &emitter, Some(&flicker));
        let first = app.world().get::<PointLight>(entity).unwrap().intensity;
        assert!((first - expected).abs() < 1e-3);

        app.update();
        let elapsed = app.world().resource::<Time>().elapsed_secs();
        let expected = flickered_intensity(elapsed, &emitter, Some(&flicker));
        let second = app.world().get::<PointLight>(entity).unwrap().intensity;
        assert!((second - expected).abs() < 1e-3);
    }

    #[test]
    fn matching_seeds_share_intensity() {
        let mut app = app_with_plugin();
        let flicker = LightFlicker {
            amplitude: 0.18,
            frequency: 4.0,
            seed: 8,
        };
        let emitter = LightEmitter {
            intensity: 9_000.0,
            ..default()
        };
        let left = app
            .world_mut()
            .spawn((emitter.clone(), flicker.clone()))
            .id();
        let right = app.world_mut().spawn((emitter, flicker)).id();

        app.update();

        let left_intensity = app.world().get::<PointLight>(left).unwrap().intensity;
        let right_intensity = app.world().get::<PointLight>(right).unwrap().intensity;
        assert!((left_intensity - right_intensity).abs() < 1e-3);
    }
}
