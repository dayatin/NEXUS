//! Deterministic workflow evaluator, `EC-16` untrusted-trigger firewall & audit logger.

use crate::model::{PlannedStep, StepOutcome, WorkflowAction, WorkflowEventContext, WorkflowRule};
use nexus_kernel::NexusResult;
use nexus_storage::NexusStore;

/// Evaluate whether `rule` matches `ctx` deterministically, returning planned steps if matched.
pub fn evaluate_rule(rule: &WorkflowRule, ctx: &WorkflowEventContext) -> Option<Vec<PlannedStep>> {
    if !rule.enabled || rule.trigger != ctx.trigger {
        return None;
    }
    let cond = &rule.condition;
    if let Some(root) = &cond.root_id
        && root != &ctx.root_id
    {
        return None;
    }
    if let Some(ext) = &cond.ext
        && !ctx.ext.eq_ignore_ascii_case(ext.trim())
    {
        return None;
    }
    if let Some(min_sz) = cond.min_size_bytes
        && ctx.size_bytes < min_sz
    {
        return None;
    }
    if let Some(tag) = &cond.has_tag
        && !ctx.tags.iter().any(|t| t == tag)
    {
        return None;
    }
    if let Some(needle) = &cond.name_contains
        && !ctx
            .display_name
            .to_lowercase()
            .contains(&needle.to_lowercase())
    {
        return None;
    }
    let steps = rule
        .actions
        .iter()
        .cloned()
        .map(|action| PlannedStep {
            rule_id: rule.id.clone(),
            file_id: ctx.file_id,
            action,
        })
        .collect();
    Some(steps)
}

/// Evaluate and run `rule` against `ctx` with strict dry-run, approval, untrusted & audit gates.
pub fn execute_workflow(
    store: &mut NexusStore,
    rule: &WorkflowRule,
    ctx: &WorkflowEventContext,
    approval_granted: bool,
    now_ms: i64,
) -> NexusResult<Vec<StepOutcome>> {
    let Some(steps) = evaluate_rule(rule, ctx) else {
        return Ok(Vec::new());
    };
    let actor = format!("workflow:{}", rule.id);
    let target = format!("file:{}", ctx.file_id.0);
    let mut outcomes = Vec::with_capacity(steps.len());

    for step in steps {
        // Hard EC-16 firewall: untrusted file/OCR/transcript content can NEVER trigger side effects.
        if ctx.source_is_untrusted_content {
            store.append_audit(
                &actor,
                action_name(&step.action),
                Some(&target),
                "blocked_untrusted",
                None,
                now_ms,
            )?;
            outcomes.push(StepOutcome::BlockedUntrusted {
                action: step.action,
            });
            continue;
        }

        if rule.dry_run {
            store.append_audit(
                &actor,
                action_name(&step.action),
                Some(&target),
                "dry_run",
                None,
                now_ms,
            )?;
            outcomes.push(StepOutcome::DryRunPreview {
                action: step.action,
            });
            continue;
        }

        if rule.requires_approval && !approval_granted {
            store.append_audit(
                &actor,
                action_name(&step.action),
                Some(&target),
                "awaiting_approval",
                None,
                now_ms,
            )?;
            outcomes.push(StepOutcome::AwaitingApproval {
                action: step.action,
            });
            continue;
        }

        match &step.action {
            WorkflowAction::AttachRuleTag { tag } => {
                store.attach_tag(ctx.file_id, tag, "rule", 1.0)?;
                store.append_audit(&actor, "attach_rule_tag", Some(&target), "ok", None, now_ms)?;
                outcomes.push(StepOutcome::Executed {
                    action: step.action,
                });
            }
            WorkflowAction::RequestCleanupReview { .. } => {
                // Always read-only review notice; never deletes or moves user originals.
                store.append_audit(
                    &actor,
                    "request_cleanup_review",
                    Some(&target),
                    "queued_review",
                    None,
                    now_ms,
                )?;
                outcomes.push(StepOutcome::Executed {
                    action: step.action,
                });
            }
            WorkflowAction::QueueSyncUpload => {
                if !ctx.root_sync_enabled {
                    store.append_audit(
                        &actor,
                        "queue_sync_upload",
                        Some(&target),
                        "blocked_consent",
                        None,
                        now_ms,
                    )?;
                    outcomes.push(StepOutcome::BlockedConsent {
                        action: step.action,
                    });
                } else {
                    store.append_audit(
                        &actor,
                        "queue_sync_upload",
                        Some(&target),
                        "queued",
                        None,
                        now_ms,
                    )?;
                    outcomes.push(StepOutcome::Executed {
                        action: step.action,
                    });
                }
            }
        }
    }

    Ok(outcomes)
}

fn action_name(action: &WorkflowAction) -> &'static str {
    match action {
        WorkflowAction::AttachRuleTag { .. } => "attach_rule_tag",
        WorkflowAction::RequestCleanupReview { .. } => "request_cleanup_review",
        WorkflowAction::QueueSyncUpload => "queue_sync_upload",
    }
}
