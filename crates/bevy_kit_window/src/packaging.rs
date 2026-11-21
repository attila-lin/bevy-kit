//! Derive platform icon files from a square PNG master. This is not a PE writer.
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{DynamicImage, ImageFormat};

use crate::error::IconError;
use crate::icon::DecodedIcon;

/// Vista ICO PNG-frame sizes, matching the ride-ready desktop packager.
pub const ICO_SIZES: [u32; 6] = [16, 24, 32, 48, 64, 256];

/// macOS iconset point sizes (each is written at 1x and 2x).
pub const MACOS_ICONSET_POINTS: [u32; 5] = [16, 32, 128, 256, 512];

/// Linux hicolor theme sizes written by the packager.
pub const LINUX_ICON_SIZES: [u32; 7] = [16, 24, 32, 48, 64, 128, 256];

/// Sample Windows resource script. Products compile this with `embed-resource`.
pub const WINDOWS_RESOURCE_TEMPLATE: &str = "// Keep resource 1 in sync with WindowIconPlugin::windows_resource(1).\n\
     1 ICON \"AppIcon.ico\"\n";

/// Options for writing derived desktop icon files.
#[derive(Clone, Debug)]
pub struct PackageIcons {
    /// Application ID: Wayland app_id, desktop file stem, and `StartupWMClass`.
    pub app_id: String,
    /// Display name for the desktop entry.
    pub app_name: String,
    /// Executable path or name used in the desktop `Exec` key.
    pub exec: String,
}

impl PackageIcons {
    pub fn new(
        app_id: impl Into<String>,
        app_name: impl Into<String>,
        exec: impl Into<String>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            app_name: app_name.into(),
            exec: exec.into(),
        }
    }
}

/// Files written by [`package_app_icons`].
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PackagedIcons {
    pub ico: PathBuf,
    pub iconset_dir: PathBuf,
    pub linux_dir: PathBuf,
    pub desktop: PathBuf,
    pub resource_script: PathBuf,
    /// Set only when `iconutil` actually produced an `.icns` file.
    pub icns: Option<PathBuf>,
}

/// Writes ICO, a macOS iconset, Linux hicolor PNGs, a `.desktop` file, and an
/// `app.rc` template under `out_dir`.
///
/// This does not compile a Windows PE resource and does not run `iconutil`
/// unless `compile_icns` is true and the host is macOS.
pub fn package_app_icons(
    source: &DecodedIcon,
    out_dir: impl AsRef<Path>,
    meta: &PackageIcons,
    compile_icns: bool,
) -> Result<PackagedIcons, IconError> {
    let out_dir = out_dir.as_ref();
    fs::create_dir_all(out_dir)
        .map_err(|error| IconError::io(Some(out_dir.to_path_buf()), error))?;

    let ico = out_dir.join("AppIcon.ico");
    write_windows_ico(source, &ico)?;

    let resource_script = out_dir.join("app.rc");
    fs::write(&resource_script, WINDOWS_RESOURCE_TEMPLATE)
        .map_err(|error| IconError::io(Some(resource_script.clone()), error))?;

    let iconset_dir = out_dir.join("AppIcon.iconset");
    write_macos_iconset(source, &iconset_dir)?;
    let icns = if compile_icns {
        compile_icns_on_macos(&iconset_dir, &out_dir.join("AppIcon.icns"))?
    } else {
        None
    };

    let linux_dir = out_dir.join("linux");
    write_linux_hicolor_icons(source, &linux_dir, &meta.app_id)?;
    let desktop = linux_dir.join(format!("{}.desktop", meta.app_id));
    write_desktop_file(&desktop, meta)?;

    Ok(PackagedIcons {
        ico,
        iconset_dir,
        linux_dir,
        desktop,
        resource_script,
        icns,
    })
}

/// Writes a Vista-style ICO with embedded PNG frames.
pub fn write_windows_ico(source: &DecodedIcon, dest: impl AsRef<Path>) -> Result<(), IconError> {
    let dest = dest.as_ref();
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| IconError::io(Some(parent.to_path_buf()), error))?;
    }
    let bytes = build_windows_ico(source.image())?;
    if bytes.len() < 1024 {
        return Err(IconError::Decode(
            "encoded ICO is too small to be a valid multi-size icon".into(),
        ));
    }
    fs::write(dest, bytes).map_err(|error| IconError::io(Some(dest.to_path_buf()), error))
}

/// Encodes a Vista ICO (PNG frames at [`ICO_SIZES`]).
pub fn build_windows_ico(image: &DynamicImage) -> Result<Vec<u8>, IconError> {
    let mut frames = Vec::with_capacity(ICO_SIZES.len());
    for size in ICO_SIZES {
        let resized = image.resize_exact(size, size, image::imageops::FilterType::Lanczos3);
        let mut png = Cursor::new(Vec::new());
        resized
            .write_to(&mut png, ImageFormat::Png)
            .map_err(|error| IconError::Decode(error.to_string()))?;
        frames.push(png.into_inner());
    }

    let mut ico = Vec::new();
    ico.extend_from_slice(&0_u16.to_le_bytes());
    ico.extend_from_slice(&1_u16.to_le_bytes());
    ico.extend_from_slice(&(frames.len() as u16).to_le_bytes());
    let mut offset = 6 + 16 * frames.len() as u32;
    for (size, png) in ICO_SIZES.iter().zip(&frames) {
        let dimension = if *size >= 256 { 0 } else { *size as u8 };
        ico.extend_from_slice(&[dimension, dimension, 0, 0]);
        ico.extend_from_slice(&1_u16.to_le_bytes());
        ico.extend_from_slice(&32_u16.to_le_bytes());
        ico.extend_from_slice(&(png.len() as u32).to_le_bytes());
        ico.extend_from_slice(&offset.to_le_bytes());
        offset += png.len() as u32;
    }
    for png in frames {
        ico.extend(png);
    }
    Ok(ico)
}

