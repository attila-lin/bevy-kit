//! Format-agnostic save file layer. No Bevy dependency.
//!
//! Extracted from the intersection of cyber-xiuxian-factory (#102, #125:
//! `save.rs`, `save_backup.rs`) and relic-seeker (#4, #20: `relic_save`
//! `atomic.rs`, `migrate.rs`). Serializers (binary, JSON, RON) and
//! game-specific validation stay in the products; this crate only moves bytes
//! safely and calls product hooks.
//!
//! - [`atomic_write`]: unique sibling temp + fsync + rename + directory fsync.
//! - [`load_with_migration`]: bounded read, schema peek, reject future /
//!   too-old schemas, per-version decode hook.
//! - [`load_or_recover`]: the same, plus a [`Recovery`] policy for corrupt
//!   files (error, quarantine, or restore `.bak`). Future-schema files are
//!   never quarantined or overwritten.
//! - [`atomic_write_with_backup`]: optional `.bak` rotation that refuses to
//!   overwrite an invalid current file.

mod atomic;
mod error;
mod migrate;
mod recover;

pub use atomic::{DEFAULT_MAX_BYTES, atomic_write, quarantine, read_bounded, sibling};
pub use error::SaveError;
pub use migrate::{LoadOptions, Migrated, Schema, load_with_migration, migrate_bytes};
pub use recover::{Loaded, Recovery, atomic_write_with_backup, backup_path, load_or_recover};

#[cfg(test)]
mod tests;
