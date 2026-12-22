//! Integration tests for `nexus-knowledge` and SQLite graph projections (`chunks`/`kg_*`).

use nexus_domain::Availability;
use nexus_kernel::{FileId, NexusErrorCode, RootId};
use nexus_knowledge::{
    KnowledgeGraph, NewKgEdge, NewKgEntity, RecommendationReason, normalize_entity_key,
    recommend_related_files,
};
use nexus_storage::NexusStore;
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};

fn seed_file(store: &mut NexusStore, root_id: &RootId, rel: &str, name: &str) -> FileId {
    let (fid, _gen) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: root_id.clone(),
                rel_path: rel.into(),
                display_name: name.into(),
                ext: "md".into(),
                mime: "text/markdown".into(),
                size_bytes: 128,
                mtime_ms: 1000,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1000,
        )
        .expect("upsert file");
    fid
}

#[test]
fn chunks_kg_nfc_dedup_neighbors_related_files_and_atomic_rebuild() {
    let mut store = NexusStore::open_in_memory(1000).expect("store");
    let root = RootId("root-main".into());
    store
        .upsert_root(&StorageRootRecord {
            id: root.clone(),
            label: "Main".into(),
            canonical_uri: "file:///main".into(),
            volume_uuid: None,
            availability: Availability::Online,
            sync_enabled: false,
            created_at_ms: 1000,
        })
        .expect("root");

    let f1 = seed_file(&mut store, &root, "a.md", "a.md");
    let f2 = seed_file(&mut store, &root, "b.md", "b.md");
    let f3 = seed_file(&mut store, &root, "c.md", "c.md");

    let c1 = store
        .insert_chunk(
            f1,
            "text",
            r#"{"kind":"line_range","start":1,"end":3}"#,
            Some("Alice works on NEXUS."),
            &[0xAA; 16],
            1,
        )
        .expect("chunk");
    assert_eq!(store.list_chunks_for_file(f1).expect("chunks").len(), 1);
    assert!(store.get_chunk(c1).expect("get").is_some());

    // NFC vs NFD deduplication ("Café" composed vs decomposed).
    assert_eq!(
        normalize_entity_key("Caf\u{00E9}"),
        normalize_entity_key("Cafe\u{0301}")
    );
    let e_nfc = store
        .upsert_kg_entity("topic", "Caf\u{00E9}", 0.7, Some(c1))
        .expect("nfc");
    let e_nfd = store
        .upsert_kg_entity("topic", "Cafe\u{0301}", 0.9, None)
        .expect("nfd");
    assert_eq!(e_nfc, e_nfd);
    let entities = store.list_kg_entities(10).expect("entities");
    assert_eq!(entities.len(), 1);
    assert!((entities[0].confidence - 0.9).abs() < 1e-9);

    // Invalid confidence rejected cleanly.
    assert_eq!(
        store
            .upsert_kg_entity("person", "Bad", 1.5, None)
            .expect_err("bad conf")
            .code,
        NexusErrorCode::InvalidArgument
    );

    // Atomic rebuild for f1, f2, f3.
    let f1_ids = KnowledgeGraph::rebuild_file_projection(
        &mut store,
        f1,
        &[
            NewKgEntity {
                entity_type: "person",
                canonical_name: "Alice",
                confidence: 0.95,
                source_chunk_id: Some(c1),
            },
            NewKgEntity {
                entity_type: "project",
                canonical_name: "NEXUS",
                confidence: 0.98,
                source_chunk_id: Some(c1),
            },
        ],
        &[NewKgEdge {
            src_idx: 0,
            dst_idx: 1,
            relation: "authors",
            confidence: 0.92,
            provenance_chunk_id: Some(c1),
        }],
        2000,
    )
    .expect("proj f1");

    KnowledgeGraph::rebuild_file_projection(
        &mut store,
        f2,
        &[
            NewKgEntity {
                entity_type: "person",
                canonical_name: "Bob",
                confidence: 0.9,
                source_chunk_id: None,
            },
            NewKgEntity {
                entity_type: "project",
                canonical_name: "NEXUS",
                confidence: 0.9,
                source_chunk_id: None,
            },
        ],
        &[NewKgEdge {
            src_idx: 0,
            dst_idx: 1,
            relation: "reviews",
            confidence: 0.85,
            provenance_chunk_id: None,
        }],
        2001,
    )
    .expect("proj f2");

    // Low-confidence edge in f3 must be excluded when min_confidence = 0.8.
    KnowledgeGraph::rebuild_file_projection(
        &mut store,
        f3,
        &[
            NewKgEntity {
                entity_type: "person",
                canonical_name: "Charlie",
                confidence: 0.5,
                source_chunk_id: None,
            },
            NewKgEntity {
                entity_type: "project",
                canonical_name: "NEXUS",
                confidence: 0.5,
                source_chunk_id: None,
            },
        ],
        &[NewKgEdge {
            src_idx: 0,
            dst_idx: 1,
            relation: "mentions",
            confidence: 0.4,
            provenance_chunk_id: None,
        }],
        2002,
    )
    .expect("proj f3");

    // 1-hop neighbors of NEXUS filtered by confidence >= 0.8 -> f1 + f2 only.
    let nexus_id = f1_ids[1];
    let neigh = KnowledgeGraph::neighbors(&store, nexus_id, 0.8, 10).expect("neighbors");
    assert_eq!(neigh.len(), 2);

    // Cross-document related_files from f1 at min_confidence 0.8 -> f2 only.
    let rel = KnowledgeGraph::related_files(&store, f1, 0.8, 10).expect("related");
    assert_eq!(rel.len(), 1);
    assert_eq!(rel[0].file_id, f2);
    assert_eq!(rel[0].shared_entity_count, 1);

    // Rebuilding f1 with invalid edge rolls back atomically (prior edge preserved).
    let err = KnowledgeGraph::rebuild_file_projection(
        &mut store,
        f1,
        &[NewKgEntity {
            entity_type: "person",
            canonical_name: "Alice",
            confidence: 0.9,
            source_chunk_id: None,
        }],
        &[NewKgEdge {
            src_idx: 0,
            dst_idx: 99,
            relation: "broken",
            confidence: 0.9,
            provenance_chunk_id: None,
        }],
        3000,
    )
    .expect_err("rollback expected");
    assert_eq!(err.code, NexusErrorCode::InvalidArgument);
    assert_eq!(store.list_kg_edges_for_file(f1).expect("edges f1").len(), 1);

    // Rebuilding f1 with empty edges removes stale projection cleanly.
    KnowledgeGraph::rebuild_file_projection(&mut store, f1, &[], &[], 3001).expect("clear f1");
    assert!(
        store
            .list_kg_edges_for_file(f1)
            .expect("empty f1")
            .is_empty()
    );
}

