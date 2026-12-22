//! Consolidated Stage 10 end-to-end acceptance suite (`S10-P10.3-01`).
//!
//! Exercises the real `EngineSession` pipeline on temporary files on disk across:
//! storage → index → browse → search → preview → edit/autosave/recover/conflict-copy →
//! organize/tag/KG → storage intelligence → workflow dry-run (`EC-16`) → security/sync posture.

use nexus_api::{
    BrowseRequest, CollectionDto, EngineSession, FilePreviewDto, PageRequest, SearchRequestDto,
};
use nexus_domain::CollectionKind;
use nexus_editor::build_stored_zip_from_parts;
use nexus_kernel::{CancelToken, NexusErrorCode};
use nexus_storage::collections::SmartCollectionRule;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus-e2e-{tag}-{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

/// Minimal valid 1x1 PNG bytes for safe header preview verification.
fn minimal_png_bytes() -> Vec<u8> {
    let mut b = vec![
        0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, // signature
        0x00, 0x00, 0x00, 0x0D, // IHDR len
        b'I', b'H', b'D', b'R', // IHDR
        0x00, 0x00, 0x00, 0x01, // width = 1
        0x00, 0x00, 0x00, 0x01, // height = 1
        0x08, 0x02, 0x00, 0x00, 0x00, // depth/color/etc
    ];
    b.extend_from_slice(&[0x90, 0x77, 0x53, 0xDE]); // CRC
    b
}

#[test]
fn e2e_storage_index_search_preview_edit_recover_organize_and_posture() {
    let base = temp_dir("full");
    let root_dir = base.join("workspace");
    let recovery_dir = base.join("recovery");
    let db_path = base.join("nexus.sqlite");
    let index_dir = base.join("tantivy");
    fs::create_dir_all(root_dir.join("notes")).unwrap();
    fs::create_dir_all(&recovery_dir).unwrap();

    // Seed real workspace files spanning text, Markdown, duplicate, image, and archive.
    let report_body =
        "# Quarterly Budget\n\nSolar revenue rose 18 percent across regional sites.\n";
    fs::write(root_dir.join("notes/budget.md"), report_body).unwrap();
    fs::write(root_dir.join("notes/budget_copy.md"), report_body).unwrap();
    fs::write(
        root_dir.join("notes/data.csv"),
        "site,kwh\nnorth,1200\nsouth,980\n",
    )
    .unwrap();
    fs::write(root_dir.join("tiny.png"), minimal_png_bytes()).unwrap();
    fs::write(
        root_dir.join("bundle.zip"),
        build_stored_zip_from_parts(&[("docs/readme.txt", b"hello archive")]),
    )
    .unwrap();

    let mut engine = EngineSession::open(&db_path).expect("open disk sqlite");
    assert!(engine.integrity_check().unwrap());
    let contract = engine.contract_info();
    assert_eq!(contract.module_count, 20);
    assert!(engine.schema_version().unwrap() >= 1);

    // 1. Storage root registration → scan/index → browse
    engine.open_search_dir(&index_dir).unwrap();
    engine.add_root("r1", "Workspace", &root_dir).unwrap();
    let idx = engine.index_root("r1", true, None).unwrap();
    assert_eq!(idx.indexed, 5);
    assert_eq!(idx.skipped, 0);

    let top_page = engine
        .list_directory(
            "r1",
            "",
            PageRequest {
                offset: 0,
                limit: 50,
            },
        )
        .unwrap();
    assert!(top_page.entries.iter().any(|e| e.name == "notes"));
    assert!(top_page.entries.iter().any(|e| e.name == "tiny.png"));
    assert!(top_page.entries.iter().any(|e| e.name == "bundle.zip"));

    let browsed = engine
        .browse_files(&BrowseRequest {
            root_id: Some("r1".to_owned()),
            ext: Some("md".to_owned()),
            tag: None,
            page: PageRequest {
                offset: 0,
                limit: 50,
            },
            ..Default::default()
        })
        .unwrap();
    assert_eq!(browsed.len(), 2);

    // 2. Outbox sync → paginated, faceted, snippet-hydrated search
    let synced = engine.sync_search_outbox(50).unwrap();
    assert!(synced.upserted >= 5);
    assert_eq!(engine.search_doc_count().unwrap(), 5);

    let cancel = CancelToken::new();
    let page = engine
        .search_files_page(
            &SearchRequestDto {
                text: "budget".to_owned(),
                root_id: Some("r1".to_owned()),
                fuzzy: false,
                limit: 10,
                offset: 0,
                ..Default::default()
            },
            &cancel,
        )
        .unwrap();
    assert!(!page.cancelled);
    assert_eq!(page.total_hits, 2);
    assert!(page.facets.by_ext.iter().any(|b| b.value == "md"));

    let budget_id = engine
        .exact_path_lookup("notes/budget.md")
        .unwrap()
        .expect("budget file id");
    let png_id = engine
        .exact_path_lookup("tiny.png")
        .unwrap()
        .expect("png file id");
    let zip_id = engine
        .exact_path_lookup("bundle.zip")
        .unwrap()
        .expect("zip file id");

    // 3. Safe previews (text marked untrusted, PNG header, ZIP central dir)
    match engine.preview_file(budget_id, 64 * 1024).unwrap() {
        FilePreviewDto::Text(tp) => {
            assert!(tp.untrusted);
            assert!(tp.headings.iter().any(|h| h.contains("Quarterly Budget")));
        }
        other => panic!("expected Text preview, got {other:?}"),
    }
    match engine.preview_file(png_id, 64 * 1024).unwrap() {
        FilePreviewDto::ImageHeader {
            format,
            width,
            height,
            safe_for_decode,
            ..
        } => {
            assert_eq!(format, "png");
            assert_eq!((width, height), (1, 1));
            assert!(safe_for_decode);
        }
        other => panic!("expected ImageHeader preview, got {other:?}"),
    }
    match engine.preview_file(zip_id, 64 * 1024).unwrap() {
        FilePreviewDto::ArchiveListing {
            format,
            total_entries,
            ..
        } => {
            assert_eq!(format, "zip");
            assert_eq!(total_entries, 1);
        }
        other => panic!("expected ArchiveListing preview, got {other:?}"),
    }

    // 4. Edit → undo/redo → NXRS autosave → close → list/recover → discard → save + EC-11 conflict copy
    let opened = engine.open_edit_session("sess-e2e", budget_id).unwrap();
    assert_eq!(opened.state, "active");
    let edited = engine
        .apply_edit_text("sess-e2e", "# Quarterly Budget\n\nUpdated line.\n")
        .unwrap();
    assert!(edited.is_dirty);
    let undone = engine.undo_edit("sess-e2e").unwrap();
    assert_eq!(undone.content, report_body);
    let redone = engine.redo_edit("sess-e2e").unwrap();
    assert!(redone.content.contains("Updated line."));

    engine
        .autosave_edit_session("sess-e2e", &recovery_dir)
        .unwrap();
    assert!(engine.close_edit_session("sess-e2e"));

    let drafts = engine.list_recovery_drafts(&recovery_dir).unwrap();
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].session_id, "sess-e2e");

    let recovered = engine
        .recover_edit_session("r1", &recovery_dir, "sess-e2e")
        .unwrap();
    assert_eq!(recovered.session.state, "recovered");
    assert!(!recovered.external_changed_since_open);
    assert!(
        engine
            .discard_recovery_draft(&recovery_dir, "sess-e2e")
            .unwrap()
    );

    // Simulate external disk edit → atomic save must detect conflict (EC-11).
    let budget_path = root_dir.join("notes/budget.md");
    fs::write(&budget_path, "# External Edit\n").unwrap();
    let conflict_err = engine
        .save_edit_session("sess-e2e", "r1")
        .expect_err("must detect external edit conflict");
    assert_eq!(conflict_err.code, NexusErrorCode::Conflict);
    let conflict_rel = engine
        .save_edit_session_as_conflict_copy("sess-e2e", "r1", "20261222T155000Z")
        .unwrap();
    assert!(root_dir.join(&conflict_rel).exists());
    // Original external edit remains intact.
    assert_eq!(
        fs::read_to_string(&budget_path).unwrap(),
        "# External Edit\n"
    );

    // 5. Organization, duplicates, collections, KG & approval-gated tag plan
    let dups = engine.find_duplicates().unwrap();
    assert_eq!(dups.len(), 1);
    assert_eq!(dups[0].files.len(), 2);

    let smart_rule = SmartCollectionRule {
        ext: Some("md".to_owned()),
        ..Default::default()
    };
    engine
        .create_collection(&CollectionDto {
            id: "col-md".to_owned(),
            name: "Markdown Notes".to_owned(),
            kind: CollectionKind::Smart,
            rule_json: Some(serde_json::to_string(&smart_rule).unwrap()),
            created_at_ms: 0,
        })
        .unwrap();
    assert_eq!(engine.list_collections().unwrap().len(), 1);
    let smart_hits = engine.eval_smart_collection(&smart_rule, 20).unwrap();
    assert_eq!(smart_hits.len(), 2);

    assert!(engine.kg_ingest_file(budget_id).unwrap() >= 1);
    let plan = engine.plan_tag_organization(budget_id).unwrap();
    assert!(!plan.is_empty());
    assert!(plan.iter().all(|p| p.dry_run && p.requires_approval));
    let first_tag = plan[0].tag.clone();
    engine
        .approve_tag_suggestion(budget_id, &first_tag, f64::from(plan[0].confidence))
        .unwrap();
    assert!(
        engine
            .list_tags_for_file(budget_id)
            .unwrap()
            .contains(&first_tag)
    );

    // 6. Storage Intelligence + Workflow dry-run (EC-16) + Honest Security/Sync posture
    let summary = engine.storage_summary().unwrap();
    assert_eq!(summary.total_active_files, 5);
    assert!(summary.reclaimable_duplicate_bytes > 0);
    let recs = engine.cleanup_recommendations(1, i64::MAX, 20).unwrap();
    assert!(recs.iter().all(|r| r.dry_run && r.requires_approval));

    let wf_blocked = engine
        .preview_workflow_tag_rule("wf-e2e", "Auto Tag", budget_id, Some("md"), "e2e", true)
        .unwrap();
    assert_eq!(wf_blocked[0].outcome, "blocked_untrusted");

    let posture = engine.security_posture().unwrap();
    assert!(!posture.sqlite_at_rest_encrypted); // honest DEBT-017
    assert_eq!(posture.active_consent_grants, 0);
    assert!(posture.offline_first_enforced);
    assert!(posture.untrusted_firewall_active);

    let sync = engine.sync_status();
    assert!(!sync.connected);

    assert!(!engine.list_audit_log(50).unwrap().is_empty());

    drop(engine);
    let _ = fs::remove_dir_all(&base);
}
