//! Integration tests for `nexus-api` `EngineSession` Slice 1 (`S2-P2.2-01`).

use nexus_api::{BrowseRequest, EngineSession, PageRequest};
use nexus_kernel::NexusErrorCode;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus-api-{tag}-{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn engine_slice1_full_lifecycle_roots_index_browse_safe_ops_and_audit() {
    let base = temp_dir("slice1");
    let root = base.join("docs_root");
    fs::create_dir_all(root.join("sub")).expect("mkdir sub");
    fs::write(root.join("notes.txt"), "hello nexus").expect("write notes");
    fs::write(root.join("sub").join("تقرير_المشروع.md"), "# Arabic").expect("write arabic");

    let db_path = base.join("nexus.sqlite");
    let mut engine = EngineSession::open(&db_path).expect("open engine");
    assert!(engine.integrity_check().expect("integrity"));
    assert!(engine.schema_version().expect("version") >= 1);

    let added = engine.add_root("r1", "Docs", &root).expect("add root");
    assert_eq!(added.id, "r1");
    assert_eq!(engine.list_roots().expect("list roots").len(), 1);

    // Real incremental indexing
    let rep1 = engine.index_root("r1", true, None).expect("index 1");
    assert_eq!(rep1.indexed, 2);
    assert_eq!(rep1.unchanged, 0);
    assert!(!rep1.cancelled);

    let rep2 = engine.index_root("r1", true, None).expect("index 2");
    assert_eq!(rep2.indexed, 0);
    assert_eq!(rep2.unchanged, 2);

    // Paginated directory listing (dirs first, traversal blocked)
    let page = engine
        .list_directory(
            "r1",
            "",
            PageRequest {
                limit: 10,
                offset: 0,
            },
        )
        .expect("list dir");
    assert_eq!(page.total, 2);
    assert!(page.entries[0].is_dir);
    assert_eq!(page.entries[0].name, "sub");
    assert!(!page.entries[1].is_dir);

    let err = engine
        .list_directory("r1", "../outside", PageRequest::default())
        .expect_err("must block traversal");
    assert_eq!(err.code, NexusErrorCode::PermissionDenied);

    // Browse + stat
    let md_files = engine
        .browse_files(&BrowseRequest {
            ext: Some("md".to_owned()),
            page: PageRequest {
                limit: 10,
                offset: 0,
            },
            ..BrowseRequest::default()
        })
        .expect("browse md");
    assert_eq!(md_files.len(), 1);
    assert_eq!(md_files[0].display_name, "تقرير_المشروع.md");
    assert!(engine.stat_file(md_files[0].id.0).expect("stat").is_some());

    // Safe rename/copy/move + no-clobber conflict + audit log
    let copied = engine
        .copy_file("r1", "notes.txt", "notes_copy.txt")
        .expect("copy");
    assert_eq!(copied.size_bytes, 11);
    let conflict = engine
        .copy_file("r1", "notes.txt", "notes_copy.txt")
        .expect_err("must refuse overwrite");
    assert_eq!(conflict.code, NexusErrorCode::Conflict);

    engine
        .rename_file("r1", "notes_copy.txt", "notes_renamed.txt")
        .expect("rename");
    engine
        .move_file("r1", "notes_renamed.txt", "sub/notes_moved.txt")
        .expect("move");
    assert!(root.join("sub").join("notes_moved.txt").is_file());

    // Pre-cancelled op stops cleanly
    engine.cancel_op("job-cancel-1");
    let rep_cancel = engine
        .index_root("r1", true, Some("job-cancel-1"))
        .expect("cancelled index");
    assert!(rep_cancel.cancelled);

    let audit = engine.list_audit_log(20).expect("audit");
    assert!(audit.len() >= 5);
    assert!(engine.diagnostics().completed >= 2);

    // Removing root leaves user files untouched on disk
    assert!(engine.remove_root("r1").expect("remove root"));
    assert!(root.join("notes.txt").is_file());

    drop(engine);
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_volume_discovery_permission_probe_and_root_availability_refresh() {
    use nexus_domain::Availability;

    let base = temp_dir("volumes");
    let root = base.join("removable_sim");
    fs::create_dir_all(&root).expect("mkdir root");

    let mut engine = EngineSession::open_in_memory().expect("open memory");
    let vols = engine.list_volumes();
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    assert!(!vols.is_empty(), "expected local host volume");

    let json = serde_json::to_string(&vols).expect("serialize volumes");
    assert!(json.starts_with('['));

    let ok_perm = engine.probe_root_permissions(&root);
    assert!(ok_perm.exists && ok_perm.is_dir && ok_perm.readable);

    let missing_perm = engine.probe_root_permissions(&base.join("missing"));
    assert!(!missing_perm.exists);
    assert_eq!(missing_perm.reason.as_deref(), Some("not_found"));

    let added = engine.add_root("usb1", "USB", &root).expect("add root");
    assert_eq!(added.availability, Availability::Online);

    // Simulate unmount / disappearance of the folder on disk.
    fs::remove_dir_all(&root).expect("remove dir");
    let refreshed = engine.refresh_root_availability().expect("refresh");
    assert_eq!(refreshed.len(), 1);
    assert_eq!(refreshed[0].availability, Availability::Missing);
    assert_eq!(refreshed[0].created_at_ms, added.created_at_ms);

    let audit = engine.list_audit_log(10).expect("audit");
    assert!(
        audit
            .iter()
            .any(|a| a.action == "root_availability_changed" && a.outcome == "missing")
    );

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_cold_storage_retains_metadata_and_search_when_drive_offline() {
    use nexus_domain::Availability;

    let base = temp_dir("cold-storage");
    let root = base.join("usb_archive");
    fs::create_dir_all(&root).expect("mkdir root");
    fs::write(
        root.join("backup_notes.txt"),
        "cold archive searchable text",
    )
    .expect("write");

    let mut engine = EngineSession::open_in_memory().expect("open");
    engine.open_search_in_ram().expect("search");
    engine
        .add_root("usb-cold", "USB Archive", &root)
        .expect("add");
    assert_eq!(
        engine
            .index_root("usb-cold", true, None)
            .expect("idx")
            .indexed,
        1
    );
    engine.sync_search_outbox(50).expect("sync");
    let fid = engine
        .exact_path_lookup("backup_notes.txt")
        .expect("lookup")
        .expect("fid");

    // Simulate unplugging the removable drive.
    fs::remove_dir_all(&root).expect("unplug");
    let refreshed = engine.refresh_root_availability().expect("refresh offline");
    assert_eq!(refreshed[0].availability, Availability::OfflineDrive);

    // SQLite metadata AND Tantivy search remain completely intact!
    let stat = engine.stat_file(fid).expect("stat").expect("file retained");
    assert_eq!(stat.availability, Availability::OfflineDrive);
    assert_eq!(
        engine
            .exact_path_lookup("backup_notes.txt")
            .expect("still searchable"),
        Some(fid)
    );

    // Reconnect drive -> availability restores to Online cleanly.
    fs::create_dir_all(&root).expect("remount");
    let back = engine.refresh_root_availability().expect("refresh online");
    assert_eq!(back[0].availability, Availability::Online);
    let stat_back = engine.stat_file(fid).expect("stat back").expect("file");
    assert_eq!(stat_back.availability, Availability::Online);

    let _ = fs::remove_dir_all(&base);
}
