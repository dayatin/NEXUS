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

#[test]
fn bug_009_search_page_facets_snippets_pagination_coalescing_and_cancel() {
    use nexus_kernel::CancelToken;
    use nexus_search::FacetBucket;

    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    for (id, label) in [("r1", "Work"), ("r2", "Archive")] {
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

    let entries = [
        ("r1", "a.md", "md", "text/markdown", "common_beacon one"),
        ("r1", "b.md", "md", "text/markdown", "common_beacon two"),
        ("r2", "c.txt", "txt", "text/plain", "common_beacon three"),
    ];
    let mut ids = Vec::new();
    for (i, (rid, name, ext, mime, body)) in entries.into_iter().enumerate() {
        let (fid, _) = store
            .upsert_file(
                &UpsertFileInput {
                    root_id: RootId(rid.into()),
                    rel_path: name.into(),
                    display_name: name.into(),
                    ext: ext.into(),
                    mime: mime.into(),
                    size_bytes: 100 + i as u64,
                    mtime_ms: 1_000 + i as i64,
                    ctime_ms: None,
                    availability: Availability::Online,
                },
                1_000 + i as i64,
            )
            .expect("upsert");
        store
            .insert_chunk(
                fid,
                "text",
                r#"{"line_start":1,"line_end":1}"#,
                Some(body),
                b"abcd",
                1,
            )
            .expect("chunk");
        ids.push(fid);
    }

    // Duplicate mutation to ids[0] should coalesce cleanly in one outbox batch.
    store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "a.md".into(),
                display_name: "a.md".into(),
                ext: "md".into(),
                mime: "text/markdown".into(),
                size_bytes: 150,
                mtime_ms: 1_500,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_500,
        )
        .expect("re-upsert");

    let idx = NexusSearchIndex::open_in_ram().expect("ram");
    let stats = idx
        .sync_outbox_batch_cancellable(&mut store, 50, &CancelToken::new())
        .expect("sync");
    assert_eq!(
        stats.upserted, 3,
        "duplicate file_id must coalesce to 1 write"
    );
    assert_eq!(
        stats.processed, 4,
        "all 4 outbox seqs must be marked processed"
    );
    assert!(!stats.cancelled);

    // Page 1 (limit=2, offset=0) & Page 2 (limit=2, offset=2)
    let p1 = idx
        .search_page(
            &SearchQuery {
                text: "common_beacon".into(),
                limit: 2,
                offset: 0,
                ..SearchQuery::default()
            },
            &store,
            &CancelToken::new(),
        )
        .expect("page 1");
    assert!(!p1.cancelled);
    assert_eq!(p1.total_hits, 3);
    assert_eq!(p1.hits.len(), 2);
    assert!(
        p1.hits
            .iter()
            .all(|h| h.snippet.as_deref().unwrap_or("").contains("common_beacon"))
    );
    assert_eq!(
        p1.facets.by_ext,
        vec![
            FacetBucket {
                value: "md".into(),
                count: 2
            },
            FacetBucket {
                value: "txt".into(),
                count: 1
            },
        ]
    );
    assert_eq!(
        p1.facets.by_root,
        vec![
            FacetBucket {
                value: "r1".into(),
                count: 2
            },
            FacetBucket {
                value: "r2".into(),
                count: 1
            },
        ]
    );

    let p2 = idx
        .search_page(
            &SearchQuery {
                text: "common_beacon".into(),
                limit: 2,
                offset: 2,
                ..SearchQuery::default()
            },
            &store,
            &CancelToken::new(),
        )
        .expect("page 2");
    assert_eq!(p2.total_hits, 3);
    assert_eq!(p2.hits.len(), 1);
    assert!(!p1.hits.iter().any(|h| h.file_id == p2.hits[0].file_id));

    // Pre-cancelled search_page returns immediately with cancelled=true.
    let cancel = CancelToken::new();
    cancel.cancel();
    let cancelled_page = idx
        .search_page(
            &SearchQuery {
                text: "common_beacon".into(),
                limit: 10,
                ..SearchQuery::default()
            },
            &store,
            &cancel,
        )
        .expect("cancelled search");
    assert!(cancelled_page.cancelled);
    assert!(cancelled_page.hits.is_empty());

    // Pre-cancelled rebuild preserves existing index docs cleanly.
    let rebuild_err = idx
        .rebuild_from_store_cancellable(&store, &cancel)
        .expect_err("cancelled rebuild");
    assert_eq!(rebuild_err.code, nexus_kernel::NexusErrorCode::Cancelled);
    assert_eq!(idx.doc_count().expect("docs intact"), 3);
}

#[test]
fn bulk_upsert_documents_commits_single_batch() {
    use nexus_domain::FileRef;
    use nexus_kernel::{CancelToken, FileId};

    let f1 = FileRef {
        id: FileId(10),
        root_id: RootId("r1".into()),
        rel_path: "one.txt".into(),
        display_name: "one.txt".into(),
        ext: "txt".into(),
        mime: "text/plain".into(),
        size_bytes: 10,
        mtime_ms: 1,
        content_hash: None,
        availability: Availability::Online,
        tags: Vec::new(),
    };
    let f2 = FileRef {
        id: FileId(11),
        rel_path: "two.md".into(),
        display_name: "two.md".into(),
        ext: "md".into(),
        ..f1.clone()
    };
    let idx = NexusSearchIndex::open_in_ram().expect("ram");
    let written = idx
        .bulk_upsert_documents(
            &[(&f1, "hello bulk one"), (&f2, "hello bulk two")],
            &CancelToken::new(),
        )
        .expect("bulk");
    assert_eq!(written, 2);
    assert_eq!(idx.doc_count().expect("count"), 2);
}

#[test]
fn filename_boost_ranks_display_name_match_above_body_only_match() {
    use nexus_domain::FileRef;
    use nexus_kernel::{CancelToken, FileId};

    let body_only = FileRef {
        id: FileId(1),
        root_id: RootId("r1".into()),
        rel_path: "misc.txt".into(),
        display_name: "misc.txt".into(),
        ext: "txt".into(),
        mime: "text/plain".into(),
        size_bytes: 50,
        mtime_ms: 1,
        content_hash: None,
        availability: Availability::Online,
        tags: Vec::new(),
    };
    let name_hit = FileRef {
        id: FileId(2),
        rel_path: "nebula_notes.txt".into(),
        display_name: "nebula_notes.txt".into(),
        ..body_only.clone()
    };

    let idx = NexusSearchIndex::open_in_ram().expect("ram");
    idx.bulk_upsert_documents(
        &[
            (&body_only, "mentions nebula once inside body text"),
            (&name_hit, "general project log without repeating keyword"),
        ],
        &CancelToken::new(),
    )
    .expect("bulk");

    let hits = idx
        .search(&SearchQuery {
            text: "nebula".into(),
            limit: 10,
            ..SearchQuery::default()
        })
        .expect("search");
    assert_eq!(hits.len(), 2);
    assert_eq!(
        hits[0].file_id,
        FileId(2),
        "filename match must outrank body-only match"
    );
    assert!(hits[0].score > hits[1].score);
}
