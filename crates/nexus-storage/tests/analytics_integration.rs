//! Integration tests for `nexus-storage` analytics & approval-gated cleanup recommendations.

use nexus_domain::Availability;
use nexus_kernel::RootId;
use nexus_storage::NexusStore;
use nexus_storage::analytics::CleanupKind;
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};

#[test]
fn storage_summary_large_stale_duplicates_and_approval_gated_recommendations() {
    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    let r1 = RootId("root-1".into());
    let r2 = RootId("root-2".into());
    for (id, label) in [(&r1, "Primary"), (&r2, "Archive")] {
        store
            .upsert_root(&StorageRootRecord {
                id: id.clone(),
                label: label.into(),
                canonical_uri: format!("file:///{label}"),
                volume_uuid: None,
                availability: Availability::Online,
                sync_enabled: false,
                created_at_ms: 1_000,
            })
            .expect("root");
    }

    let (f1, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: r1.clone(),
                rel_path: "video.mp4".into(),
                display_name: "video.mp4".into(),
                ext: "mp4".into(),
                mime: "video/mp4".into(),
                size_bytes: 5_000,
                mtime_ms: 100, // stale
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_000,
        )
        .expect("f1");
    let (f2, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: r2.clone(),
                rel_path: "video_copy.mp4".into(),
                display_name: "video_copy.mp4".into(),
                ext: "mp4".into(),
                mime: "video/mp4".into(),
                size_bytes: 5_000,
                mtime_ms: 900,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_000,
        )
        .expect("f2");
    let (_f3, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: r1.clone(),
                rel_path: "gone.pdf".into(),
                display_name: "gone.pdf".into(),
                ext: "pdf".into(),
                mime: "application/pdf".into(),
                size_bytes: 1_000,
                mtime_ms: 950,
                ctime_ms: None,
                availability: Availability::Missing,
            },
            1_000,
        )
        .expect("f3");

    // Identical hash on f1 and f2 -> 5,000 bytes reclaimable (keeps 1 copy).
    let dup_digest = [0xAB; 32];
    store
        .upsert_file_hash(f1, "sha256", &dup_digest, 1_000)
        .expect("h1");
    store
        .upsert_file_hash(f2, "sha256", &dup_digest, 1_000)
        .expect("h2");

    let summary = store.storage_summary("sha256").expect("summary");
    assert_eq!(summary.total_active_files, 3);
    assert_eq!(summary.total_bytes, 11_000);
    assert_eq!(summary.offline_or_missing_files, 1);
    assert_eq!(summary.reclaimable_duplicate_bytes, 5_000);
    assert_eq!(summary.by_root[0].root_id, r1);
    assert_eq!(summary.by_root[0].total_bytes, 6_000);
    assert_eq!(summary.by_extension[0].ext, "mp4");
    assert_eq!(summary.by_extension[0].total_bytes, 10_000);

    let recs = store
        .cleanup_recommendations("sha256", 4_000, 500, 10)
        .expect("recs");
    assert_eq!(recs.len(), 4);
    assert!(recs.iter().all(|r| r.requires_approval && r.dry_run));
    assert!(
        recs.iter()
            .any(|r| r.kind == CleanupKind::DuplicateCopy && r.estimated_reclaim_bytes == 5_000)
    );
    assert!(
        recs.iter()
            .any(|r| r.kind == CleanupKind::LargeFile && r.file_ids.len() == 2)
    );
    assert!(
        recs.iter()
            .any(|r| r.kind == CleanupKind::StaleFile && r.file_ids == vec![f1])
    );
    assert!(
        recs.iter()
            .any(|r| r.kind == CleanupKind::MissingEntry && r.file_ids.len() == 1)
    );

    // Read-only invariant: all 3 files remain untouched in SQLite.
    assert_eq!(
        store
            .storage_summary("sha256")
            .expect("recheck")
            .total_active_files,
        3
    );
}
