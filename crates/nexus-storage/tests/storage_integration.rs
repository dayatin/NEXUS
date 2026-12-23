//! Integration tests for `nexus-storage` canonical SQLite WAL engine.

use nexus_domain::Availability;
use nexus_kernel::RootId;
use nexus_storage::NexusStore;
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn sample_root(id: &str) -> StorageRootRecord {
    StorageRootRecord {
        id: RootId(id.into()),
        label: "Primary Docs".into(),
        canonical_uri: "file:///docs".into(),
        volume_uuid: Some("vol-123".into()),
        availability: Availability::Online,
        sync_enabled: false,
        created_at_ms: 1_000,
    }
}

#[test]
fn migration_creates_all_19_tables_and_is_idempotent() {
    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    assert_eq!(store.schema_version().expect("version"), 2);
    let tables = store.table_names().expect("tables");
    assert_eq!(tables.len(), 19, "tables: {tables:?}");
    for expected in [
        "storage_roots",
        "files",
        "file_identities",
        "file_hashes",
        "tags",
        "file_tags",
        "collections",
        "chunks",
        "kg_entities",
        "kg_edges",
        "jobs",
        "edit_sessions",
        "consent_grants",
        "audit_log",
        "sync_devices",
        "sync_state",
        "search_outbox",
        "schema_migrations",
        "hidden_folders",
    ] {
        assert!(tables.contains(&expected.to_string()), "missing {expected}");
    }
    assert_eq!(store.migrate(2_000).expect("re-migrate"), 2);
    assert!(store.integrity_check().expect("integrity"));
}

#[test]
fn hidden_folders_persist_reject_traversal_and_match_ancestors() {
    use nexus_storage::hidden_folders::is_folder_or_ancestor_hidden;
    use std::collections::HashSet;

    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    store.upsert_root(&sample_root("r1")).expect("root");

    assert!(
        store
            .hide_folder("r1", "../escape", "user_hidden", 10)
            .is_err()
    );
    let rec = store
        .hide_folder("r1", r"WhatsApp\Statuses\", "user_hidden", 1_500)
        .expect("hide");
    assert_eq!(rec.rel_path, "WhatsApp/Statuses");

    let list = store.list_hidden_folders().expect("list");
    assert_eq!(list.len(), 1);
    let set: HashSet<(String, String)> =
        list.into_iter().map(|h| (h.root_id, h.rel_path)).collect();
    assert!(is_folder_or_ancestor_hidden(
        "r1",
        "WhatsApp/Statuses",
        &set
    ));
    assert!(is_folder_or_ancestor_hidden(
        "r1",
        "WhatsApp/Statuses/Sub",
        &set
    ));
    assert!(!is_folder_or_ancestor_hidden("r1", "WhatsApp/Media", &set));
    assert!(!is_folder_or_ancestor_hidden(
        "r2",
        "WhatsApp/Statuses",
        &set
    ));

    assert!(
        store
            .unhide_folder("r1", "WhatsApp/Statuses")
            .expect("unhide")
    );
    assert!(
        !store
            .unhide_folder("r1", "WhatsApp/Statuses")
            .expect("unhide again")
    );
    assert!(store.list_hidden_folders().expect("empty").is_empty());
}

#[test]
fn unicode_nfc_normalization_and_atomic_outbox_work() {
    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    store.upsert_root(&sample_root("r1")).expect("root");

    // NFD "cafe\u{0301}" should normalize to NFC "café" in display_name_nfc.
    let (fid, gen1) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "Notes/cafe\u{0301}_年度报告.md".into(),
                display_name: "cafe\u{0301}_年度报告.md".into(),
                ext: "md".into(),
                mime: "text/markdown".into(),
                size_bytes: 512,
                mtime_ms: 1_001,
                ctime_ms: Some(1_000),
                availability: Availability::Online,
            },
            1_002,
        )
        .expect("insert");
    assert_eq!(gen1, 1);
    assert_eq!(
        store.display_name_nfc(fid).expect("nfc").as_deref(),
        Some("café_年度报告.md")
    );

    // Update increments generation & enqueues second outbox entry.
    let (fid2, gen2) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "Notes/cafe\u{0301}_年度报告.md".into(),
                display_name: "cafe\u{0301}_年度报告.md".into(),
                ext: "md".into(),
                mime: "text/markdown".into(),
                size_bytes: 1024,
                mtime_ms: 1_005,
                ctime_ms: Some(1_000),
                availability: Availability::Online,
            },
            1_006,
        )
        .expect("update");
    assert_eq!(fid2, fid);
    assert_eq!(gen2, 2);

    // Soft-delete emits outbox delete entry.
    assert!(store.mark_file_deleted(fid, 1_010).expect("delete"));
    assert!(store.get_file(fid).expect("get").is_none());

    let pending = store.pending_outbox(10).expect("pending");
    assert_eq!(pending.len(), 3);
    assert_eq!(pending[0].op, "upsert");
    assert_eq!(pending[0].generation, 1);
    assert_eq!(pending[1].op, "upsert");
    assert_eq!(pending[1].generation, 2);
    assert_eq!(pending[2].op, "delete");
    assert_eq!(pending[2].generation, 3);

    let seqs: Vec<i64> = pending.iter().map(|e| e.seq).collect();
    assert_eq!(store.mark_outbox_processed(&seqs, 1_020).expect("mark"), 3);
    assert!(store.pending_outbox(10).expect("empty").is_empty());
}

#[test]
fn root_cascade_audit_log_and_wal_disk_persistence() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_storage_test_{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    let db_path = dir.join("nexus.sqlite");

    let fid = {
        let mut store = NexusStore::open(&db_path, 1_000).expect("open disk");
        store.upsert_root(&sample_root("r1")).expect("root");
        let (fid, _) = store
            .upsert_file(
                &UpsertFileInput {
                    root_id: RootId("r1".into()),
                    rel_path: "تقرير_المشروع.pdf".into(),
                    display_name: "تقرير_المشروع.pdf".into(),
                    ext: "pdf".into(),
                    mime: "application/pdf".into(),
                    size_bytes: 4096,
                    mtime_ms: 1_001,
                    ctime_ms: None,
                    availability: Availability::Online,
                },
                1_002,
            )
            .expect("file");
        store
            .append_audit("user", "add_root", Some("r1"), "ok", None, 1_003)
            .expect("audit");
        fid
    };

    // Reopen persisted WAL DB and verify durability, FK cascade & audit history.
    let mut reopened = NexusStore::open(&db_path, 2_000).expect("reopen");
    assert!(reopened.integrity_check().expect("integrity"));
    let f = reopened
        .get_file(fid)
        .expect("get")
        .expect("persisted file");
    assert_eq!(f.display_name, "تقرير_المشروع.pdf");
    assert_eq!(reopened.recent_audit(5).expect("audit").len(), 1);
    assert!(
        reopened
            .set_root_availability(&RootId("r1".into()), Availability::OfflineDrive)
            .expect("avail")
    );
    assert_eq!(
        reopened.list_roots().expect("roots")[0].availability,
        Availability::OfflineDrive
    );
    assert!(reopened.remove_root(&RootId("r1".into())).expect("rm root"));
    assert!(reopened.get_file(fid).expect("cascaded").is_none());
    drop(reopened);

    let _ = fs::remove_dir_all(&dir);
}