/// Reads the ICO directory and returns declared frame sizes.
pub fn ico_sizes(bytes: &[u8]) -> Result<Vec<u32>, IconError> {
    if bytes.len() < 6 {
        return Err(IconError::Decode("ICO header is truncated".into()));
    }
    let typ = u16::from_le_bytes([bytes[2], bytes[3]]);
    let count = u16::from_le_bytes([bytes[4], bytes[5]]) as usize;
    if typ != 1 {
        return Err(IconError::Decode(format!("not an ICO file (type {typ})")));
    }
    let mut sizes = Vec::with_capacity(count);
    for index in 0..count {
        let entry = 6 + 16 * index;
        if entry + 16 > bytes.len() {
            return Err(IconError::Decode(format!(
                "ICO directory entry {index} is truncated"
            )));
        }
        let width = bytes[entry];
        let height = bytes[entry + 1];
        let length = u32::from_le_bytes(bytes[entry + 8..entry + 12].try_into().unwrap());
        let offset = u32::from_le_bytes(bytes[entry + 12..entry + 16].try_into().unwrap());
        let size = if width == 0 { 256 } else { u32::from(width) };
        let other = if height == 0 { 256 } else { u32::from(height) };
        if other != size {
            return Err(IconError::Decode(format!(
                "ICO entry {index} has mismatched size {size}x{other}"
            )));
        }
        let end = offset as usize + length as usize;
        if end > bytes.len() {
            return Err(IconError::Decode(format!(
                "ICO entry {index} is out of range"
            )));
        }
        sizes.push(size);
    }
    Ok(sizes)
}

/// Writes a macOS `.iconset` directory. Compiling `.icns` requires `iconutil`.
pub fn write_macos_iconset(
    source: &DecodedIcon,
    iconset_dir: impl AsRef<Path>,
) -> Result<(), IconError> {
    let iconset_dir = iconset_dir.as_ref();
    fs::create_dir_all(iconset_dir)
        .map_err(|error| IconError::io(Some(iconset_dir.to_path_buf()), error))?;
    for points in MACOS_ICONSET_POINTS {
        for scale in [1_u32, 2] {
            let suffix = if scale == 2 { "@2x" } else { "" };
            let path = iconset_dir.join(format!("icon_{points}x{points}{suffix}.png"));
            write_png(source.image(), points * scale, &path)?;
        }
    }
    Ok(())
}

fn compile_icns_on_macos(iconset_dir: &Path, dest: &Path) -> Result<Option<PathBuf>, IconError> {
    if !cfg!(target_os = "macos") {
        return Err(IconError::Decode(
            "iconutil is only available on macOS; the iconset was written, but .icns was not compiled"
                .into(),
        ));
    }
    let status = std::process::Command::new("iconutil")
        .args(["-c", "icns"])
        .arg(iconset_dir)
        .arg("-o")
        .arg(dest)
        .status()
        .map_err(|error| IconError::io(Some(PathBuf::from("iconutil")), error))?;
    if !status.success() || !dest.is_file() {
        return Err(IconError::Decode(
            "iconutil did not produce an .icns file".into(),
        ));
    }
    Ok(Some(dest.to_path_buf()))
}

/// Writes hicolor-theme PNGs under `linux_dir`.
pub fn write_linux_hicolor_icons(
    source: &DecodedIcon,
    linux_dir: impl AsRef<Path>,
    app_id: &str,
) -> Result<(), IconError> {
    let linux_dir = linux_dir.as_ref();
    for size in LINUX_ICON_SIZES {
        let dir = linux_dir
            .join("icons/hicolor")
            .join(format!("{size}x{size}/apps"));
        fs::create_dir_all(&dir).map_err(|error| IconError::io(Some(dir.clone()), error))?;
        write_png(source.image(), size, &dir.join(format!("{app_id}.png")))?;
    }
    Ok(())
}

/// Writes a desktop entry whose file stem and `StartupWMClass` match `app_id`.
pub fn write_desktop_file(path: impl AsRef<Path>, meta: &PackageIcons) -> Result<(), IconError> {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| IconError::io(Some(parent.to_path_buf()), error))?;
    }
    let body = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name={name}\n\
         Exec={exec}\n\
         Icon={icon}\n\
         StartupWMClass={app_id}\n\
         Terminal=false\n\
         Categories=Game;\n",
        name = meta.app_name,
        exec = meta.exec,
        icon = meta.app_id,
        app_id = meta.app_id,
    );
    fs::write(path, body).map_err(|error| IconError::io(Some(path.to_path_buf()), error))
}

fn write_png(image: &DynamicImage, edge: u32, path: &Path) -> Result<(), IconError> {
    image
        .resize_exact(edge, edge, image::imageops::FilterType::Lanczos3)
        .save_with_format(path, ImageFormat::Png)
        .map_err(|error| IconError::Decode(format!("{}: {error}", path.display())))
}
