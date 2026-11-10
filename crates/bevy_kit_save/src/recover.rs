//! Corrupt-save recovery and backup rotation.

use crate::atomic::{atomic_write, nanos, quarantine, read_bounded, sibling};
use crate::error::SaveError;
use crate::migrate::{LoadOptions, Migrated, migrate_bytes};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Path, PathBuf};

/// What to do when the main file is corrupt or oversized. Missing, future
/// (`TooNew`), too-old, and I/O errors never trigger a policy: the file is
/// left untouched and the error (or `Missing`) is returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recovery {
    /// Return the error; leave the file. (relic-seeker today.)
    Error,
    /// Move the file aside to `<name>.corrupt-<nanos>` and report it, so the
    /// host can start fresh without destroying evidence.
    Quarantine,
    /// Load `<name>.bak` through the same migration. On success keep a copy of
    /// the corrupt main as `<name>.before-restore-<nanos>` and atomically
    /// replace the main with the backup bytes. If the backup is also bad,
    /// return the original error and touch nothing.
    /// (cyber-xiuxian-factory `restore_backup`.)
    Backup,
}

/// Outcome of [`load_or_recover`].
#[derive(Debug, PartialEq, Eq)]
pub enum Loaded<T> {
    /// The main file loaded (possibly migrated).
    Ok(Migrated<T>),
    /// No main file. Start a new game.
    Missing,
    /// The corrupt main file was moved aside (`Recovery::Quarantine`).
    Quarantined { moved_to: PathBuf, error: String },
    /// The backup was restored (`Recovery::Backup`).
    Restored {
        save: Migrated<T>,
        preserved_main: PathBuf,
        error: String,
    },
}

/// `<name>.bak` next to `path`.
pub fn backup_path(path: &Path) -> PathBuf {
    sibling(path, ".bak")
}

/// Load with migration and apply `policy` to a corrupt main file. `peek` and
/// `decode` may be called twice (main, then backup), so they are `Fn`.
pub fn load_or_recover<T>(
    path: &Path,
    options: LoadOptions,
    policy: Recovery,
    peek: impl Fn(&[u8]) -> Result<u32, String>,
    decode: impl Fn(u32, &[u8]) -> Result<T, String>,
) -> Result<Loaded<T>, SaveError> {
    let main = read_bounded(path, options.max_bytes)
        .and_then(|bytes| migrate_bytes(path, &bytes, options.schema, &peek, &decode));
    let error = match main {
        Ok(save) => return Ok(Loaded::Ok(save)),
        Err(SaveError::Missing(_)) => return Ok(Loaded::Missing),
        Err(e) if !e.is_corrupt() => return Err(e),
        Err(e) => e,
    };
    match policy {
        Recovery::Error => Err(error),
        Recovery::Quarantine => {
            let moved_to = quarantine(path)?;
            Ok(Loaded::Quarantined {
                moved_to,
                error: error.to_string(),
            })
        }
        Recovery::Backup => {
            let backup = backup_path(path);
            let Ok(bytes) = read_bounded(&backup, options.max_bytes) else {
                return Err(error);
            };
            let Ok(save) = migrate_bytes(&backup, &bytes, options.schema, &peek, &decode) else {
                return Err(error);
            };
            let preserved_main = preserve_copy(path, options.max_bytes)?;
            atomic_write(path, &bytes)?;
            Ok(Loaded::Restored {
                save,
                preserved_main,
                error: error.to_string(),
            })
        }
    }
}

/// Copy the current bytes to `<name>.before-restore-<nanos>` with
/// `create_new`, so nothing (including an earlier recovery) is overwritten.
fn preserve_copy(path: &Path, max_bytes: u64) -> Result<PathBuf, SaveError> {
    // Oversized mains are copied in full: read without the limit.
    let old = match read_bounded(path, max_bytes) {
        Ok(bytes) => bytes,
        Err(SaveError::TooLarge { .. }) => {
            std::fs::read(path).map_err(|e| SaveError::io(path, e))?
        }
        Err(e) => return Err(e),
    };
    let kept = sibling(path, &format!(".before-restore-{}", nanos()));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&kept)
        .map_err(|e| SaveError::io(&kept, e))?;
    file.write_all(&old)
        .and_then(|()| file.sync_all())
        .map_err(|e| SaveError::io(&kept, e))?;
    Ok(kept)
}

/// Write `bytes` to `path`, first rotating the current valid file into
/// `<name>.bak`.
///
/// - No current file: plain [`atomic_write`].
/// - Current file fails `is_valid`: [`SaveError::RefusedOverwrite`]; nothing
///   is written (the player may still recover it).
/// - Existing backup fails `is_valid`: it is quarantined, not overwritten.
///
/// Both steps are atomic replaces. A crash between them leaves the old main
/// and a backup equal to it, which is safe.
pub fn atomic_write_with_backup(
    path: &Path,
    bytes: &[u8],
    max_bytes: u64,
    is_valid: impl Fn(&[u8]) -> bool,
) -> Result<(), SaveError> {
    let current = match read_bounded(path, max_bytes) {
        Ok(current) => Some(current),
        Err(SaveError::Missing(_)) => None,
        Err(SaveError::TooLarge { path, limit }) => {
            return Err(SaveError::RefusedOverwrite {
                path,
                reason: format!("exceeds {limit} bytes"),
            });
        }
        Err(e) => return Err(e),
    };
    if let Some(current) = current {
        if !is_valid(&current) {
            return Err(SaveError::RefusedOverwrite {
                path: path.to_path_buf(),
                reason: "current file does not validate".into(),
            });
        }
        let backup = backup_path(path);
        match read_bounded(&backup, max_bytes) {
            Ok(old) if !is_valid(&old) => {
                quarantine(&backup)?;
            }
            Err(SaveError::TooLarge { .. }) => {
                quarantine(&backup)?;
            }
            Ok(_) | Err(SaveError::Missing(_)) => {}
            Err(e) => return Err(e),
        }
        atomic_write(&backup, &current)?;
    }
    atomic_write(path, bytes)
}
