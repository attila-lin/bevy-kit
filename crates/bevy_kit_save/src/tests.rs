//! Temp-dir tests. Test format: `v<schema>:<payload>`; schema 1 payloads are
//! upper-cased by the migration, schema 2 is current.

use super::atomic::atomic_write_with;
use super::*;
use std::fs;
use std::io;
use std::path::Path;

const OPTS: LoadOptions = LoadOptions {
    schema: Schema { min: 1, current: 2 },
    max_bytes: 64,
};

fn peek(bytes: &[u8]) -> Result<u32, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let (head, _) = text.split_once(':').ok_or("no header")?;
    head.strip_prefix('v')
        .ok_or("bad header")?
        .parse()
        .map_err(|e: std::num::ParseIntError| e.to_string())
}

fn decode(schema: u32, bytes: &[u8]) -> Result<String, String> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let body = text.split_once(':').map(|(_, b)| b).ok_or("no body")?;
    if body.is_empty() {
        return Err("empty body".into());
    }
    Ok(match schema {
        1 => body.to_uppercase(),
        _ => body.to_owned(),
    })
}

fn valid(bytes: &[u8]) -> bool {
    peek(bytes).and_then(|s| decode(s, bytes)).is_ok()
}

fn names(dir: &Path) -> Vec<String> {
    let mut v: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    v.sort();
    v
}

#[test]
fn atomic_write_replaces_and_leaves_no_temp() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested/slot.sav");
    atomic_write(&path, b"v2:one").unwrap();
    atomic_write(&path, b"v2:two").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"v2:two");
    assert_eq!(names(path.parent().unwrap()), vec!["slot.sav"]);
}

#[test]
fn crash_before_rename_keeps_old_file_and_removes_temp() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    atomic_write(&path, b"v2:old").unwrap();
    let err = atomic_write_with(&path, b"v2:new", |_, _| {
        Err(io::Error::other("simulated crash before rename"))
    })
    .unwrap_err();
    assert!(matches!(err, SaveError::Io { .. }));
    assert_eq!(fs::read(&path).unwrap(), b"v2:old");
    assert_eq!(names(dir.path()), vec!["slot.sav"]);
}

#[test]
fn stale_temp_from_a_killed_writer_is_ignored_by_load() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    atomic_write(&path, b"v2:good").unwrap();
    // A process killed after write but before rename leaves only a temp.
    fs::write(dir.path().join("slot.sav.999.1.0.tmp"), b"v2:to").unwrap();
    let loaded = load_with_migration(&path, OPTS, peek, decode).unwrap();
    assert_eq!(loaded.value, "good");
}

#[test]
fn simultaneous_writers_leave_one_complete_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    std::thread::scope(|s| {
        for b in 0..8_u8 {
            let path = &path;
            s.spawn(move || atomic_write(path, &vec![b'a' + b; 4096]).unwrap());
        }
    });
    let data = fs::read(&path).unwrap();
    assert_eq!(data.len(), 4096);
    assert!(data.iter().all(|x| *x == data[0]));
    assert_eq!(names(dir.path()), vec!["slot.sav"]);
}

#[test]
fn refuses_tmp_target_and_failed_rename_onto_directory() {
    let dir = tempfile::tempdir().unwrap();
    assert!(matches!(
        atomic_write(&dir.path().join("x.tmp"), b"v2:a"),
        Err(SaveError::InvalidTarget(_))
    ));
    let path = dir.path().join("slot.sav");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("keep"), b"k").unwrap();
    assert!(atomic_write(&path, b"v2:a").is_err());
    assert_eq!(fs::read(path.join("keep")).unwrap(), b"k");
    assert_eq!(names(dir.path()), vec!["slot.sav"]);
}

#[test]
fn migration_hook_reports_original_schema() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    fs::write(&path, b"v1:old").unwrap();
    let m = load_with_migration(&path, OPTS, peek, decode).unwrap();
    assert_eq!(m.value, "OLD");
    assert_eq!(m.original_schema, 1);
    assert!(m.was_migrated(OPTS.schema));
}

