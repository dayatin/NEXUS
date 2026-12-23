//! Integration tests for tags, smart collections, browse filters, SQLi safety & duplicate reports.

use nexus_domain::{Availability, CollectionKind};
use nexus_kernel::RootId;
use nexus_storage::NexusStore;
use nexus_storage::collections::{BrowseFilter, BrowseSort, CollectionRecord, SmartCollectionRule};
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};

#[test]
fn tags_smart_collections_sqli_safety_and_duplicate_report() {
    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    store
        .upsert_root(&StorageRootRecord {
            id: RootId("r1".into()),
            label: "Docs".into(),
            canonical_uri: "/docs".into(),
            volume_uuid: None,
            availability: Availability::Online,
            sync_enabled: false,
            created_at_ms: 1_000,
        })
        .expect("root");

    let (f1, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "a.pdf".into(),
                display_name: "alpha_report.pdf".into(),
                ext: "pdf".into(),
                mime: "application/pdf".into(),
                size_bytes: 5_000,
                mtime_ms: 3_000,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_001,
        )
        .expect("f1");
    let (f2, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "b.pdf".into(),
                display_name: "beta_report.pdf".into(),
                ext: "pdf".into(),
                mime: "application/pdf".into(),
                size_bytes: 5_000,
                mtime_ms: 2_000,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_002,
        )
        .expect("f2");
    let (f3, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "c.md".into(),
                display_name: "gamma_notes.md".into(),
                ext: "md".into(),
                mime: "text/markdown".into(),
                size_bytes: 1_200,
                mtime_ms: 4_000,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_003,
        )
        .expect("f3");

    // Tags
    store
        .attach_tag(f1, "finance", "manual", 1.0)
        .expect("tag1");
    store.attach_tag(f3, "finance", "rule", 0.9).expect("tag2");
    assert_eq!(
        store.list_tags_for_file(f1).expect("tags"),
        vec!["finance".to_string()]
    );
    assert!(store.detach_tag(f3, "finance").expect("detach"));
    assert!(store.list_tags_for_file(f3).expect("empty").is_empty());

    // Browse filter + sort
    let pdfs = store
        .browse_files(&BrowseFilter {
            ext: Some("pdf".into()),
            sort: Some(BrowseSort::NameAsc),
            limit: 10,
            ..BrowseFilter::default()
        })
        .expect("browse");
    assert_eq!(pdfs.len(), 2);
    assert_eq!(pdfs[0].id, f1);
    assert_eq!(pdfs[0].tags, vec!["finance".to_string()]);
    assert_eq!(pdfs[1].id, f2);

    // Smart collection creation + evaluation
    let rule = SmartCollectionRule {
        ext: Some("pdf".into()),
        tag: Some("finance".into()),
        min_size_bytes: Some(1_000),
        ..SmartCollectionRule::default()
    };
    let rule_json = serde_json::to_string(&rule).expect("json");
    store
        .create_collection(&CollectionRecord {
            id: "col-fin".into(),
            name: "Finance PDFs".into(),
            kind: CollectionKind::Smart,
            rule_json: Some(rule_json),
            created_at_ms: 1_500,
        })
        .expect("create col");
    assert!(store.get_collection("col-fin").expect("get").is_some());
    let matched = store.eval_smart_collection(&rule, 20).expect("eval");
    assert_eq!(matched.len(), 1);
    assert_eq!(matched[0].id, f1);

    // SQL injection shaped literal treated strictly as data (tables remain intact!)
    let sqli = store
        .eval_smart_collection(
            &SmartCollectionRule {
                name_contains: Some("'; DROP TABLE files; --".into()),
                ..SmartCollectionRule::default()
            },
            10,
        )
        .expect("sqli safe");
    assert!(sqli.is_empty());
    assert_eq!(store.table_names().expect("tables").len(), 20);

    // Duplicate report with reclaimable bytes calculation (f1 + f2 share digest)
    let dup_hash = [0x42u8; 32];
    store
        .upsert_file_hash(f1, "sha256", &dup_hash, 2_000)
        .expect("h1");
    store
        .upsert_file_hash(f2, "sha256", &dup_hash, 2_000)
        .expect("h2");
    store
        .upsert_file_hash(f3, "sha256", &[0x99u8; 32], 2_000)
        .expect("h3");
    let report = store.duplicate_report("sha256").expect("dups");
    assert_eq!(report.len(), 1);
    assert_eq!(report[0].files.len(), 2);
    assert_eq!(report[0].reclaimable_bytes, 5_000);
}
