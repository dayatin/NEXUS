//! Integration tests for `nexus-editor`: sessions, undo/redo, conflicts (`EC-11`) & recovery.

use nexus_editor::{
    DEFAULT_MAX_SESSION_BYTES, DEFAULT_MAX_UNDO_HISTORY, EditSession, EditSessionState,
    discard_recovery, load_recovery, recover_session, write_autosave,
};
use nexus_kernel::NexusErrorCode;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_editor_{label}_{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn edit_undo_redo_history_bound_and_atomic_save() {
    let root = temp_dir("undo_save");
    let file = root.join("notes.md");
    fs::write(&file, b"v0").expect("seed");

    let mut s =
        EditSession::open("sess-1", &root, "notes.md", DEFAULT_MAX_SESSION_BYTES, 2).expect("open");
    assert!(!s.is_dirty());
    assert!(!s.can_undo());
    assert_eq!(s.buffer(), b"v0");

    s.apply_edit(b"v1".to_vec());
    s.apply_edit(b"v2".to_vec());
    s.apply_edit(b"v3".to_vec());
    // History cap = 2 -> only v1 and v2 retained on undo stack.
    assert_eq!(s.undo_len(), 2);
    assert!(s.is_dirty());

    assert!(s.undo());
    assert_eq!(s.buffer(), b"v2");
    assert!(s.can_redo());

    // Branching edit clears redo stack.
    s.apply_edit(b"v2b".to_vec());
    assert!(!s.can_redo());
    assert_eq!(s.buffer(), b"v2b");

    // Atomic save updates disk, clears dirty flag, and updates state to Saved.
    s.save(&root).expect("save");
    assert_eq!(s.state(), EditSessionState::Saved);
    assert!(!s.is_dirty());
    assert_eq!(fs::read(&file).expect("read"), b"v2b");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn external_edit_conflict_blocks_overwrite_and_writes_conflict_copy() {
    let root = temp_dir("conflict");
    let file = root.join("docs").join("report.txt");
    fs::create_dir_all(file.parent().unwrap()).expect("mkdir docs");
    fs::write(&file, b"original").expect("seed");

    let mut s = EditSession::open(
        "sess-conflict",
        &root,
        "docs/report.txt",
        DEFAULT_MAX_SESSION_BYTES,
        DEFAULT_MAX_UNDO_HISTORY,
    )
    .expect("open");
    s.apply_edit(b"local-edit".to_vec());

    // Simulate external editor modifying the file on disk.
    fs::write(&file, b"external-change").expect("external write");

    let err = s.save(&root).expect_err("conflict expected");
    assert_eq!(err.code, NexusErrorCode::Conflict);
    assert_eq!(s.state(), EditSessionState::Conflict);
    assert_eq!(s.buffer(), b"local-edit");
    assert_eq!(fs::read(&file).expect("disk untouched"), b"external-change");

    // Save conflict copy preserves both versions cleanly.
    let copy_rel = s
        .save_conflict_copy(&root, "20261222T110000Z")
        .expect("conflict copy");
    assert_eq!(copy_rel, "docs/report (conflict 20261222T110000Z).txt");
    assert_eq!(
        fs::read(root.join(&copy_rel)).expect("read copy"),
        b"local-edit"
    );
    assert_eq!(fs::read(&file).expect("orig intact"), b"external-change");

    // Duplicate conflict copy stamp refused (never silently clobbers).
    assert_eq!(
        s.save_conflict_copy(&root, "20261222T110000Z")
            .expect_err("no clobber")
            .code,
        NexusErrorCode::Conflict
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn autosave_crash_recovery_corruption_and_traversal_guards() {
    let root = temp_dir("recovery");
    let rec_dir = root.join(".nexus_recovery");
    let file = root.join("draft.md");
    fs::write(&file, b"base").expect("seed");

    let mut s = EditSession::open(
        "sess_42",
        &root,
        "draft.md",
        DEFAULT_MAX_SESSION_BYTES,
        DEFAULT_MAX_UNDO_HISTORY,
    )
    .expect("open");
    s.apply_edit(b"unsaved crash draft".to_vec());
    let snap_path = write_autosave(&rec_dir, &s).expect("autosave");
    assert!(snap_path.exists());

    // Clean recovery before external edit -> external_changed_since_open == false.
    let ok = recover_session(&root, &rec_dir, "sess_42", 16).expect("recover clean");
    assert_eq!(ok.session.state(), EditSessionState::Recovered);
    assert_eq!(ok.session.buffer(), b"unsaved crash draft");
    assert!(!ok.external_changed_since_open);

    // Modify disk externally -> recovery flags divergence honestly.
    fs::write(&file, b"modified externally").expect("ext");
    let diverged = recover_session(&root, &rec_dir, "sess_42", 16).expect("recover diverged");
    assert!(diverged.external_changed_since_open);

    // Corrupting recovery snapshot triggers CorruptData.
    let mut raw = fs::read(&snap_path).expect("read snap");
    let last = raw.len() - 1;
    raw[last] ^= 0xAA;
    fs::write(&snap_path, &raw).expect("corrupt snap");
    assert_eq!(
        load_recovery(&rec_dir, "sess_42")
            .expect_err("corrupt expected")
            .code,
        NexusErrorCode::CorruptData
    );

    // Discarding removes snapshot cleanly.
    assert!(discard_recovery(&rec_dir, "sess_42").expect("discard"));
    assert!(!discard_recovery(&rec_dir, "sess_42").expect("discard idempotent"));

    // Path traversal rejected on open (PermissionDenied) and recovery session ID (InvalidArgument).
    assert_eq!(
        EditSession::open("bad", &root, "../escape.txt", 1024, 4)
            .expect_err("traversal")
            .code,
        NexusErrorCode::PermissionDenied
    );
    assert_eq!(
        load_recovery(&rec_dir, "../bad").expect_err("bad sid").code,
        NexusErrorCode::InvalidArgument
    );

    let _ = fs::remove_dir_all(&root);
}
