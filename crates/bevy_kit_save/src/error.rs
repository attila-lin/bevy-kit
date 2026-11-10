//! Error type for the save layer.

use std::fmt;
use std::io;
use std::path::PathBuf;

/// Why a save could not be read, migrated, or written.
#[derive(Debug)]
pub enum SaveError {
    /// The file does not exist.
    Missing(PathBuf),
    /// The file exceeds the configured size limit. Treated as corrupt by
    /// recovery policies.
    TooLarge { path: PathBuf, limit: u64 },
    /// The product decoder or header peek rejected the bytes.
    Corrupt { path: PathBuf, reason: String },
    /// Written by a newer build. Never quarantined or overwritten.
    TooNew {
        path: PathBuf,
        found: u32,
        current: u32,
    },
    /// Older than the oldest schema this build can migrate.
    TooOld { path: PathBuf, found: u32, min: u32 },
    /// The current file is invalid, so it will not be rotated or replaced.
    RefusedOverwrite { path: PathBuf, reason: String },
    /// Target path is not acceptable (no file name, or a `.tmp` name).
    InvalidTarget(PathBuf),
    /// Any other I/O failure. Existing files are left as they were.
    Io { path: PathBuf, source: io::Error },
}

impl SaveError {
    pub(crate) fn io(path: impl Into<PathBuf>, source: io::Error) -> Self {
        Self::Io {
            path: path.into(),
            source,
        }
    }

    /// Unreadable content (corrupt or oversized) that a recovery policy may
    /// act on. Missing, future, and I/O errors are not in this class.
    pub fn is_corrupt(&self) -> bool {
        matches!(self, Self::Corrupt { .. } | Self::TooLarge { .. })
    }
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(p) => write!(f, "save file is missing: {}", p.display()),
            Self::TooLarge { path, limit } => write!(
                f,
                "save file {} exceeds the {limit} byte limit",
                path.display()
            ),
            Self::Corrupt { path, reason } => {
                write!(f, "save file {} is corrupt: {reason}", path.display())
            }
            Self::TooNew {
                path,
                found,
                current,
            } => write!(
                f,
                "save file {} has schema {found}, newer than this build ({current}); left untouched",
                path.display()
            ),
            Self::TooOld { path, found, min } => write!(
                f,
                "save file {} has schema {found}, older than the oldest supported ({min})",
                path.display()
            ),
            Self::RefusedOverwrite { path, reason } => write!(
                f,
                "current save {} is invalid, refusing to overwrite: {reason}",
                path.display()
            ),
            Self::InvalidTarget(p) => write!(f, "invalid save target: {}", p.display()),
            Self::Io { path, source } => write!(f, "{}: {source}", path.display()),
        }
    }
}

impl std::error::Error for SaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
