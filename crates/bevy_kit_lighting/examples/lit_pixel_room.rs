//! Independent HD-2D lighting spike: an orthographic `Camera3d` room that uses
//! native PBR lights and `bsn!` instantiation.
//!
//! This example does not implement a 2D lighting backend, low-resolution
//! offscreen upscale, or a product renderer choice.

use bevy::{
    asset::RenderAssetUsages,
    camera::ScalingMode,
    image::ImageSampler,
    light::GlobalAmbientLight,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use bevy_kit_lighting::{LightEmitter, LightFlicker, LightingKitPlugin};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.03, 0.03, 0.045)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.38, 0.42, 0.55),
            brightness: 22.0,
            ..default()
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "bevy-kit lit pixel room".into(),
                ..default()
            }),
            ..default()
        }))
        .add_plugins(LightingKitPlugin)
        .add_systems(Startup, spawn_room)
        .add_systems(Update, move_player)
        .run();
}

#[derive(Component, Default, Clone)]
struct Player;

fn spawn_room(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let ground_mesh = Mesh3d(meshes.add(Plane3d::default().mesh().size(10.0, 8.0)));
    let wall_mesh = Mesh3d(meshes.add(Cuboid::new(10.0, 3.0, 0.35)));
    let figure_mesh = Mesh3d(meshes.add(Rectangle::new(0.9, 1.44)));
    let prop_mesh = Mesh3d(meshes.add(Rectangle::new(0.72, 0.72)));
    let flame_mesh = Mesh3d(meshes.add(Cuboid::new(0.12, 0.28, 0.12)));

    let matte = |base_color: Color| StandardMaterial {
        base_color,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.08,
        ..default()
    };

    let ground_mat = MeshMaterial3d(materials.add(matte(Color::srgb(0.18, 0.16, 0.14))));
    let wall_mat = MeshMaterial3d(materials.add(matte(Color::srgb(0.32, 0.28, 0.26))));
    let figure_mat = MeshMaterial3d(materials.add(StandardMaterial {
        base_color_texture: Some(images.add(pixel_figure_image())),
        alpha_mode: AlphaMode::Mask(0.5),
        unlit: false,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.04,
        ..default()
    }));
    let prop_mat = MeshMaterial3d(materials.add(StandardMaterial {
        base_color_texture: Some(images.add(pixel_crate_image())),
        alpha_mode: AlphaMode::Mask(0.5),
        unlit: false,
        perceptual_roughness: 1.0,
        metallic: 0.0,
        reflectance: 0.04,
        ..default()
    }));
    let flame_mat = MeshMaterial3d(materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.55, 0.15),
        emissive: LinearRgba::rgb(4.0, 1.4, 0.2),
        unlit: true,
        perceptual_roughness: 1.0,
        ..default()
    }));

    commands.spawn_scene(room_scene(RoomAssets {
        ground_mesh,
        ground_mat,
        wall_mesh,
        wall_mat,
        figure_mesh,
        figure_mat,
        prop_mesh,
        prop_mat,
        flame_mesh,
        flame_mat,
    }));
}

#[derive(Clone)]
struct RoomAssets {
    ground_mesh: Mesh3d,
    ground_mat: MeshMaterial3d<StandardMaterial>,
    wall_mesh: Mesh3d,
    wall_mat: MeshMaterial3d<StandardMaterial>,
    figure_mesh: Mesh3d,
    figure_mat: MeshMaterial3d<StandardMaterial>,
    prop_mesh: Mesh3d,
    prop_mat: MeshMaterial3d<StandardMaterial>,
    flame_mesh: Mesh3d,
    flame_mat: MeshMaterial3d<StandardMaterial>,
}

fn room_scene(assets: RoomAssets) -> impl Scene {
    bsn! {
        #LitPixelRoom
        Children [
            @ortho_camera()
            --
            @ground(assets.ground_mesh, assets.ground_mat)
            --
            @back_wall(assets.wall_mesh, assets.wall_mat)
            --
            @player(assets.figure_mesh, assets.figure_mat)
            --
            @prop(assets.prop_mesh, assets.prop_mat)
            --
            @torch(Transform::from_xyz(-3.2, 1.85, -1.55), 11, assets.flame_mesh.clone(), assets.flame_mat.clone())
            --
            @torch(Transform::from_xyz(3.2, 1.85, -1.55), 29, assets.flame_mesh, assets.flame_mat)
        ]
    }
}

fn ortho_camera() -> impl Scene {
    bsn! {
        #WorldCamera
        Camera3d::default()
        Projection::from(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 8.0,
            },
            ..OrthographicProjection::default_3d()
        })
        Transform::from_xyz(0.0, 6.0, 9.0).looking_at(Vec3::new(0.0, 0.4, 0.0), Vec3::Y)
    }
}

fn ground(mesh: Mesh3d, material: MeshMaterial3d<StandardMaterial>) -> impl Scene {
    bsn! {
        #Ground
        template(move |_ctx| Ok(mesh.clone()))
        template(move |_ctx| Ok(material.clone()))
    }
}

fn back_wall(mesh: Mesh3d, material: MeshMaterial3d<StandardMaterial>) -> impl Scene {
    bsn! {
        #BackWall
        template(move |_ctx| Ok(mesh.clone()))
        template(move |_ctx| Ok(material.clone()))
        Transform::from_xyz(0.0, 1.5, -2.15)
    }
}

