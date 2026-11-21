//! Shared error types. All messages stay ASCII.
use std::fmt;
use std::io;
use std::path::PathBuf;

/// Failure while reading, decoding, or applying a window icon.
#[derive(Debug)]
pub enum IconError {
    /// The file is a Git LFS pointer, not image bytes.
    LfsPointer { path: Option<PathBuf> },
    /// The bytes are not a PNG or cannot be decoded.
    Decode(String),
    /// The image is not a square icon.
    NotSquare { width: u32, height: u32 },
    /// The image is smaller than the minimum packing or window size.
    TooSmall { size: u32, minimum: u32 },
    /// winit rejected the RGBA buffer.
    InvalidRgba(String),
    /// A filesystem error while reading or writing.
    Io {
        path: Option<PathBuf>,
        source: io::Error,
    },
}

impl IconError {
    pub(crate) fn io(path: Option<PathBuf>, source: io::Error) -> Self {
        Self::Io { path, source }
    }
}

impl fmt::Display for IconError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LfsPointer { path } => match path {
                Some(path) => write!(f, "{} is a Git LFS pointer, not icon bytes", path.display()),
                None => write!(f, "icon bytes are a Git LFS pointer, not image data"),
            },
            Self::Decode(message) => write!(f, "cannot decode icon PNG: {message}"),
            Self::NotSquare { width, height } => {
                write!(f, "icon must be square, got {width}x{height}")
            }
            Self::TooSmall { size, minimum } => {
                write!(
                    f,
                    "icon is {size}x{size}, need at least {minimum}x{minimum}"
                )
            }
            Self::InvalidRgba(message) => write!(f, "cannot build a winit icon: {message}"),
            Self::Io { path, source } => match path {
                Some(path) => write!(f, "{}: {source}", path.display()),
                None => write!(f, "{source}"),
            },
        }
    }
}

impl std::error::Error for IconError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Failure while setting a Windows AppUserModelID.
#[derive(Debug)]
pub enum AppUserModelIdError {
    /// The ID was empty or only whitespace.
    Empty,
    /// The current OS does not implement this helper.
    UnsupportedPlatform,
    /// The shell API returned an error.
    System(String),
}

impl fmt::Display for AppUserModelIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "AppUserModelID must not be empty"),
            Self::UnsupportedPlatform => {
                write!(
                    f,
                    "SetCurrentProcessExplicitAppUserModelID is only available on Windows"
                )
            }
            Self::System(message) => write!(
                f,
                "SetCurrentProcessExplicitAppUserModelID failed: {message}"
            ),
        }
    }
}

impl std::error::Error for AppUserModelIdError {}
