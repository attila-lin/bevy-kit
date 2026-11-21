//! Load a square PNG master and turn it into a winit `Icon`.
use std::io::Cursor;
use std::path::{Path, PathBuf};

use image::{DynamicImage, GenericImageView, ImageFormat};
use winit::window::Icon;

use crate::error::IconError;

/// Git LFS pointer header. Presence means the file is not icon bytes.
pub const LFS_POINTER_PREFIX: &[u8] = b"version https://git-lfs.github.com/spec/v1";

/// Smallest accepted master or runtime PNG edge, in pixels.
pub const MIN_ICON_EDGE: u32 = 256;

/// A decoded square icon, preserving RGB versus RGBA.
#[derive(Clone, Debug)]
pub struct DecodedIcon {
    image: DynamicImage,
}

impl DecodedIcon {
    /// Reads a PNG path and rejects Git LFS pointers.
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, IconError> {
        let path = path.as_ref();
        let bytes =
            std::fs::read(path).map_err(|error| IconError::io(Some(path.to_path_buf()), error))?;
        Self::from_bytes(&bytes).map_err(|error| annotate_path(error, path.to_path_buf()))
    }

    /// Decodes PNG bytes. RGB and RGBA are both accepted.
    pub fn from_bytes(bytes: &[u8]) -> Result<Self, IconError> {
        reject_lfs_pointer(bytes, None)?;
        let image = image::load(Cursor::new(bytes), ImageFormat::Png)
            .map_err(|error| IconError::Decode(error.to_string()))?;
        let (width, height) = image.dimensions();
        if width != height {
            return Err(IconError::NotSquare { width, height });
        }
        if width < MIN_ICON_EDGE {
            return Err(IconError::TooSmall {
                size: width,
                minimum: MIN_ICON_EDGE,
            });
        }
        match image.color() {
            image::ColorType::Rgb8
            | image::ColorType::Rgba8
            | image::ColorType::Rgb16
            | image::ColorType::Rgba16
            | image::ColorType::Rgb32F
            | image::ColorType::Rgba32F => {}
            other => {
                return Err(IconError::Decode(format!(
                    "icon must be RGB or RGBA, got {other:?}"
                )));
            }
        }
        Ok(Self { image })
    }

    pub fn edge(&self) -> u32 {
        self.image.width()
    }

    pub fn has_alpha(&self) -> bool {
        self.image.color().has_alpha()
    }

    pub fn image(&self) -> &DynamicImage {
        &self.image
    }

    /// RGBA8 pixels at the original size, for packing or winit.
    pub fn to_rgba8(&self) -> image::RgbaImage {
        self.image.to_rgba8()
    }

    /// Builds a winit icon at `edge` pixels (Lanczos3).
    pub fn to_winit_icon(&self, edge: u32) -> Result<Icon, IconError> {
        let resized = self
            .image
            .resize_exact(edge, edge, image::imageops::FilterType::Lanczos3)
            .into_rgba8();
        let (width, height) = resized.dimensions();
        Icon::from_rgba(resized.into_raw(), width, height)
            .map_err(|error| IconError::InvalidRgba(error.to_string()))
    }
}

/// Returns an error when `bytes` are a Git LFS pointer instead of a PNG.
pub fn reject_lfs_pointer(bytes: &[u8], path: Option<PathBuf>) -> Result<(), IconError> {
    let starts_with_pointer = bytes.starts_with(LFS_POINTER_PREFIX)
        || bytes.starts_with(b"version https://git-lfs.github.com/");
    if starts_with_pointer {
        Err(IconError::LfsPointer { path })
    } else {
        Ok(())
    }
}

fn annotate_path(error: IconError, path: PathBuf) -> IconError {
    match error {
        IconError::LfsPointer { path: None } => IconError::LfsPointer { path: Some(path) },
        IconError::Io { path: None, source } => IconError::Io {
            path: Some(path),
            source,
        },
        other => other,
    }
}
