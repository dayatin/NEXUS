//! End-to-end integration tests: canonical SQLite -> `search_outbox` -> Tantivy index -> rebuild.

use nexus_domain::Availability;
use nexus_kernel::RootId;
use nexus_search::{NexusSearchIndex, SearchQuery};
use nexus_storage::NexusStore;
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};

#[test]
fn outbox_sync_exact_path_fuzzy_facet_filters_and_rebuild_parity() {
    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    for (id, label) in [("r1", "Work"), ("r2", "Personal")] {
        store
            .upsert_root(&StorageRootRecord {
                id: RootId(id.into()),
                label: label.into(),
                canonical_uri: format!("/{id}"),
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
                root_id: RootId("r1".into()),
                rel_path: "Specs/architecture_spec.md".into(),
                display_name: "architecture_spec.md".into(),
                ext: "md".into(),
                mime: "text/markdown".into(),
                size_bytes: 2_048,
                mtime_ms: 1_001,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_001,
        )
        .expect("f1");
    store.attach_tag(f1, "design", "manual", 1.0).expect("tag");

    let (f2, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "Keys/zephyr_needle_42.txt".into(),
                display_name: "zephyr_needle_42.txt".into(),
                ext: "txt".into(),
                mime: "text/plain".into(),
                size_bytes: 512,
                mtime_ms: 1_002,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_002,
        )
        .expect("f2");

    let (f3, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r2".into()),
                rel_path: "年度报告_café.pdf".into(),
                display_name: "年度报告_café.pdf".into(),
                ext: "pdf".into(),
                mime: "application/pdf".into(),
                size_bytes: 8_192,
                mtime_ms: 1_003,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_003,
        )
        .expect("f3");

    let idx = NexusSearchIndex::open_in_ram().expect("tantivy");
    let stats = idx.sync_outbox_batch(&mut store, 50).expect("sync");
    assert_eq!(stats.upserted, 3);
    assert_eq!(stats.deleted, 0);
    assert_eq!(stats.processed, 3);
    assert_eq!(idx.doc_count().expect("count"), 3);
    assert!(store.pending_outbox(10).expect("empty").is_empty());

    // Exact untokenized path lookup works even with underscores (P0.2/S1 pitfall guard!)
    assert_eq!(
        idx.exact_path_lookup("Keys/zephyr_needle_42.txt")
            .expect("exact"),
        Some(f2)
    );

    // Fuzzy typo-1 finds "architecture_spec.md" from "archtecture"
    let fuzzy = idx
        .search(&SearchQuery {
            text: "archtecture".into(),
            fuzzy: true,
            limit: 10,
            ..SearchQuery::default()
        })
        .expect("fuzzy");
    assert_eq!(fuzzy.len(), 1);
    assert_eq!(fuzzy[0].file_id, f1);

    // Root + tag + size facet filtering isolates r1 vs r2 strictly
    let scoped = idx
        .search(&SearchQuery {
            root_id: Some(RootId("r1".into())),
            tag: Some("design".into()),
            min_size_bytes: Some(1_000),
            limit: 10,
            ..SearchQuery::default()
        })
        .expect("scoped");
    assert_eq!(scoped.len(), 1);
    assert_eq!(scoped[0].file_id, f1);

    // Soft-delete syncs through outbox cleanly
    store.mark_file_deleted(f3, 2_000).expect("del");
    let stats2 = idx.sync_outbox_batch(&mut store, 10).expect("sync del");
    assert_eq!(stats2.deleted, 1);
    assert_eq!(idx.doc_count().expect("count2"), 2);

    // Full rebuild from canonical SQLite restores identical live documents
    let rebuilt = idx.rebuild_from_store(&store).expect("rebuild");
    assert_eq!(rebuilt, 2);
    assert_eq!(idx.doc_count().expect("count3"), 2);
    assert_eq!(
        idx.exact_path_lookup("Specs/architecture_spec.md")
            .expect("after rebuild"),
        Some(f1)
    );
}

#[test]
fn bug_008_outbox_sync_and_rebuild_preserve_chunk_body_text() {
    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    let rid = RootId("r-body".into());
    store
        .upsert_root(&StorageRootRecord {
            id: rid.clone(),
            label: "Docs".into(),
            canonical_uri: "/docs".into(),
            volume_uuid: None,
            availability: Availability::Online,
            sync_enabled: false,
            created_at_ms: 1_000,
        })
        .expect("root");
    let (fid, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: rid,
                rel_path: "plain.txt".into(),
                display_name: "plain.txt".into(),
                ext: "txt".into(),
                mime: "text/plain".into(),
                size_bytes: 120,
                mtime_ms: 1_000,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_000,
        )
        .expect("file");
    store
        .insert_chunk(
            fid,
            "text",
            r#"{"line_start":1,"line_end":1}"#,
            Some("unique_quasar_needle inside persisted chunk"),
            b"0123456789abcdef",
            1,
        )
        .expect("chunk");

    let idx = NexusSearchIndex::open_in_ram().expect("ram idx");
    let synced = idx.sync_outbox_batch(&mut store, 10).expect("sync");
    assert_eq!(synced.upserted, 1);

    let hits = idx
        .search(&SearchQuery {
            text: "unique_quasar_needle".into(),
            limit: 10,
            ..SearchQuery::default()
        })
        .expect("search after outbox sync");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].file_id, fid);

    // Full rebuild must retain persisted body text as well.
    assert_eq!(idx.rebuild_from_store(&store).expect("rebuild"), 1);
    let hits_after = idx
        .search(&SearchQuery {
            text: "unique_quasar_needle".into(),
            limit: 10,
            ..SearchQuery::default()
        })
        .expect("search after rebuild");
    assert_eq!(hits_after.len(), 1);
    assert_eq!(hits_after[0].file_id, fid);
}
