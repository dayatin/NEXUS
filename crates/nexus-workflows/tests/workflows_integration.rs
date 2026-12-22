//! Integration tests for `nexus-workflows`: dry-run, approval gates, `EC-16` firewall & audit log.

use nexus_domain::Availability;
use nexus_kernel::RootId;
use nexus_storage::NexusStore;
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};
use nexus_workflows::{
    StepOutcome, WorkflowAction, WorkflowCondition, WorkflowEventContext, WorkflowRule,
    WorkflowTrigger, evaluate_rule, execute_workflow,
};

#[test]
fn dry_run_approval_gate_untrusted_firewall_and_sync_consent() {
    let mut store = NexusStore::open_in_memory(1_000).expect("store");
    let root = RootId("root-docs".into());
    store
        .upsert_root(&StorageRootRecord {
            id: root.clone(),
            label: "Docs".into(),
            canonical_uri: "file:///docs".into(),
            volume_uuid: None,
            availability: Availability::Online,
            sync_enabled: false,
            created_at_ms: 1_000,
        })
        .expect("root");
    let (fid, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: root.clone(),
                rel_path: "invoice_2026.pdf".into(),
                display_name: "invoice_2026.pdf".into(),
                ext: "pdf".into(),
                mime: "application/pdf".into(),
                size_bytes: 2_048,
                mtime_ms: 1_000,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1_000,
        )
        .expect("file");

    let mut rule = WorkflowRule::new(
        "rule-finance",
        "Tag & sync invoices",
        WorkflowTrigger::FileIndexed,
        WorkflowCondition {
            root_id: Some(root.clone()),
            ext: Some("pdf".into()),
            min_size_bytes: Some(1_000),
            has_tag: None,
            name_contains: Some("invoice".into()),
        },
        vec![
            WorkflowAction::AttachRuleTag {
                tag: "finance".into(),
            },
            WorkflowAction::QueueSyncUpload,
        ],
    );
    // Safe defaults verified.
    assert!(rule.dry_run);
    assert!(rule.requires_approval);

    let ctx = WorkflowEventContext {
        trigger: WorkflowTrigger::FileIndexed,
        file_id: fid,
        root_id: root.clone(),
        root_sync_enabled: false,
        display_name: "invoice_2026.pdf".into(),
        ext: "pdf".into(),
        size_bytes: 2_048,
        tags: vec![],
        source_is_untrusted_content: false,
    };

    // 1. Default dry-run produces previews with ZERO tag mutations.
    let dry = execute_workflow(&mut store, &rule, &ctx, true, 1_100).expect("dry");
    assert!(matches!(dry[0], StepOutcome::DryRunPreview { .. }));
    assert!(store.list_tags_for_file(fid).expect("tags").is_empty());

    // 2. Live mode without approval stops at AwaitingApproval.
    rule.dry_run = false;
    let wait = execute_workflow(&mut store, &rule, &ctx, false, 1_200).expect("wait");
    assert!(matches!(wait[0], StepOutcome::AwaitingApproval { .. }));
    assert!(store.list_tags_for_file(fid).expect("tags").is_empty());

    // 3. Hard EC-16 firewall: untrusted source content blocked EVEN when approval_granted = true!
    let mut untrusted_ctx = ctx.clone();
    untrusted_ctx.source_is_untrusted_content = true;
    let blk = execute_workflow(&mut store, &rule, &untrusted_ctx, true, 1_300).expect("blocked");
    assert!(matches!(blk[0], StepOutcome::BlockedUntrusted { .. }));
    assert!(matches!(blk[1], StepOutcome::BlockedUntrusted { .. }));
    assert!(store.list_tags_for_file(fid).expect("tags").is_empty());

    // 4. Trusted + approved executes AttachRuleTag, blocks QueueSyncUpload when sync_enabled = false.
    let ok = execute_workflow(&mut store, &rule, &ctx, true, 1_400).expect("ok");
    assert!(matches!(ok[0], StepOutcome::Executed { .. }));
    assert!(matches!(ok[1], StepOutcome::BlockedConsent { .. }));
    assert_eq!(
        store.list_tags_for_file(fid).expect("tags"),
        vec!["finance"]
    );

    // 5. Audit log recorded all steps honestly.
    let audit = store.recent_audit(20).expect("audit");
    assert_eq!(audit.len(), 8);
    assert!(audit.iter().any(|a| a.outcome == "blocked_untrusted"));
    assert!(audit.iter().any(|a| a.outcome == "blocked_consent"));
    assert!(audit.iter().any(|a| a.outcome == "ok"));

    // 6. Non-matching condition returns None.
    let mut non_match = ctx;
    non_match.ext = "txt".into();
    assert!(evaluate_rule(&rule, &non_match).is_none());
}
