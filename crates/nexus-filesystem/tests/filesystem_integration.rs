//! Integration tests for `nexus-filesystem` path safety, discovery, and atomic writes.

use nexus_filesystem::{
    DiscoveryOptions, atomic_write_if_unchanged, discover_root, file_mtime_ms, resolve_within_root,
    validate_relative_path,
};
use nexus_kernel::{CancelToken, NexusErrorCode};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn make_temp_root(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_fs_test_{tag}_{nanos}"));
    fs::create_dir_all(&dir).expect("create temp root");
    dir
}

#[test]
fn path_guard_rejects_traversal_abs_null_and_reserved_windows_names() {
    for bad in [
        "",
        "../secret.txt",
        "docs/../../escape",
        "/etc/passwd",
        "\\windows\\system32",
        "C:/Windows/win.ini",
        "C:relative.txt",
        "bad\0name.txt",
        "CON",
        "docs/nul.txt",
        "COM1.log",
        "lpt9",
        "docs/./file.txt",
    ] {
        assert!(
            validate_relative_path(bad).is_err(),
            "expected rejection for '{bad}'"
        );
    }

    let root = make_temp_root("guard");
    let ok = resolve_within_root(&root, "Docs/年度报告_café.pdf").expect("valid path");
    assert!(ok.to_string_lossy().contains("年度报告_café.pdf"));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn discovery_preserves_unicode_respects_bounds_and_cancel_token() {
    let root = make_temp_root("disc");
    let sub = root.join("sub");
    let deep = sub.join("deep");
    fs::create_dir_all(&deep).expect("mkdir");
    fs::write(root.join("café_🚀.txt"), b"hello").expect("w1");
    fs::write(sub.join("تقرير_المشروع.md"), b"arabic").expect("w2");
    fs::write(deep.join("hidden_deep.log"), b"deep").expect("w3");

    // Depth 1 excludes deep/
    let rep = discover_root(
        &root,
        &DiscoveryOptions {
            max_depth: 1,
            max_entries: 100,
            follow_symlinks: false,
        },
        &CancelToken::new(),
    )
    .expect("discover");
    assert!(!rep.cancelled);
    assert!(!rep.truncated);
    assert_eq!(rep.entries.len(), 2);
    assert!(
        rep.entries
            .iter()
            .any(|e| e.display_name == "تقرير_المشروع.md" && e.ext == "md")
    );
    assert!(rep.entries.iter().any(|e| e.display_name == "café_🚀.txt"));

    // Max entries = 1 truncates cleanly
    let trunc = discover_root(
        &root,
        &DiscoveryOptions {
            max_depth: 5,
            max_entries: 1,
            follow_symlinks: false,
        },
        &CancelToken::new(),
    )
    .expect("trunc");
    assert!(trunc.truncated);
    assert_eq!(trunc.entries.len(), 1);

    // Pre-cancelled token exits immediately
    let tok = CancelToken::new();
    tok.cancel();
    let canc = discover_root(&root, &DiscoveryOptions::default(), &tok).expect("cancel");
    assert!(canc.cancelled);
    assert!(canc.entries.is_empty());

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn atomic_write_commits_cleanly_and_detects_external_conflict() {
    let root = make_temp_root("atomic");
    let target = root.join("note.md");
    fs::write(&target, b"v1").expect("seed");
    let mtime_v1 = file_mtime_ms(&target).expect("mtime");

    // Matching expected_mtime succeeds and leaves no .nexus-tmp-* residue.
    let mtime_v2 = atomic_write_if_unchanged(&root, "note.md", Some(mtime_v1), b"v2-updated")
        .expect("atomic commit");
    assert_eq!(fs::read(&target).expect("read"), b"v2-updated");
    assert!(mtime_v2 >= mtime_v1);

    // Mismatched expected_mtime returns Conflict and preserves v2-updated.
    let stale = mtime_v1.saturating_sub(5_000);
    let err = atomic_write_if_unchanged(&root, "note.md", Some(stale), b"v3-clobber").unwrap_err();
    assert_eq!(err.code, NexusErrorCode::Conflict);
    assert_eq!(fs::read(&target).expect("read"), b"v2-updated");

    // Confirm zero stray temp files left behind.
    let temps: Vec<_> = fs::read_dir(&root)
        .expect("readdir")
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(".nexus-tmp-"))
        .collect();
    assert!(temps.is_empty(), "leftover temp files: {temps:?}");

    let _ = fs::remove_dir_all(&root);
}
