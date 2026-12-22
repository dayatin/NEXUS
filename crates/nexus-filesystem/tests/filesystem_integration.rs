//! Integration tests for `nexus-filesystem` path safety, discovery, atomic writes, and safe ops.

use nexus_filesystem::{
    DiscoveryOptions, FileOpKind, atomic_write_if_unchanged, discover_root, file_mtime_ms,
    resolve_within_root, safe_copy, safe_move, safe_rename, validate_relative_path,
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

    let mtime_v2 = atomic_write_if_unchanged(&root, "note.md", Some(mtime_v1), b"v2-updated")
        .expect("atomic commit");
    assert_eq!(fs::read(&target).expect("read"), b"v2-updated");
    assert!(mtime_v2 >= mtime_v1);

    let stale = mtime_v1.saturating_sub(5_000);
    let err = atomic_write_if_unchanged(&root, "note.md", Some(stale), b"v3-clobber").unwrap_err();
    assert_eq!(err.code, NexusErrorCode::Conflict);
    assert_eq!(fs::read(&target).expect("read"), b"v2-updated");

    let temps: Vec<_> = fs::read_dir(&root)
        .expect("readdir")
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with(".nexus-tmp-"))
        .collect();
    assert!(temps.is_empty(), "leftover temp files: {temps:?}");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn safe_rename_copy_move_refuse_overwrite_and_traversal() {
    let root = make_temp_root("safeops");
    fs::write(root.join("orig.txt"), b"payload").expect("seed");

    let cp = safe_copy(&root, "orig.txt", "copy.txt").expect("copy");
    assert_eq!(cp.kind, FileOpKind::Copy);
    assert_eq!(cp.size_bytes, 7);

    let err = safe_copy(&root, "orig.txt", "copy.txt").unwrap_err();
    assert_eq!(err.code, NexusErrorCode::Conflict);

    let esc = safe_move(&root, "orig.txt", "../escape.txt").unwrap_err();
    assert_eq!(esc.code, NexusErrorCode::PermissionDenied);

    let rn = safe_rename(&root, "copy.txt", "renamed.txt").expect("rename");
    assert_eq!(rn.kind, FileOpKind::Rename);
    assert!(!root.join("copy.txt").exists());
    assert!(root.join("renamed.txt").exists());

    let mv = safe_move(&root, "renamed.txt", "sub/moved.txt").expect("move");
    assert_eq!(mv.kind, FileOpKind::Move);
    assert!(root.join("sub/moved.txt").exists());
    assert_eq!(
        fs::read(root.join("sub/moved.txt")).expect("read"),
        b"payload"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn discovery_rejects_file_root_handles_missing_and_preserves_nfc_nfd() {
    let base = make_temp_root("edges");
    let single_file = base.join("not_a_dir.txt");
    fs::write(&single_file, b"x").expect("write");

    let err_file = discover_root(
        &single_file,
        &DiscoveryOptions::default(),
        &CancelToken::new(),
    )
    .expect_err("file root must fail");
    assert_eq!(err_file.code, NexusErrorCode::InvalidArgument);

    let err_missing = discover_root(
        &base.join("unmounted_drive_sim"),
        &DiscoveryOptions::default(),
        &CancelToken::new(),
    )
    .expect_err("missing root must fail");
    assert_eq!(err_missing.code, NexusErrorCode::NotFound);

    // max_entries=1 with 1 file + 1 empty subdir must NOT report false truncation.
    let exact_root = base.join("exact");
    fs::create_dir_all(exact_root.join("empty_sub")).expect("mkdir");
    fs::write(exact_root.join("only.txt"), b"ok").expect("write");
    let exact_rep = discover_root(
        &exact_root,
        &DiscoveryOptions {
            max_depth: 4,
            max_entries: 1,
            follow_symlinks: false,
        },
        &CancelToken::new(),
    )
    .expect("discover exact");
    assert_eq!(exact_rep.entries.len(), 1);
    assert!(!exact_rep.truncated);

    // Unicode NFC & NFD coexistence (`café` composed vs decomposed).
    let uni_root = base.join("unicode");
    fs::create_dir_all(&uni_root).expect("mkdir uni");
    let nfc_name = "caf\u{00E9}.txt";
    let nfd_name = "cafe\u{0301}.txt";
    fs::write(uni_root.join(nfc_name), b"nfc").expect("write nfc");
    fs::write(uni_root.join(nfd_name), b"nfd").expect("write nfd");
    let uni_rep = discover_root(&uni_root, &DiscoveryOptions::default(), &CancelToken::new())
        .expect("discover unicode");
    assert!(uni_rep.entries.iter().any(|e| e.display_name == nfc_name));
    assert!(uni_rep.entries.iter().any(|e| e.display_name == nfd_name));

    #[cfg(windows)]
    {
        let ads_err = validate_relative_path("report.txt:hidden_stream")
            .expect_err("NTFS ADS colon must be rejected on Windows");
        assert_eq!(ads_err.code, NexusErrorCode::InvalidArgument);
    }

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn symlink_or_junction_escape_and_nested_ancestor_are_blocked() {
    let base = make_temp_root("escape");
    let root = base.join("root");
    let outside = base.join("outside");
    fs::create_dir_all(&root).expect("mkdir root");
    fs::create_dir_all(&outside).expect("mkdir outside");
    fs::write(outside.join("secret.txt"), b"top-secret").expect("write secret");

    // Attempt to create a real symlink (Unix) or directory junction/symlink (Windows).
    let link_path = root.join("escape_link");
    let created = {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&outside, &link_path).is_ok()
        }
        #[cfg(windows)]
        {
            if std::os::windows::fs::symlink_dir(&outside, &link_path).is_ok() {
                true
            } else {
                // Fall back to NTFS directory junction (requires zero admin privilege).
                std::process::Command::new("cmd")
                    .args(["/C", "mklink", "/J"])
                    .arg(&link_path)
                    .arg(&outside)
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false)
            }
        }
    };

    if created {
        // Non-existent nested path through escaping link must be rejected!
        let err = resolve_within_root(&root, "escape_link/new_dir/payload.txt")
            .expect_err("must reject intermediate symlink/junction escape");
        assert_eq!(err.code, NexusErrorCode::PermissionDenied);

        // Discovery must NOT leak files from `outside` whether follow_symlinks is false or true.
        for follow in [false, true] {
            let rep = discover_root(
                &root,
                &DiscoveryOptions {
                    max_depth: 5,
                    max_entries: 50,
                    follow_symlinks: follow,
                },
                &CancelToken::new(),
            )
            .expect("discover with escape link");
            assert!(
                !rep.entries.iter().any(|e| e.display_name == "secret.txt"),
                "escape leaked secret.txt (follow_symlinks={follow})"
            );
            assert!(
                !rep.skipped.is_empty(),
                "expected skipped entry for escape link (follow_symlinks={follow})"
            );
        }
    }

    // Remove link before recursive delete so cleanup never follows it.
    let _ = fs::remove_dir(&link_path);
    let _ = fs::remove_file(&link_path);
    let _ = fs::remove_dir_all(&base);
}
