//! Atomic replace: unique sibling temp file, fsync, rename, fsync directory.

use crate::error::SaveError;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);

/// Default size limit for [`read_bounded`] callers (8 MiB, as in
/// cyber-xiuxian-factory).
pub const DEFAULT_MAX_BYTES: u64 = 8 * 1024 * 1024;

pub(crate) fn nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
}

pub(crate) fn check_target(path: &Path) -> Result<(), SaveError> {
    if path.file_name().is_none() || path.extension().is_some_and(|e| e == "tmp") {
        return Err(SaveError::InvalidTarget(path.to_path_buf()));
    }
    Ok(())
}

/// Path with `suffix` appended to the full file name (`slot.ron` +
/// `.bak` -> `slot.ron.bak`).
pub fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(suffix);
    path.with_file_name(name)
}

fn create_temp(path: &Path) -> Result<(PathBuf, File), SaveError> {
    let stamp = nanos();
    for _ in 0..64 {
        let id = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temp = sibling(path, &format!(".{}.{stamp}.{id}.tmp", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => return Ok((temp, file)),
            // A collision never authorises replacing someone else's file.
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(SaveError::io(&temp, e)),
        }
    }
    Err(SaveError::io(
        path,
        io::Error::new(io::ErrorKind::AlreadyExists, "no free temp file name"),
    ))
}

/// Replace `path` with `bytes` so a crash leaves either the old file or the
/// new file, never a torn one.
///
/// Writes a unique sibling `<name>.<pid>.<nanos>.<n>.tmp` created with
/// `create_new`, `sync_all`s it, closes it, renames it over `path`, then
/// best-effort `sync_all`s the parent directory so the rename is durable on
/// Linux. On any failure the temp file this call created is removed and the
/// destination is untouched. Parent directories are created. A `.tmp`
/// target is refused.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<(), SaveError> {
    atomic_write_with(path, bytes, |from, to| fs::rename(from, to))
}

pub(crate) fn atomic_write_with(
    path: &Path,
    bytes: &[u8],
    replace: impl FnOnce(&Path, &Path) -> io::Result<()>,
) -> Result<(), SaveError> {
    check_target(path)?;
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty());
    if let Some(parent) = parent {
        fs::create_dir_all(parent).map_err(|e| SaveError::io(parent, e))?;
    }
    let (temp, mut file) = create_temp(path)?;
    let written = file.write_all(bytes).and_then(|()| file.sync_all());
    // Close before rename or cleanup (Windows needs this; harmless on Unix).
    drop(file);
    let result = written.and_then(|()| replace(&temp, path));
    if let Err(e) = result {
        let _ = fs::remove_file(&temp);
        return Err(SaveError::io(path, e));
    }
    if let Some(dir) = parent.and_then(|p| File::open(p).ok()) {
        let _ = dir.sync_all();
    }
    Ok(())
}

/// Read a whole file, failing with [`SaveError::TooLarge`] past `max_bytes`
/// (reads at most one byte past the limit, even if the file grows) and with
/// [`SaveError::Missing`] when it does not exist.
pub fn read_bounded(path: &Path, max_bytes: u64) -> Result<Vec<u8>, SaveError> {
    let file = File::open(path).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            SaveError::Missing(path.to_path_buf())
        } else {
            SaveError::io(path, e)
        }
    })?;
    let mut bytes = Vec::new();
    file.take(max_bytes.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|e| SaveError::io(path, e))?;
    if bytes.len() as u64 > max_bytes {
        return Err(SaveError::TooLarge {
            path: path.to_path_buf(),
            limit: max_bytes,
        });
    }
    Ok(bytes)
}

/// Move an unreadable file aside to `<name>.corrupt-<nanos>` so it is kept
/// for inspection. Never overwrites an existing file.
pub fn quarantine(path: &Path) -> Result<PathBuf, SaveError> {
    let moved = sibling(path, &format!(".corrupt-{}", nanos()));
    if moved.symlink_metadata().is_ok() {
        return Err(SaveError::io(
            &moved,
            io::Error::new(io::ErrorKind::AlreadyExists, "quarantine target exists"),
        ));
    }
    fs::rename(path, &moved).map_err(|e| SaveError::io(path, e))?;
    Ok(moved)
}