#[test]
fn future_and_too_old_schemas_are_errors_and_untouched_by_every_policy() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    fs::write(backup_path(&path), b"v2:bak").unwrap();
    for (bytes, future) in [(&b"v9:new"[..], true), (&b"v0:ancient"[..], false)] {
        fs::write(&path, bytes).unwrap();
        for policy in [Recovery::Error, Recovery::Quarantine, Recovery::Backup] {
            let err = load_or_recover(&path, OPTS, policy, peek, decode).unwrap_err();
            if future {
                assert!(matches!(err, SaveError::TooNew { found: 9, .. }), "{err}");
            } else {
                assert!(matches!(err, SaveError::TooOld { found: 0, .. }), "{err}");
            }
            assert_eq!(fs::read(&path).unwrap(), bytes);
        }
    }
    assert_eq!(names(dir.path()), vec!["slot.sav", "slot.sav.bak"]);
}

#[test]
fn missing_file_is_a_new_game() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    let loaded = load_or_recover(&path, OPTS, Recovery::Backup, peek, decode).unwrap();
    assert_eq!(loaded, Loaded::Missing);
    assert!(matches!(
        load_with_migration(&path, OPTS, peek, decode),
        Err(SaveError::Missing(_))
    ));
}

#[test]
fn corrupt_file_with_error_policy_is_left_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    fs::write(&path, b"garbage").unwrap();
    let err = load_or_recover(&path, OPTS, Recovery::Error, peek, decode).unwrap_err();
    assert!(err.is_corrupt());
    assert_eq!(fs::read(&path).unwrap(), b"garbage");
}

#[test]
fn corrupt_and_oversized_files_are_quarantined_not_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    for bytes in [b"v2:".to_vec(), vec![b'x'; 65]] {
        fs::write(&path, &bytes).unwrap();
        let Loaded::Quarantined { moved_to, .. } =
            load_or_recover(&path, OPTS, Recovery::Quarantine, peek, decode).unwrap()
        else {
            panic!("expected quarantine");
        };
        assert!(!path.exists());
        assert_eq!(fs::read(&moved_to).unwrap(), bytes);
        assert!(
            moved_to
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("slot.sav.corrupt-")
        );
    }
}

#[test]
fn backup_policy_restores_bak_and_preserves_the_bad_main() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    fs::write(&path, b"torn").unwrap();
    fs::write(backup_path(&path), b"v1:bak").unwrap();
    let Loaded::Restored {
        save,
        preserved_main,
        ..
    } = load_or_recover(&path, OPTS, Recovery::Backup, peek, decode).unwrap()
    else {
        panic!("expected restore");
    };
    assert_eq!(save.value, "BAK");
    assert_eq!(save.original_schema, 1);
    assert_eq!(fs::read(&path).unwrap(), b"v1:bak");
    assert_eq!(fs::read(&preserved_main).unwrap(), b"torn");
}

#[test]
fn backup_policy_with_bad_backup_touches_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    fs::write(&path, b"torn").unwrap();
    fs::write(backup_path(&path), b"also torn").unwrap();
    let err = load_or_recover(&path, OPTS, Recovery::Backup, peek, decode).unwrap_err();
    assert!(err.is_corrupt());
    assert_eq!(names(dir.path()), vec!["slot.sav", "slot.sav.bak"]);
}

#[test]
fn write_with_backup_rotates_refuses_invalid_and_quarantines_bad_bak() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("slot.sav");
    atomic_write_with_backup(&path, b"v2:a", 64, valid).unwrap();
    assert!(!backup_path(&path).exists());
    atomic_write_with_backup(&path, b"v2:b", 64, valid).unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"v2:b");
    assert_eq!(fs::read(backup_path(&path)).unwrap(), b"v2:a");

    fs::write(backup_path(&path), b"junk").unwrap();
    atomic_write_with_backup(&path, b"v2:c", 64, valid).unwrap();
    assert_eq!(fs::read(backup_path(&path)).unwrap(), b"v2:b");
    assert!(
        names(dir.path())
            .iter()
            .any(|n| n.starts_with("slot.sav.bak.corrupt-"))
    );

    fs::write(&path, b"junk").unwrap();
    let err = atomic_write_with_backup(&path, b"v2:d", 64, valid).unwrap_err();
    assert!(matches!(err, SaveError::RefusedOverwrite { .. }));
    assert_eq!(fs::read(&path).unwrap(), b"junk");
    assert_eq!(fs::read(backup_path(&path)).unwrap(), b"v2:b");
}