#[test]
fn recommendations_fuse_kg_entities_tags_and_format() {
    let mut store = NexusStore::open_in_memory(1000).expect("store");
    let root = RootId("root-rec".into());
    store
        .upsert_root(&StorageRootRecord {
            id: root.clone(),
            label: "Rec".into(),
            canonical_uri: "file:///rec".into(),
            volume_uuid: None,
            availability: Availability::Online,
            sync_enabled: false,
            created_at_ms: 1000,
        })
        .expect("root");

    let f1 = seed_file(&mut store, &root, "src.md", "src.md");
    let f2 = seed_file(&mut store, &root, "both.md", "both.md");
    let f3 = seed_file(&mut store, &root, "tag_only.md", "tag_only.md");

    // Tag overlap between f1, f2, and f3.
    store.attach_tag(f1, "arch", "manual", 1.0).expect("t1");
    store.attach_tag(f2, "arch", "manual", 1.0).expect("t2");
    store.attach_tag(f3, "arch", "manual", 1.0).expect("t3");

    // KG overlap between f1 and f2 only.
    KnowledgeGraph::rebuild_file_projection(
        &mut store,
        f1,
        &[
            NewKgEntity {
                entity_type: "project",
                canonical_name: "NEXUS",
                confidence: 0.9,
                source_chunk_id: None,
            },
            NewKgEntity {
                entity_type: "topic",
                canonical_name: "SQLite",
                confidence: 0.9,
                source_chunk_id: None,
            },
        ],
        &[NewKgEdge {
            src_idx: 0,
            dst_idx: 1,
            relation: "uses",
            confidence: 0.9,
            provenance_chunk_id: None,
        }],
        2000,
    )
    .expect("kg1");
    KnowledgeGraph::rebuild_file_projection(
        &mut store,
        f2,
        &[
            NewKgEntity {
                entity_type: "project",
                canonical_name: "NEXUS",
                confidence: 0.9,
                source_chunk_id: None,
            },
            NewKgEntity {
                entity_type: "topic",
                canonical_name: "SQLite",
                confidence: 0.9,
                source_chunk_id: None,
            },
        ],
        &[NewKgEdge {
            src_idx: 0,
            dst_idx: 1,
            relation: "uses",
            confidence: 0.9,
            provenance_chunk_id: None,
        }],
        2001,
    )
    .expect("kg2");

    let recs = recommend_related_files(&store, f1, 0.8, 10).expect("recs");
    assert_eq!(recs.len(), 2);
    assert_eq!(recs[0].file_id, f2);
    assert!(recs[0].score > recs[1].score);
    assert!(
        recs[0]
            .reasons
            .contains(&RecommendationReason::SharedEntities { count: 2 })
    );
    assert!(
        recs[0]
            .reasons
            .contains(&RecommendationReason::SharedTag { tag: "arch".into() })
    );
    assert_eq!(recs[1].file_id, f3);
    assert!(recs.iter().all(|r| r.file_id != f1));
}

#[test]
fn metadata_kg_ingestion_links_files_by_folder_format_and_tags() {
    use nexus_knowledge::ingest_file_metadata_projection;

    let mut store = NexusStore::open_in_memory(1000).expect("store");
    let root = RootId("root-meta".into());
    store
        .upsert_root(&StorageRootRecord {
            id: root.clone(),
            label: "Meta".into(),
            canonical_uri: "file:///meta".into(),
            volume_uuid: None,
            availability: Availability::Online,
            sync_enabled: false,
            created_at_ms: 1000,
        })
        .expect("root");

    let f1 = seed_file(&mut store, &root, "specs/one.md", "one.md");
    let f2 = seed_file(&mut store, &root, "specs/two.md", "two.md");
    store.attach_tag(f1, "roadmap", "manual", 1.0).expect("t1");
    store.attach_tag(f2, "roadmap", "manual", 1.0).expect("t2");

    // 3 edges each: has_format, in_folder, tagged_with.
    assert_eq!(
        ingest_file_metadata_projection(&mut store, f1, 2000).unwrap(),
        3
    );
    assert_eq!(
        ingest_file_metadata_projection(&mut store, f2, 2001).unwrap(),
        3
    );

    let related = KnowledgeGraph::related_files(&store, f1, 0.9, 10).unwrap();
    assert_eq!(related.len(), 1);
    assert_eq!(related[0].file_id, f2);
    assert_eq!(related[0].shared_entity_count, 3);
}
