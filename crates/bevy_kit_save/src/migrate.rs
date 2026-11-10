//! Versioned load: peek the schema, reject future/too-old schemas, hand the
//! bytes to the product's per-version decoder.

use crate::atomic::{DEFAULT_MAX_BYTES, read_bounded};
use crate::error::SaveError;
use std::path::Path;

/// Schemas this build can read. `current` is what this build writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schema {
    /// Oldest on-disk schema that can still be migrated.
    pub min: u32,
    /// Schema this build writes. Anything newer is [`SaveError::TooNew`].
    pub current: u32,
}

/// Options for [`load_with_migration`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoadOptions {
    pub schema: Schema,
    /// Size limit; larger files are [`SaveError::TooLarge`].
    pub max_bytes: u64,
}

impl LoadOptions {
    pub fn new(min: u32, current: u32) -> Self {
        Self {
            schema: Schema { min, current },
            max_bytes: DEFAULT_MAX_BYTES,
        }
    }

    pub fn max_bytes(mut self, max_bytes: u64) -> Self {
        self.max_bytes = max_bytes;
        self
    }
}

/// A decoded save plus the schema it had on disk, so hosts can hydrate
/// legacy-only defaults (relic-seeker `read_save_with_schema`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Migrated<T> {
    pub value: T,
    pub original_schema: u32,
}

impl<T> Migrated<T> {
    /// Whether the file was written by an older schema than `current`.
    pub fn was_migrated(&self, schema: Schema) -> bool {
        self.original_schema < schema.current
    }
}

/// Decode bytes already in memory. `peek` reads only the schema number from
/// the header; `decode(schema, bytes)` is the migration hook that turns any
/// supported schema into the current in-memory type (step v1 -> v2 -> ...
/// inside it as the product prefers). Errors from either closure become
/// [`SaveError::Corrupt`].
pub fn migrate_bytes<T>(
    path: &Path,
    bytes: &[u8],
    schema: Schema,
    peek: impl FnOnce(&[u8]) -> Result<u32, String>,
    decode: impl FnOnce(u32, &[u8]) -> Result<T, String>,
) -> Result<Migrated<T>, SaveError> {
    let corrupt = |reason: String| SaveError::Corrupt {
        path: path.to_path_buf(),
        reason,
    };
    let found = peek(bytes).map_err(corrupt)?;
    if found > schema.current {
        return Err(SaveError::TooNew {
            path: path.to_path_buf(),
            found,
            current: schema.current,
        });
    }
    if found < schema.min {
        return Err(SaveError::TooOld {
            path: path.to_path_buf(),
            found,
            min: schema.min,
        });
    }
    let value = decode(found, bytes).map_err(corrupt)?;
    Ok(Migrated {
        value,
        original_schema: found,
    })
}

/// Read `path` (bounded) and run [`migrate_bytes`]. Never modifies the file.
pub fn load_with_migration<T>(
    path: &Path,
    options: LoadOptions,
    peek: impl FnOnce(&[u8]) -> Result<u32, String>,
    decode: impl FnOnce(u32, &[u8]) -> Result<T, String>,
) -> Result<Migrated<T>, SaveError> {
    let bytes = read_bounded(path, options.max_bytes)?;
    migrate_bytes(path, &bytes, options.schema, peek, decode)
}
