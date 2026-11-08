//! Headless BSN smoke: scene macros plus the lighting plugin, no renderer.
use bevy::prelude::*;
use bevy::scene::ScenePlugin;
use bevy_kit_lighting::{LightEmitter, LightFlicker, LightingKitPlugin};

#[test]
fn bsn_spawn_syncs_emitter_through_the_plugin() {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        AssetPlugin::default(),
        ScenePlugin,
        LightingKitPlugin,
    ));

    let entity = app
        .world_mut()
        .spawn_scene(bsn! {
            LightEmitter {
                color: Color::srgb(1.0, 0.5, 0.25),
                intensity: 42_000.0,
                range: 6.0,
                shadow_maps_enabled: false,
            }
            LightFlicker {
                amplitude: 0.0,
                frequency: 1.0,
                seed: 1,
            }
        })
        .expect("headless spawn_scene should not need GPU assets")
        .id();

    app.update();

    let light = app
        .world()
        .get::<PointLight>(entity)
        .expect("LightingKitPlugin should insert PointLight after BSN spawn");
    assert_eq!(light.color, Color::srgb(1.0, 0.5, 0.25));
    assert!((light.intensity - 42_000.0).abs() < 1e-3);
    assert!((light.range - 6.0).abs() < 1e-3);
    assert!(!light.shadow_maps_enabled);
}
