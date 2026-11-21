//! Packaging format tests. They do not run iconutil, rc.exe, or a compositor.
use std::fs;
use std::io::Cursor;
use std::process::Command;

use bevy_kit_window::{
    DecodedIcon, ICO_SIZES, LINUX_ICON_SIZES, MACOS_ICONSET_POINTS, PackageIcons,
    WINDOWS_RESOURCE_TEMPLATE, ico_sizes, package_app_icons,
};
use image::{ImageFormat, RgbImage, Rgba, RgbaImage};

fn rgb_png(edge: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    RgbImage::from_pixel(edge, edge, image::Rgb([200, 40, 40]))
        .write_to(&mut bytes, ImageFormat::Png)
        .unwrap();
    bytes.into_inner()
}

fn rgba_png(edge: u32) -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(edge, edge, Rgba([20, 80, 40, 255]));
    image.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    bytes.into_inner()
}

#[test]
fn packages_rgb_and_rgba_masters_into_expected_files() {
    for (label, bytes) in [("rgb", rgb_png(1024)), ("rgba", rgba_png(512))] {
        let decoded = DecodedIcon::from_bytes(&bytes).expect(label);
        let dir = tempfile::tempdir().unwrap();
        let meta = PackageIcons::new("com.example.game", "Example Game", "example-game");
        let packaged = package_app_icons(&decoded, dir.path(), &meta, false).expect(label);

        let ico = fs::read(&packaged.ico).unwrap();
        assert_eq!(ico_sizes(&ico).unwrap(), ICO_SIZES);
        assert!(ico.starts_with(&[0, 0, 1, 0]));

        for points in MACOS_ICONSET_POINTS {
            for scale in [1, 2] {
                let suffix = if scale == 2 { "@2x" } else { "" };
                let path = packaged
                    .iconset_dir
                    .join(format!("icon_{points}x{points}{suffix}.png"));
                assert!(path.is_file(), "missing {}", path.display());
                let image = image::open(&path).unwrap();
                assert_eq!(image.width(), points * scale);
            }
        }
        assert!(
            packaged.icns.is_none(),
            "icns must not be invented on this host"
        );

        for size in LINUX_ICON_SIZES {
            let path = packaged.linux_dir.join(format!(
                "icons/hicolor/{size}x{size}/apps/com.example.game.png"
            ));
            assert!(path.is_file(), "missing {}", path.display());
        }
        let desktop = fs::read_to_string(&packaged.desktop).unwrap();
        assert!(desktop.contains("Name=Example Game"));
        assert!(desktop.contains("Exec=example-game"));
        assert!(desktop.contains("Icon=com.example.game"));
        assert!(desktop.contains("StartupWMClass=com.example.game"));
        assert_eq!(
            packaged.desktop.file_name().unwrap(),
            "com.example.game.desktop"
        );

        let rc = fs::read_to_string(&packaged.resource_script).unwrap();
        assert_eq!(rc, WINDOWS_RESOURCE_TEMPLATE);
        assert!(rc.contains("1 ICON"));
    }
}

#[test]
fn compile_icns_is_rejected_on_non_macos_hosts() {
    if cfg!(target_os = "macos") {
        return;
    }
    let decoded = DecodedIcon::from_bytes(&rgb_png(256)).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let meta = PackageIcons::new("com.example.game", "Example", "example");
    let error = package_app_icons(&decoded, dir.path(), &meta, true)
        .expect_err("iconutil must not be faked on Linux");
    let message = error.to_string();
    assert!(
        message.contains("iconutil") && message.contains("macOS"),
        "unexpected error: {message}"
    );
}

#[test]
fn cli_writes_the_same_layout() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("master.png");
    fs::write(&source, rgb_png(256)).unwrap();
    let out = dir.path().join("out");
    let exe = env!("CARGO_BIN_EXE_package_app_icons");
    let status = Command::new(exe)
        .args([
            "--source",
            source.to_str().unwrap(),
            "--out-dir",
            out.to_str().unwrap(),
            "--app-id",
            "com.example.cli",
            "--app-name",
            "CLI Game",
            "--exec",
            "cli-game",
        ])
        .status()
        .unwrap();
    assert!(status.success());
    assert!(out.join("AppIcon.ico").is_file());
    assert!(out.join("linux/com.example.cli.desktop").is_file());
    assert!(out.join("app.rc").is_file());
    assert!(!out.join("AppIcon.icns").exists());
}
