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
