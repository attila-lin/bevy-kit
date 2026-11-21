//! Format and load tests. These do not open a native window.
use std::io::Cursor;

use bevy::prelude::*;
use bevy_kit_window::{
    AppUserModelIdError, DecodedIcon, IconError, LFS_POINTER_PREFIX, MIN_ICON_EDGE,
    WindowIconPlugin, reject_lfs_pointer, set_process_app_user_model_id, window_with_identity,
};
use image::{ColorType, ImageEncoder, ImageFormat, RgbImage, Rgba, RgbaImage};

fn rgb_png(edge: u32, color: [u8; 3]) -> Vec<u8> {
    let image = RgbImage::from_pixel(edge, edge, image::Rgb(color));
    let mut bytes = Cursor::new(Vec::new());
    image
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("encode RGB PNG");
    bytes.into_inner()
}

fn rgba_png(edge: u32, transparent_corners: bool) -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(edge, edge, Rgba([40, 80, 40, 255]));
    if transparent_corners {
        image.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        image.put_pixel(edge - 1, 0, Rgba([0, 0, 0, 0]));
        image.put_pixel(0, edge - 1, Rgba([0, 0, 0, 0]));
        image.put_pixel(edge - 1, edge - 1, Rgba([0, 0, 0, 0]));
    }
    let mut bytes = Cursor::new(Vec::new());
    image::codecs::png::PngEncoder::new(&mut bytes)
        .write_image(image.as_raw(), edge, edge, ColorType::Rgba8.into())
        .expect("encode RGBA PNG");
    bytes.into_inner()
}

#[test]
fn rejects_git_lfs_pointer_bytes() {
    let pointer = [LFS_POINTER_PREFIX, b"\noid sha256:abc\nsize 12\n"].concat();
    assert!(matches!(
        reject_lfs_pointer(&pointer, None),
        Err(IconError::LfsPointer { .. })
    ));
    assert!(matches!(
        DecodedIcon::from_bytes(&pointer),
        Err(IconError::LfsPointer { .. })
    ));
}

#[test]
fn accepts_rgb_and_rgba_masters() {
    let rgb = DecodedIcon::from_bytes(&rgb_png(MIN_ICON_EDGE, [12, 34, 56])).unwrap();
    assert!(!rgb.has_alpha());
    assert_eq!(rgb.edge(), MIN_ICON_EDGE);
    rgb.to_winit_icon(32)
        .expect("RGB should convert to a winit icon");

    let rgba = DecodedIcon::from_bytes(&rgba_png(512, true)).unwrap();
    assert!(rgba.has_alpha());
    let pixels = rgba.to_rgba8();
    assert_eq!(pixels.get_pixel(0, 0).0[3], 0);
    assert_eq!(pixels.get_pixel(256, 256).0[3], 255);
    rgba.to_winit_icon(256)
        .expect("RGBA should convert to a winit icon");
}

#[test]
fn rejects_non_square_and_tiny_pngs() {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::from_pixel(64, 32, image::Rgb([1, 2, 3]))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    assert!(matches!(
        DecodedIcon::from_bytes(&bytes.into_inner()),
        Err(IconError::NotSquare {
            width: 64,
            height: 32
        })
    ));

    assert!(matches!(
        DecodedIcon::from_bytes(&rgb_png(64, [1, 1, 1])),
        Err(IconError::TooSmall {
            size: 64,
            minimum: MIN_ICON_EDGE
        })
    ));
}

#[test]
fn plugin_installs_from_png_bytes_without_opening_a_window() {
    let png = rgba_png(256, true);
    let mut app = App::new();
    app.add_plugins(WindowIconPlugin::new().with_png_bytes(&png).unwrap());
    let settings = app
        .world()
        .get_resource::<bevy_kit_window::WindowIconSettings>()
        .expect("plugin should insert settings");
    assert!(settings.rgba.is_some());
    assert!(settings.taskbar.is_some());
    assert!(settings.windows_resource.is_none());
}

#[test]
fn window_identity_is_applied_at_construction() {
    let window = window_with_identity("Example", "com.example.game").unwrap();
    assert_eq!(window.name.as_deref(), Some("com.example.game"));
}

#[test]
fn app_user_model_id_is_not_implicit_on_this_host() {
    assert!(matches!(
        set_process_app_user_model_id(" "),
        Err(AppUserModelIdError::Empty)
    ));
    if !cfg!(target_os = "windows") {
        assert!(matches!(
            set_process_app_user_model_id("Example.Company.Game"),
            Err(AppUserModelIdError::UnsupportedPlatform)
        ));
    }
}
