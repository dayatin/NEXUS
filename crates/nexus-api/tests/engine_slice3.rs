//! Integration tests for `nexus-api` `EngineSession` Slice 3 (`S2-P2.2-03`).

use nexus_api::EngineSession;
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
fn engine_slice3_classify_storage_editors_formats_and_honest_ai_sync() {
    let base = temp_dir("slice3");
    let root = base.join("ws");
    fs::create_dir_all(&root).expect("mkdir");
    let note_path = root.join("invoice_2026.md");
    fs::write(&note_path, "# Invoice\nOriginal content").expect("write md");
    fs::write(root.join("dup1.txt"), "same-data").expect("dup1");
    fs::write(root.join("dup2.txt"), "same-data").expect("dup2");
    fs::write(root.join("doc.pdf"), b"%PDF-1.4").expect("pdf");

    let mut engine = EngineSession::open_in_memory().expect("open");
    engine.open_search_in_ram().expect("search");
    engine.add_root("r1", "Workspace", &root).expect("root");
    assert_eq!(engine.index_root("r1", true, None).expect("idx").indexed, 4);
    engine.sync_search_outbox(50).expect("sync");

    let md_id = engine
        .exact_path_lookup("invoice_2026.md")
        .expect("lookup")
        .expect("id");
    let pdf_id = engine
        .exact_path_lookup("doc.pdf")
        .expect("lookup")
        .expect("id");

    // Deterministic classification
    let tags = engine.classify_indexed_file(md_id).expect("classify");
    assert!(!tags.is_empty());

    // Storage summary + dry-run cleanup recommendations
    let summary = engine.storage_summary().expect("summary");
    assert_eq!(summary.total_active_files, 4);
    assert_eq!(summary.reclaimable_duplicate_bytes, 9);
    let recs = engine
        .cleanup_recommendations(1, i64::MAX, 20)
        .expect("recs");
    assert!(recs.iter().all(|r| r.requires_approval && r.dry_run));

    // Knowledge graph query works cleanly (empty graph when no entities ingested)
    assert!(
        engine
            .kg_related_files(md_id, 0.5, 10)
            .expect("kg")
            .is_empty()
    );

    // Format support registry honesty
    let fmts = engine.supported_edit_formats();
    assert!(
        fmts.iter()
            .any(|f| f.format_id == "md" && f.current_tier == "full_round_trip")
    );
    assert!(
        fmts.iter()
            .any(|f| f.format_id == "pdf" && f.current_tier == "read_only")
    );

    // Edit session open -> edit -> undo -> redo -> save
    let s0 = engine.open_edit_session("s1", md_id).expect("open edit");
    assert!(!s0.is_dirty);
    let s1 = engine
        .apply_edit_text("s1", "# Invoice\nUpdated content")
        .expect("apply");
    assert!(s1.is_dirty && s1.can_undo);
    let s2 = engine.undo_edit("s1").expect("undo");
    assert!(s2.content.contains("Original"));
    let s3 = engine.redo_edit("s1").expect("redo");
    assert!(s3.content.contains("Updated"));
    let s4 = engine.save_edit_session("s1", "r1").expect("save");
    assert!(!s4.is_dirty);
    assert_eq!(
        fs::read_to_string(&note_path).expect("read"),
        "# Invoice\nUpdated content"
    );

    // Binary editor honestly refused
    let err = engine
        .open_edit_session("s-pdf", pdf_id)
        .expect_err("pdf readonly");
    assert_eq!(err.code, NexusErrorCode::ModelUnavailable);

    // Honest AI & Sync status (never fake success!)
    assert_eq!(
        engine
            .ask_rag_honest("what is in invoice?")
            .expect_err("no llm")
            .code,
        NexusErrorCode::ModelUnavailable
    );
    let sync = engine.sync_status();
    assert!(!sync.configured && !sync.connected);

    // NXV1 vector shard persistence + permission-isolated hybrid RRF search (`S5-P5.1-01`).
    engine.open_vector_store("test-embed", 3).expect("open vec");
    engine
        .upsert_chunk_vector(
            100,
            md_id,
            "r1",
            nexus_semantic::ChunkModality::Text,
            &[1.0, 0.0, 0.0],
        )
        .expect("vec md");
    engine
        .upsert_chunk_vector(
            101,
            pdf_id,
            "r1",
            nexus_semantic::ChunkModality::Text,
            &[0.0, 1.0, 0.0],
        )
        .expect("vec pdf");
    let shard_path = base.join("vectors.nxv");
    engine.save_vector_shard(&shard_path).expect("save shard");
    assert_eq!(
        engine.load_vector_shard(&shard_path).expect("reload shard"),
        2
    );
    assert_eq!(engine.vector_live_count().expect("live"), 2);

    let hybrid = engine
        .hybrid_search(
            &nexus_api::SearchRequestDto {
                text: "invoice".to_owned(),
                limit: 10,
                ..nexus_api::SearchRequestDto::default()
            },
            &[1.0, 0.0, 0.0],
            Some(&["r1".to_owned()]),
            10,
        )
        .expect("hybrid");
    assert!(!hybrid.is_empty());
    assert_eq!(hybrid[0].file_id, md_id);
    assert!(hybrid[0].lexical_rank.is_some());
    assert!(hybrid[0].semantic_rank.is_some());

    // Empty allowed_roots MUST return zero hits strictly.
    let denied = engine
        .hybrid_search(
            &nexus_api::SearchRequestDto {
                text: "invoice".to_owned(),
                limit: 10,
                ..nexus_api::SearchRequestDto::default()
            },
            &[1.0, 0.0, 0.0],
            Some(&[]),
            10,
        )
        .expect("hybrid empty allowed");
    assert!(denied.is_empty());

    // Modality filtering excludes Text vectors when only Image is requested (`S5-P5.1-02`).
    let img_only = engine
        .hybrid_search_filtered(
            &nexus_api::SearchRequestDto {
                text: "nonexistent_term_xyz".to_owned(),
                limit: 10,
                ..nexus_api::SearchRequestDto::default()
            },
            &[1.0, 0.0, 0.0],
            Some(&["r1".to_owned()]),
            Some(&[nexus_semantic::ChunkModality::Image]),
            10,
        )
        .expect("image modality only");
    assert!(img_only.is_empty());

    let text_only = engine
        .hybrid_search_filtered(
            &nexus_api::SearchRequestDto {
                text: "nonexistent_term_xyz".to_owned(),
                limit: 10,
                ..nexus_api::SearchRequestDto::default()
            },
            &[1.0, 0.0, 0.0],
            Some(&["r1".to_owned()]),
            Some(&[nexus_semantic::ChunkModality::Text]),
            10,
        )
        .expect("text modality only");
    assert_eq!(text_only.len(), 2);
    assert_eq!(text_only[0].file_id, md_id);

    // Persistent SQLite consent_grants lifecycle (`DEBT-018`, S5-P5.2-02)
    let db_path = base.join("consent_persist.sqlite");
    {
        let mut s = EngineSession::open(&db_path).expect("open disk db");
        assert!(!s.is_consent_granted("openai", "cloud_inference").unwrap());
        s.grant_consent("g1", "OpenAI", "cloud_inference")
            .expect("grant");
        assert!(s.is_consent_granted("openai", "cloud_inference").unwrap());
    }
    {
        let mut s2 = EngineSession::open(&db_path).expect("reopen disk db");
        assert!(s2.is_consent_granted("openai", "cloud_inference").unwrap());
        assert_eq!(s2.list_consent_grants().unwrap().len(), 1);
        assert_eq!(s2.revoke_consent("openai", "cloud_inference").unwrap(), 1);
        assert!(!s2.is_consent_granted("openai", "cloud_inference").unwrap());
        let audit = s2.list_audit_log(10).unwrap();
        assert!(audit.iter().any(|a| a.action == "consent_granted"));
        assert!(audit.iter().any(|a| a.action == "consent_revoked"));
    }

    // S5-P5.3-02: Recommendations, dry-run tag organization plan, explicit approve/reject & audit
    let dup1_id = engine
        .exact_path_lookup("dup1.txt")
        .expect("lookup dup1")
        .expect("dup1 id");
    let dup2_id = engine
        .exact_path_lookup("dup2.txt")
        .expect("lookup dup2")
        .expect("dup2 id");
    assert!(engine.kg_ingest_file(dup1_id).expect("ingest dup1") >= 1);
    assert!(engine.kg_ingest_file(dup2_id).expect("ingest dup2") >= 1);
    let recs_p53 = engine
        .recommend_related_files(dup1_id, 0.5, 10)
        .expect("recommend");
    let dup2_rec = recs_p53
        .iter()
        .find(|r| r.file_id == dup2_id)
        .expect("dup2 recommended");
    assert!(dup2_rec.score > 0.0);
    assert!(dup2_rec.reasons.iter().any(|s| s.contains("graph entit")));
    assert!(
        dup2_rec
            .reasons
            .iter()
            .any(|s| s.contains("Same format (.txt)"))
    );

    let plan = engine
        .plan_tag_organization(md_id)
        .expect("plan dry-run tags");
    assert!(!plan.is_empty());
    assert!(plan.iter().all(|p| p.dry_run && p.requires_approval));
    assert!(plan.iter().all(|p| !p.already_attached));
    let first_tag = plan[0].tag.clone();

    // Reject records audit without attaching any tag.
    engine
        .reject_tag_suggestion(md_id, &first_tag, Some("not relevant"))
        .expect("reject");
    let plan_after_reject = engine.plan_tag_organization(md_id).expect("re-plan");
    assert!(
        !plan_after_reject
            .iter()
            .find(|p| p.tag == first_tag)
            .unwrap()
            .already_attached
    );
    assert!(
        engine
            .list_audit_log(20)
            .unwrap()
            .iter()
            .any(|a| a.action == "tag_suggestion_rejected")
    );

    // Invalid inputs rejected.
    assert_eq!(
        engine
            .approve_tag_suggestion(md_id, "bad\ntag", 0.5)
            .expect_err("ctrl char")
            .code,
        NexusErrorCode::InvalidArgument
    );
    assert_eq!(
        engine
            .approve_tag_suggestion(md_id, "ok", 1.5)
            .expect_err("oob conf")
            .code,
        NexusErrorCode::InvalidArgument
    );

    // Explicit approval attaches tag + writes audit + reflects in subsequent plan.
    engine
        .approve_tag_suggestion(md_id, &first_tag, plan[0].confidence as f64)
        .expect("approve");
    let plan_after_approve = engine.plan_tag_organization(md_id).expect("re-plan 2");
    assert!(
        plan_after_approve
            .iter()
            .find(|p| p.tag == first_tag)
            .unwrap()
            .already_attached
    );
    assert!(
        engine
            .list_audit_log(20)
            .unwrap()
            .iter()
            .any(|a| a.action == "tag_suggestion_approved")
    );

    // S6-P6.1-01: Autosave, crash recovery, external conflict guard & conflict copy
    let recovery_dir = base.join("recovery");
    let rec_s = engine
        .open_edit_session("rec-1", md_id)
        .expect("open rec-1");
    assert_eq!(rec_s.state, "active");
    let _ = engine
        .apply_edit_text("rec-1", "# Invoice\nDraft autosaved")
        .expect("edit rec-1");
    let nxrs_path = engine
        .autosave_edit_session("rec-1", &recovery_dir)
        .expect("autosave");
    assert!(nxrs_path.exists());
    assert!(engine.close_edit_session("rec-1"));
    assert!(!engine.close_edit_session("rec-1"));

    let drafts = engine
        .list_recovery_drafts(&recovery_dir)
        .expect("list drafts");
    assert_eq!(drafts.len(), 1);
    assert_eq!(drafts[0].session_id, "rec-1");
    assert_eq!(drafts[0].rel_path, "invoice_2026.md");

    // Simulate external modification before recovery
    fs::write(&note_path, "# Invoice\nExternal editor saved this").expect("external write");
    let recovered = engine
        .recover_edit_session("r1", &recovery_dir, "rec-1")
        .expect("recover");
    assert!(recovered.external_changed_since_open);
    assert_eq!(recovered.session.state, "recovered");
    assert_eq!(recovered.session.content, "# Invoice\nDraft autosaved");

    // Direct save refuses silent overwrite!
    let conflict_err = engine
        .save_edit_session("rec-1", "r1")
        .expect_err("must conflict");
    assert_eq!(conflict_err.code, NexusErrorCode::Conflict);
    assert_eq!(
        fs::read_to_string(&note_path).expect("read intact"),
        "# Invoice\nExternal editor saved this"
    );

    // Conflict copy preserves both versions safely & writes audit
    let copy_rel = engine
        .save_edit_session_as_conflict_copy("rec-1", "r1", "20261222T1400Z")
        .expect("conflict copy");
    assert!(copy_rel.contains("conflict 20261222T1400Z"));
    assert_eq!(
        fs::read_to_string(root.join(&copy_rel)).expect("read copy"),
        "# Invoice\nDraft autosaved"
    );
    assert!(
        engine
            .list_audit_log(30)
            .unwrap()
            .iter()
            .any(|a| a.action == "save_edit_conflict_copy")
    );
    assert!(
        engine
            .discard_recovery_draft(&recovery_dir, "rec-1")
            .expect("discard")
    );
    assert!(
        engine
            .list_recovery_drafts(&recovery_dir)
            .expect("list empty")
            .is_empty()
    );

    // S7-P7.3-01: Workflow allowlist, dry-run zero-side-effect invariant & EC-16 untrusted block
    let actions = engine.list_allowlisted_workflow_actions();
    assert_eq!(actions.len(), 3);
    assert!(actions.iter().all(|a| a.requires_approval));

    let dry = engine
        .preview_workflow_tag_rule("wf-1", "Tag MD", md_id, Some("md"), "auto-doc", false)
        .expect("dry run");
    assert_eq!(dry.len(), 1);
    assert_eq!(dry[0].outcome, "dry_run_preview");
    assert!(
        !engine
            .list_tags_for_file(md_id)
            .unwrap()
            .contains(&"auto-doc".to_owned())
    );

    let blocked = engine
        .preview_workflow_tag_rule("wf-1", "Tag MD", md_id, Some("md"), "evil-tag", true)
        .expect("blocked untrusted");
    assert_eq!(blocked.len(), 1);
    assert_eq!(blocked[0].outcome, "blocked_untrusted");
    assert!(
        engine
            .list_audit_log(40)
            .unwrap()
            .iter()
            .any(|a| a.outcome == "blocked_untrusted")
    );

    // S8-P8.1-01: Honest runtime security posture snapshot
    let posture = engine.security_posture().expect("security posture");
    assert!(!posture.sqlite_at_rest_encrypted);
    assert!(!posture.os_keystore_available);
    assert_eq!(posture.active_consent_grants, 0);
    assert!(posture.offline_first_enforced);
    assert!(posture.untrusted_firewall_active);
    assert!(!posture.e2e_sync_configured);

    let _ = fs::remove_dir_all(&base);
}
