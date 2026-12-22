//! End-to-end integration tests for `nexus-indexer` + `nexus-metadata` + `nexus-filesystem` + `nexus-storage`.

use nexus_events::{DomainEvent, EventBus};
use nexus_indexer::{IndexOptions, index_storage_root};
use nexus_kernel::{CancelToken, RootId};
use nexus_storage::NexusStore;
use std::fs;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

struct Bus(Mutex<Vec<DomainEvent>>);
impl EventBus for Bus {
    fn publish(&self, event: DomainEvent) {
        if let Ok(mut g) = self.0.lock() {
            g.push(event);
        }
    }
}

#[test]
fn end_to_end_index_dedup_incremental_reconcile_and_cancel_safety() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let root = std::env::temp_dir().join(format!("nexus_idx_test_{nanos}"));
    fs::create_dir_all(&root).expect("mkdir");
    // Two exact duplicates with different names (including Unicode) + one misnamed PNG
    fs::write(root.join("café.txt"), b"identical-payload-123").expect("w1");
    fs::write(root.join("年度报告_copy.txt"), b"identical-payload-123").expect("w2");
    fs::write(root.join("disguised.bin"), b"\x89PNG\r\n\x1a\nfakebody").expect("w3");

    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    let bus = Bus(Mutex::new(Vec::new()));
    let rid = RootId("r-main".into());

    // 1. Initial full scan
    let rep1 = index_storage_root(
        &mut store,
        &rid,
        "Main",
        &root,
        &IndexOptions::default(),
        &CancelToken::new(),
        1_000,
        Some(&bus),
    )
    .expect("scan 1");
    assert_eq!(rep1.indexed, 3);
    assert_eq!(rep1.unchanged, 0);
    assert_eq!(rep1.removed, 0);
    assert!(!rep1.cancelled);

    // Verify magic-byte MIME override persisted in SQLite
    let files = store.list_active_files_for_root(&rid).expect("list");
    let png_id = files
        .iter()
        .find(|(_, rel, _, _)| rel == "disguised.bin")
        .expect("png")
        .0;
    assert_eq!(
        store.get_file(png_id).expect("get").expect("some").mime,
        "image/png"
    );

    // Verify exact duplicate detection via SHA-256
    let dups = store.find_duplicate_hashes("sha256").expect("dups");
    assert_eq!(dups.len(), 1);
    assert_eq!(dups[0].len(), 2);

    let outbox1 = store.pending_outbox(20).expect("outbox1");
    assert_eq!(outbox1.len(), 3);
    let seqs: Vec<i64> = outbox1.iter().map(|e| e.seq).collect();
    store.mark_outbox_processed(&seqs, 1_100).expect("drain");

    // 2. Unchanged re-scan emits zero redundant outbox churn
    let rep2 = index_storage_root(
        &mut store,
        &rid,
        "Main",
        &root,
        &IndexOptions::default(),
        &CancelToken::new(),
        1_200,
        None,
    )
    .expect("scan 2");
    assert_eq!(rep2.indexed, 0);
    assert_eq!(rep2.unchanged, 3);
    assert_eq!(rep2.removed, 0);
    assert!(store.pending_outbox(10).expect("empty").is_empty());

    // 3. Cancelled scan MUST NOT falsely mark unseen files deleted
    let cancel = CancelToken::new();
    cancel.cancel();
    let rep_cancel = index_storage_root(
        &mut store,
        &rid,
        "Main",
        &root,
        &IndexOptions::default(),
        &cancel,
        1_300,
        None,
    )
    .expect("cancel scan");
    assert!(rep_cancel.cancelled);
    assert_eq!(rep_cancel.removed, 0);
    assert_eq!(
        store
            .list_active_files_for_root(&rid)
            .expect("still 3")
            .len(),
        3
    );

    // 4. Modify one file + remove another -> exact upsert + delete outbox reconciliation
    fs::write(root.join("café.txt"), b"updated-content-longer-bytes").expect("mod");
    fs::remove_file(root.join("年度报告_copy.txt")).expect("rm");
    let rep3 = index_storage_root(
        &mut store,
        &rid,
        "Main",
        &root,
        &IndexOptions::default(),
        &CancelToken::new(),
        2_000,
        Some(&bus),
    )
    .expect("scan 3");
    assert_eq!(rep3.indexed, 1);
    assert_eq!(rep3.unchanged, 1);
    assert_eq!(rep3.removed, 1);

    let outbox3 = store.pending_outbox(10).expect("outbox3");
    assert_eq!(outbox3.len(), 2);
    assert!(outbox3.iter().any(|e| e.op == "upsert"));
    assert!(outbox3.iter().any(|e| e.op == "delete"));
    assert!(
        store
            .find_duplicate_hashes("sha256")
            .expect("no dups")
            .is_empty()
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn bug_008_index_storage_root_preserves_existing_root_metadata() {
    let root = std::env::temp_dir().join(format!(
        "nexus-idx-meta-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("mkdir");
    fs::write(root.join("a.txt"), b"hello").expect("write");

    let mut store = NexusStore::open_in_memory(100).expect("store");
    let rid = RootId("r-preserve".into());
    store
        .upsert_root(&nexus_storage::repo::StorageRootRecord {
            id: rid.clone(),
            label: "SyncRoot".into(),
            canonical_uri: root.to_string_lossy().into_owned(),
            volume_uuid: Some("VOL-ABC-123".into()),
            availability: nexus_domain::Availability::Online,
            sync_enabled: true,
            created_at_ms: 42,
        })
        .expect("seed root");

    index_storage_root(
        &mut store,
        &rid,
        "SyncRoot",
        &root,
        &IndexOptions::default(),
        &CancelToken::new(),
        9_999,
        None,
    )
    .expect("reindex");

    let after = store
        .list_roots()
        .expect("list roots")
        .into_iter()
        .find(|r| r.id == rid)
        .expect("root exists");
    assert_eq!(after.volume_uuid.as_deref(), Some("VOL-ABC-123"));
    assert!(after.sync_enabled);
    assert_eq!(after.created_at_ms, 42);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn rename_and_move_preserve_file_id_and_attached_tags() {
    let root = std::env::temp_dir().join(format!(
        "nexus-idx-rename-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    fs::create_dir_all(root.join("archive")).expect("mkdir");
    let orig = root.join("notes.txt");
    fs::write(&orig, b"unique-project-notes-payload").expect("write");

    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    let rid = RootId("r-rename".into());
    let opts = IndexOptions::default();

    let rep1 = index_storage_root(
        &mut store,
        &rid,
        "RenameRoot",
        &root,
        &opts,
        &CancelToken::new(),
        1_000,
        None,
    )
    .expect("scan 1");
    assert_eq!(rep1.indexed, 1);

    let initial_id = store.list_active_files_for_root(&rid).expect("list")[0].0;
    store
        .attach_tag(initial_id, "important", "manual", 1.0)
        .expect("attach tag");
    let seqs: Vec<i64> = store
        .pending_outbox(10)
        .expect("outbox")
        .iter()
        .map(|e| e.seq)
        .collect();
    store.mark_outbox_processed(&seqs, 1_060).expect("drain");

    // Move + rename file outside NEXUS.
    fs::rename(&orig, root.join("archive").join("notes_moved.txt")).expect("rename");

    let rep2 = index_storage_root(
        &mut store,
        &rid,
        "RenameRoot",
        &root,
        &opts,
        &CancelToken::new(),
        2_000,
        None,
    )
    .expect("scan 2");
    assert_eq!(rep2.renamed, 1);
    assert_eq!(rep2.indexed, 0);
    assert_eq!(rep2.removed, 0);

    let after = store.list_active_files_for_root(&rid).expect("list after");
    assert_eq!(after.len(), 1);
    assert_eq!(after[0].0, initial_id, "file_id MUST survive rename/move");
    assert_eq!(after[0].1, "archive/notes_moved.txt");
    assert_eq!(
        store.list_tags_for_file(initial_id).expect("tags"),
        vec!["important".to_string()]
    );

    let outbox2 = store.pending_outbox(10).expect("outbox2");
    assert_eq!(outbox2.len(), 1);
    assert_eq!(outbox2[0].op, "upsert");
    assert_eq!(outbox2[0].file_id, initial_id);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn truncated_scan_recovers_cleanly_without_false_deletions() {
    let root = std::env::temp_dir().join(format!(
        "nexus-idx-trunc-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    fs::create_dir_all(&root).expect("mkdir");
    for name in ["a.txt", "b.txt", "c.txt"] {
        fs::write(root.join(name), format!("body-{name}")).expect("write");
    }

    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    let rid = RootId("r-trunc".into());

    let full = index_storage_root(
        &mut store,
        &rid,
        "TruncRoot",
        &root,
        &IndexOptions::default(),
        &CancelToken::new(),
        1_000,
        None,
    )
    .expect("full scan");
    assert_eq!(full.indexed, 3);

    // Partial/truncated scan MUST NOT delete unseen rows.
    let partial_opts = IndexOptions {
        discovery: nexus_filesystem::DiscoveryOptions {
            max_depth: 4,
            max_entries: 1,
            follow_symlinks: false,
        },
        compute_hashes: true,
    };
    let partial = index_storage_root(
        &mut store,
        &rid,
        "TruncRoot",
        &root,
        &partial_opts,
        &CancelToken::new(),
        2_000,
        None,
    )
    .expect("partial scan");
    assert!(partial.truncated);
    assert_eq!(partial.removed, 0);
    assert_eq!(
        store
            .list_active_files_for_root(&rid)
            .expect("all 3 remain")
            .len(),
        3
    );

    // Subsequent full scan recovers with zero churn.
    let recovery = index_storage_root(
        &mut store,
        &rid,
        "TruncRoot",
        &root,
        &IndexOptions::default(),
        &CancelToken::new(),
        3_000,
        None,
    )
    .expect("recovery scan");
    assert!(!recovery.truncated);
    assert_eq!(recovery.indexed, 0);
    assert_eq!(recovery.renamed, 0);
    assert_eq!(recovery.unchanged, 3);
    assert_eq!(recovery.removed, 0);

    let _ = fs::remove_dir_all(&root);
}