fn player(mesh: Mesh3d, material: MeshMaterial3d<StandardMaterial>) -> impl Scene {
    bsn! {
        #Player
        Player
        template(move |_ctx| Ok(mesh.clone()))
        template(move |_ctx| Ok(material.clone()))
        Transform::from_xyz(0.0, 0.72, 0.55)
        Children [
            @handheld_lantern()
        ]
    }
}

fn handheld_lantern() -> impl Scene {
    bsn! {
        #HandheldLantern
        Transform::from_xyz(0.28, 0.18, 0.14)
        LightEmitter {
            color: Color::srgb(1.0, 0.84, 0.52),
            intensity: 320_000.0,
            range: 7.5,
            shadow_maps_enabled: false,
        }
        LightFlicker {
            amplitude: 0.08,
            frequency: 4.0,
            seed: 3,
        }
    }
}

fn prop(mesh: Mesh3d, material: MeshMaterial3d<StandardMaterial>) -> impl Scene {
    bsn! {
        #CrateProp
        template(move |_ctx| Ok(mesh.clone()))
        template(move |_ctx| Ok(material.clone()))
        Transform::from_xyz(1.6, 0.36, -0.35)
    }
}

fn torch(
    transform: Transform,
    seed: u32,
    flame_mesh: Mesh3d,
    flame_mat: MeshMaterial3d<StandardMaterial>,
) -> impl Scene {
    bsn! {
        transform
        LightEmitter {
            color: Color::srgb(1.0, 0.55, 0.22),
            intensity: 720_000.0,
            range: 11.0,
            shadow_maps_enabled: false,
        }
        LightFlicker {
            amplitude: 0.18,
            frequency: 7.0,
            seed,
        }
        Children [
            template(move |_ctx| Ok(flame_mesh.clone()))
            template(move |_ctx| Ok(flame_mat.clone()))
            Transform::from_xyz(0.0, 0.16, 0.0)
        ]
    }
}

fn move_player(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut players: Query<&mut Transform, With<Player>>,
) {
    let Ok(mut transform) = players.single_mut() else {
        return;
    };

    let mut direction = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        direction.z -= 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        direction.z += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        direction.x -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        direction.x += 1.0;
    }
    if direction == Vec3::ZERO {
        return;
    }

    transform.translation += direction.normalize() * 3.2 * time.delta_secs();
    transform.translation.x = transform.translation.x.clamp(-4.2, 4.2);
    transform.translation.z = transform.translation.z.clamp(-1.15, 2.8);
}

fn pixel_figure_image() -> Image {
    const WIDTH: u32 = 16;
    const HEIGHT: u32 = 24;
    let mut data = vec![0_u8; (WIDTH * HEIGHT * 4) as usize];
    let mut put = |x: u32, y: u32, rgba: [u8; 4]| {
        if x < WIDTH && y < HEIGHT {
            let index = ((y * WIDTH + x) * 4) as usize;
            data[index..index + 4].copy_from_slice(&rgba);
        }
    };

    let outline = [48, 32, 24, 255];
    let skin = [224, 176, 130, 255];
    let tunic = [188, 78, 52, 255];
    let pants = [58, 62, 92, 255];
    let lantern = [255, 214, 120, 255];

    fill_rect(&mut put, 5, 16, 11, 23, outline);
    fill_rect(&mut put, 6, 17, 10, 22, skin);
    fill_rect(&mut put, 4, 8, 12, 17, outline);
    fill_rect(&mut put, 5, 9, 11, 16, tunic);
    fill_rect(&mut put, 5, 2, 8, 9, outline);
    fill_rect(&mut put, 8, 2, 11, 9, outline);
    fill_rect(&mut put, 6, 3, 7, 8, pants);
    fill_rect(&mut put, 9, 3, 10, 8, pants);
    fill_rect(&mut put, 11, 10, 15, 13, outline);
    fill_rect(&mut put, 12, 11, 14, 12, lantern);

    nearest_rgba_image(WIDTH, HEIGHT, data)
}

fn pixel_crate_image() -> Image {
    const WIDTH: u32 = 12;
    const HEIGHT: u32 = 12;
    let mut data = vec![0_u8; (WIDTH * HEIGHT * 4) as usize];
    let mut put = |x: u32, y: u32, rgba: [u8; 4]| {
        if x < WIDTH && y < HEIGHT {
            let index = ((y * WIDTH + x) * 4) as usize;
            data[index..index + 4].copy_from_slice(&rgba);
        }
    };

    let outline = [52, 34, 22, 255];
    let wood = [148, 98, 52, 255];
    let strap = [92, 64, 36, 255];
    fill_rect(&mut put, 1, 1, 11, 11, outline);
    fill_rect(&mut put, 2, 2, 10, 10, wood);
    fill_rect(&mut put, 2, 5, 10, 7, strap);
    fill_rect(&mut put, 5, 2, 7, 10, strap);

    nearest_rgba_image(WIDTH, HEIGHT, data)
}

fn fill_rect(
    put: &mut impl FnMut(u32, u32, [u8; 4]),
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
    rgba: [u8; 4],
) {
    for y in y0..y1 {
        for x in x0..x1 {
            put(x, y, rgba);
        }
    }
}

fn nearest_rgba_image(width: u32, height: u32, data: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}
