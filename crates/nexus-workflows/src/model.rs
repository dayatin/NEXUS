//! Safe, typed workflow trigger, condition, action, and outcome models (`FR-WF-01`).
//!
//! Arbitrary shell commands, scripts, or instructions parsed from untrusted file
//! content are structurally unrepresentable in [`WorkflowAction`] (`FR-AI-07`).

use nexus_kernel::{FileId, RootId};

/// Event category that can trigger a [`WorkflowRule`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkflowTrigger {
    /// Fired when a file is indexed or reconciled.
    FileIndexed,
    /// Fired when a manual or rule tag is attached.
    TagAdded,
    /// Fired when an exact duplicate group is discovered.
    DuplicateFound,
    /// Fired only on explicit user invocation.
    Manual,
}

/// Deterministic condition filter (all populated fields must match).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorkflowCondition {
    /// Optional storage root constraint.
    pub root_id: Option<RootId>,
    /// Optional lowercase extension constraint (without leading dot).
    pub ext: Option<String>,
    /// Optional minimum file size in bytes.
    pub min_size_bytes: Option<u64>,
    /// Optional required existing tag.
    pub has_tag: Option<String>,
    /// Optional case-insensitive literal substring in display filename.
    pub name_contains: Option<String>,
}

/// Strictly typed, allowlisted workflow actions (no shell/JS/macro execution).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WorkflowAction {
    /// Attach a rule-sourced tag inside canonical SQLite (`file_tags.source = "rule"`).
    AttachRuleTag {
        /// Tag name to attach.
        tag: String,
    },
    /// Queue a dry-run cleanup review notice (never deletes user originals).
    RequestCleanupReview {
        /// Human-readable rationale.
        reason: String,
    },
    /// Request an encrypted sync upload (requires active selective sync opt-in).
    QueueSyncUpload,
}

/// User-authored automation rule defaulting safely to `dry_run = true` and `requires_approval = true`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkflowRule {
    /// Stable rule ID used in audit logs (`workflow:<id>`).
    pub id: String,
    /// Human-readable rule label.
    pub name: String,
    /// Whether this rule is active.
    pub enabled: bool,
    /// Event trigger category.
    pub trigger: WorkflowTrigger,
    /// Deterministic filter conditions.
    pub condition: WorkflowCondition,
    /// Ordered typed actions.
    pub actions: Vec<WorkflowAction>,
    /// Preview-only mode (default `true` — zero mutations).
    pub dry_run: bool,
    /// Explicit approval gate for side effects (default `true`).
    pub requires_approval: bool,
}

impl WorkflowRule {
    /// Construct a new safe-by-default rule (`dry_run = true`, `requires_approval = true`).
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        trigger: WorkflowTrigger,
        condition: WorkflowCondition,
        actions: Vec<WorkflowAction>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            enabled: true,
            trigger,
            condition,
            actions,
            dry_run: true,
            requires_approval: true,
        }
    }
}

/// Runtime event snapshot evaluated against a [`WorkflowRule`].
#[derive(Clone, Debug)]
pub struct WorkflowEventContext {
    /// Trigger that occurred.
    pub trigger: WorkflowTrigger,
    /// Target file ID.
    pub file_id: FileId,
    /// Owning storage root ID.
    pub root_id: RootId,
    /// Whether `sync_enabled` is turned on for the owning root.
    pub root_sync_enabled: bool,
    /// Display filename (treated as untrusted data).
    pub display_name: String,
    /// Lowercase extension.
    pub ext: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Current tags attached to the file.
    pub tags: Vec<String>,
    /// Mandatory `FR-AI-07` / `EC-16` provenance flag: `true` if trigger originated from
    /// untrusted file text, OCR, transcript, or archive content.
    pub source_is_untrusted_content: bool,
}

/// Deterministic planned step produced by [`crate::evaluate_rule`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlannedStep {
    /// Owning rule ID.
    pub rule_id: String,
    /// Target file ID.
    pub file_id: FileId,
    /// Planned typed action.
    pub action: WorkflowAction,
}

/// Explicit outcome recorded per workflow step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StepOutcome {
    /// Rule ran in preview-only mode; zero side effects executed.
    DryRunPreview {
        /// Planned action preview.
        action: WorkflowAction,
    },
    /// Action executed safely with audit entry written.
    Executed {
        /// Completed action.
        action: WorkflowAction,
    },
    /// Paused awaiting explicit user approval (zero side effects).
    AwaitingApproval {
        /// Pending action.
        action: WorkflowAction,
    },
    /// Hard-blocked because trigger originated from untrusted content (`EC-16`).
    BlockedUntrusted {
        /// Refused action.
        action: WorkflowAction,
    },
    /// Blocked because selective sync opt-in is disabled (`FR-SYNC-02`).
    BlockedConsent {
        /// Refused action.
        action: WorkflowAction,
    },
}
