# bevy_kit_save

Format-agnostic save file layer. **No Bevy dependency** (std only). The name
keeps the `bevy_kit_` prefix for discoverability.

Products keep their serializers (binary envelope, RON, JSON), schema structs,
and game validation. This crate moves bytes safely and calls product hooks.

## API

| Function | Behavior | Evidence |
| --- | --- | --- |
| `atomic_write(path, bytes)` | unique sibling `<name>.<pid>.<nanos>.<n>.tmp` via `create_new`, `sync_all`, close, rename, best-effort parent dir `sync_all`; temp removed on failure; `.tmp` targets refused | relic `relic_save/atomic.rs`, cyber `save.rs` `atomic_with_replace` |
| `read_bounded(path, max)` | `Missing` vs `TooLarge` vs `Io`, reads at most `max + 1` bytes | cyber `read_bounded` (8 MiB = `DEFAULT_MAX_BYTES`), relic `Missing` |
| `load_with_migration(path, opts, peek, decode)` | peek schema; `TooNew` / `TooOld` errors; `decode(schema, bytes)` is the migration hook; returns `Migrated { value, original_schema }` | relic `migrate.rs` + `read_save_with_schema` |
| `load_or_recover(path, opts, Recovery, peek, decode)` | policy for corrupt / oversized files only | see below |
| `atomic_write_with_backup(path, bytes, max, is_valid)` | rotate a valid current file into `<name>.bak`; refuse to overwrite an invalid current file; quarantine an invalid backup | cyber `write_with_hooks` + `quarantine_backup` |

`Recovery`:

- `Error`: return the error and leave the file (relic-seeker).
- `Quarantine`: rename to `<name>.corrupt-<nanos>`, return
  `Loaded::Quarantined` so the host can start fresh (cyber backup quarantine).
- `Backup`: load `<name>.bak` through the same migration; keep the bad main
  as `<name>.before-restore-<nanos>` (`create_new`), atomically restore the
  backup bytes (cyber `restore_backup`). Bad backup: error, nothing touched.

Never affected by a policy: missing files (`Loaded::Missing`), future schema
(`TooNew`, kept untouched like cyber's future-version guard), too-old schema,
and I/O errors.

## Install

```toml
bevy_kit_save = { git = "https://github.com/attila-lin/bevy-kit", rev = "<merge sha>", package = "bevy_kit_save" }
```

```rust
use bevy_kit_save::*;

let opts = LoadOptions::new(MIN_SCHEMA, SAVE_SCHEMA);
match load_or_recover(&path, opts, Recovery::Error, peek_schema, decode_any)? {
    Loaded::Ok(m) => hydrate(m.value, m.original_schema),
    Loaded::Missing => new_game(),
    _ => unreachable!("Error policy"),
}
atomic_write(&path, &encode(&save)?)?;
```

## Stays in products

Serializer choice and encoding, schema structs and per-version steps (inside
`decode`), content-version checks, profile locks and legacy-directory import
(cyber `save_session.rs`), slot naming, and the cyber "retain old backup copy
while rotating" detail.

## Tests

```sh
CARGO_BUILD_JOBS=2 cargo test -p bevy_kit_save
```

Temp-dir tests cover overwrite without temp leftovers, simulated crash before
rename, stale temp from a killed writer, concurrent writers, `.tmp` target and
rename-onto-directory refusal, migration schema reporting, future / too-old
untouched by every policy, missing file, error / quarantine / backup
policies, and backup rotation.
