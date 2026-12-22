//! Layer 5 `EngineSession` — Slice 3 (`S2-P2.2-03`):
//! AI classification & honest unavailable RAG, knowledge graph queries, storage analytics,
//! UTF-8 edit sessions, format support registry, workflow dry-run status, and honest sync status.

use crate::engine::{EngineSession, MAX_PAGE_LIMIT};
use nexus_ai::classify::{ClassificationCandidate, classify_file};
use nexus_domain::FileRef;
use nexus_editor::formats::{EditingTier, format_support_registry};
use nexus_editor::recovery::{discard_recovery, load_recovery, recover_session, write_autosave};
use nexus_editor::session::{
    DEFAULT_MAX_SESSION_BYTES, DEFAULT_MAX_UNDO_HISTORY, EditSession, EditSessionState,
};
use nexus_editor::{
    CsvDocument, LineEnding, TextDocument, VideoEditOp, WavEditRecipe, apply_wav_recipe,
    parse_wav_pcm16, validate_video_edit_plan,
};
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult};
use nexus_knowledge::{KnowledgeGraph, RecommendationReason};
use nexus_media::MediaLimits;
use nexus_storage::analytics::CleanupKind;
use nexus_workflows::{
    StepOutcome, WorkflowAction, WorkflowCondition, WorkflowEventContext, WorkflowRule,
    WorkflowTrigger, execute_workflow,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Serializable tag suggestion returned by deterministic file classification.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TagSuggestionDto {
    /// Suggested tag name.
    pub tag: String,
    /// Rule confidence score `[0.0, 1.0]`.
    pub confidence: f32,
    /// Human-readable rationale.
    pub reason: String,
    /// Provenance source (`"rule"`).
    pub source: String,
}

/// Serializable related-file link from the relational-projection knowledge graph.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RelatedFileDto {
    /// Related canonical file ID.
    pub file_id: u64,
    /// Number of shared entities meeting confidence floor.
    pub shared_entity_count: usize,
    /// Highest connecting edge confidence.
    pub max_confidence: f64,
}

/// Serializable explainable cross-document recommendation (`S5-P5.3-02`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecommendationDto {
    /// Recommended canonical file ID.
    pub file_id: u64,
    /// Deterministic combined score (higher = stronger relation).
    pub score: f64,
    /// Human-readable reasons backing this recommendation.
    pub reasons: Vec<String>,
}

/// Serializable approval-gated dry-run tag organization suggestion (`S5-P5.3-02`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OrganizationPlanItemDto {
    /// Target indexed file ID.
    pub file_id: u64,
    /// Suggested tag name.
    pub tag: String,
    /// Rule confidence score `[0.0, 1.0]`.
    pub confidence: f32,
    /// Human-readable rationale.
    pub reason: String,
    /// Provenance source (`"rule"`).
    pub source: String,
    /// True when the tag is already attached to this file.
    pub already_attached: bool,
    /// Mandatory approval invariant (`true`).
    pub requires_approval: bool,
    /// Mandatory dry-run invariant (`true` — planning never writes tags).
    pub dry_run: bool,
}

/// Serializable per-root storage aggregate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RootUsageDto {
    /// Storage root ID.
    pub root_id: String,
    /// Active file count.
    pub file_count: u64,
    /// Total bytes.
    pub total_bytes: u64,
}

/// Serializable per-extension storage aggregate.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionUsageDto {
    /// Lowercase extension (empty for extensionless files).
    pub ext: String,
    /// Active file count.
    pub file_count: u64,
    /// Total bytes.
    pub total_bytes: u64,
}

/// Serializable Storage Intelligence summary snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageSummaryDto {
    /// Total active indexed files.
    pub total_active_files: u64,
    /// Total indexed bytes.
    pub total_bytes: u64,
    /// Entries on offline/missing drives.
    pub offline_or_missing_files: u64,
    /// Reclaimable bytes across exact SHA-256 duplicates.
    pub reclaimable_duplicate_bytes: u64,
    /// Per-root usage sorted descending.
    pub by_root: Vec<RootUsageDto>,
    /// Per-extension usage sorted descending.
    pub by_extension: Vec<ExtensionUsageDto>,
}

/// Serializable approval-gated, read-only cleanup recommendation.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupRecDto {
    /// Recommendation category (`duplicate_copy`, `large_file`, `stale_file`, `missing_entry`).
    pub kind: String,
    /// Candidate canonical file IDs.
    pub file_ids: Vec<u64>,
    /// Estimated reclaimable bytes (`0` for missing entries).
    pub estimated_reclaim_bytes: u64,
    /// Honest human-readable explanation.
    pub reason: String,
    /// Mandatory approval invariant (`true`).
    pub requires_approval: bool,
    /// Mandatory dry-run invariant (`true`).
    pub dry_run: bool,
}

/// Serializable editor format support descriptor matching `formats.rs` honesty tiers.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatSupportDto {
    /// Lowercase format ID (`txt`, `md`, `csv`, `tsv`, `pdf`, `docx`, `odt`, `xlsx`, etc.).
    pub format_id: String,
    /// Honest current tier (`read_only` or `full_round_trip`).
    pub current_tier: String,
}

/// Detailed honest format-fidelity report entry (`S6-P6.2-02`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FormatFidelityDto {
    /// Lowercase format ID.
    pub format_id: String,
    /// Honest current verified tier.
    pub current_tier: String,
    /// Planned roadmap target tier.
    pub target_tier: String,
    /// Honest limitation, licensing, and safety note.
    pub note: String,
}

/// Result returned by non-destructive video recipe validation (`S6-P6.3-01`, `NFR-LIC-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoRecipeCheckDto {
    /// True when edit ops and target codec pass duration & `NFR-LIC-01` licensing gates.
    pub valid: bool,
    /// Normalized target codec name.
    pub target_codec: String,
    /// Honest runtime availability of video encoder (`false` pending `ENV-05`).
    pub encoder_available: bool,
    /// Human-readable status or limitation note.
    pub note: String,
}

/// Request parameters for non-destructive PCM16 WAV export (`S6-P6.3-01`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WavExportRequestDto {
    /// Optional trim range `(start_ms, end_ms)`.
    pub trim_ms: Option<(u64, u64)>,
    /// Linear fade-in frame count.
    pub fade_in_frames: usize,
    /// Linear fade-out frame count.
    pub fade_out_frames: usize,
    /// Optional target peak amplitude in `(0.0, 1.0]`.
    pub normalize_peak: Option<f32>,
    /// Relative destination filename/path inside the same root (never overwrites original).
    pub output_rel_path: String,
}

/// Serializable editor session state returned to Flutter UI.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditSessionDto {
    /// Session identifier.
    pub session_id: String,
    /// Root-relative path being edited.
    pub rel_path: String,
    /// Lifecycle state (`active`, `saved`, `conflict`, `recovered`, `discarded`).
    pub state: String,
    /// True when unsaved changes exist.
    pub is_dirty: bool,
    /// True when undo stack is non-empty.
    pub can_undo: bool,
    /// True when redo stack is non-empty.
    pub can_redo: bool,
    /// Current buffer text (UTF-8).
    pub content: String,
}

/// Serializable metadata for an `NXRS` crash-recovery draft (`S6-P6.1-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryDraftDto {
    /// Session identifier encoded in the recovery snapshot.
    pub session_id: String,
    /// Original root-relative file path.
    pub rel_path: String,
    /// Buffered byte length.
    pub byte_len: usize,
    /// Baseline modification timestamp when session opened (Unix ms).
    pub base_mtime_ms: i64,
}

/// Outcome returned when restoring an `NXRS` crash-recovery snapshot (`S6-P6.1-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryResultDto {
    /// Restored edit session state (`state == "recovered"`).
    pub session: EditSessionDto,
    /// True when the original file on disk changed or vanished since autosave open.
    pub external_changed_since_open: bool,
}

/// Serializable metadata describing a strictly allowlisted workflow action (`S7-P7.3-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowActionInfoDto {
    /// Action wire identifier (`attach_rule_tag`, `request_cleanup_review`, `queue_sync_upload`).
    pub id: String,
    /// Human-readable safety explanation.
    pub description: String,
    /// True when executing side effects requires explicit user approval.
    pub requires_approval: bool,
}

/// Serializable outcome returned by a dry-run workflow rule preview (`S7-P7.3-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkflowPreviewDto {
    /// Rule identifier.
    pub rule_id: String,
    /// Target indexed file ID.
    pub file_id: u64,
    /// Allowlisted action name.
    pub action: String,
    /// Explicit outcome (`dry_run_preview`, `blocked_untrusted`, `awaiting_approval`, `blocked_consent`, `executed`).
    pub outcome: String,
    /// Human-readable detail string.
    pub detail: String,
}

/// Honest runtime security and privacy posture snapshot (`S8-P8.1-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecurityPostureDto {
    /// True only when canonical SQLite at-rest encryption (SQLCipher/page crypto) is active (`DEBT-017`).
    pub sqlite_at_rest_encrypted: bool,
    /// True only when a platform-native OS keystore adapter is linked.
    pub os_keystore_available: bool,
    /// Number of currently active, non-revoked cloud consent grants (`default 0`).
    pub active_consent_grants: usize,
    /// Offline-first invariant enforced (zero unauthorized uploads).
    pub offline_first_enforced: bool,
    /// `EC-16` / `FR-AI-07` untrusted-content firewall active.
    pub untrusted_firewall_active: bool,
    /// True only when self-hosted E2E sync relay transport is configured (`DEBT-020`).
    pub e2e_sync_configured: bool,
    /// Transparent summary of open security debt.
    pub summary_note: String,
}

/// Detected formatting metadata for an active UTF-8 text/Markdown edit session (`S6-P6.2-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextMetaDto {
    /// True when the buffer starts with a UTF-8 BOM (`\xEF\xBB\xBF`).
    pub has_utf8_bom: bool,
    /// Detected line-ending convention (`lf`, `crlf`, or `mixed`).
    pub line_ending: String,
    /// True when the buffer ends with a trailing newline sequence.
    pub trailing_newline: bool,
    /// Parsed line count.
    pub line_count: usize,
}

/// Bounded tabular inspection snapshot for CSV/TSV edit sessions (`S6-P6.2-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabularPreviewDto {
    /// Active field delimiter (`","`, `"\t"`, etc.).
    pub delimiter: String,
    /// True when the buffer starts with a UTF-8 BOM.
    pub has_utf8_bom: bool,
    /// Detected line-ending convention (`lf`, `crlf`, or `mixed`).
    pub line_ending: String,
    /// Total parsed row count (may exceed `rows.len()` when capped by `max_rows`).
    pub row_count: usize,
    /// Parsed rows up to `max_rows` (leading zeros preserved as exact strings).
    pub rows: Vec<Vec<String>>,
    /// `(row, col)` coordinates of cells starting with formula-injection triggers.
    pub formula_risk_cells: Vec<(usize, usize)>,
}

/// Honest sync configuration & relay status (never claims connected when unconfigured!).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncStatusDto {
    /// True only when a real self-hosted relay transport is configured & active.
    pub configured: bool,
    /// True only when connected to a live relay.
    pub connected: bool,
    /// Human-readable honest status explanation.
    pub status_message: String,
}

impl EngineSession {
    /// Deterministically classify an indexed file without calling any LLM or modifying originals.
    ///
    /// When extracted chunks exist in SQLite, a bounded UTF-8 prefix (`<= 4 KiB`) is inspected as
    /// strictly untrusted data (`FR-AI-07`).
    pub fn classify_indexed_file(&self, file_id: u64) -> NexusResult<Vec<TagSuggestionDto>> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let chunk_sample = self
            .store
            .list_chunks_for_file(FileId(file_id))?
            .into_iter()
            .find_map(|c| c.text_excerpt)
            .unwrap_or_default();
        let bounded = truncate_utf8_bytes(&chunk_sample, MAX_CLASSIFY_EXCERPT_BYTES);
        let suggestions = classify_file(&ClassificationCandidate {
            file_id: file.id,
            display_name: &file.display_name,
            ext: &file.ext,
            mime: &file.mime,
            excerpt_sample: bounded,
        });
        Ok(suggestions
            .into_iter()
            .map(|s| TagSuggestionDto {
                tag: s.tag.to_owned(),
                confidence: s.confidence,
                reason: s.reason.to_owned(),
                source: s.source.to_owned(),
            })
            .collect())
    }

    /// Return explainable cross-document recommendations fusing KG entities, tags, and format (`S5-P5.3-02`).
    pub fn recommend_related_files(
        &self,
        file_id: u64,
        min_kg_confidence: f64,
        limit: usize,
    ) -> NexusResult<Vec<RecommendationDto>> {
        let recs = nexus_knowledge::recommend_related_files(
            &self.store,
            FileId(file_id),
            min_kg_confidence,
            limit.clamp(1, MAX_PAGE_LIMIT),
        )?;
        Ok(recs
            .into_iter()
            .map(|r| RecommendationDto {
                file_id: r.file_id.0,
                score: r.score,
                reasons: r.reasons.into_iter().map(format_reason).collect(),
            })
            .collect())
    }

    /// Generate a read-only, approval-gated tag organization plan (`dry_run = true`, zero writes).
    pub fn plan_tag_organization(&self, file_id: u64) -> NexusResult<Vec<OrganizationPlanItemDto>> {
        let suggestions = self.classify_indexed_file(file_id)?;
        let existing: std::collections::HashSet<String> = self
            .store
            .list_tags_for_file(FileId(file_id))?
            .into_iter()
            .map(|t| t.to_ascii_lowercase())
            .collect();
        Ok(suggestions
            .into_iter()
            .map(|s| {
                let already_attached = existing.contains(&s.tag.to_ascii_lowercase());
                OrganizationPlanItemDto {
                    file_id,
                    tag: s.tag,
                    confidence: s.confidence,
                    reason: s.reason,
                    source: s.source,
                    already_attached,
                    requires_approval: true,
                    dry_run: true,
                }
            })
            .collect())
    }

    /// Explicitly approve a suggested tag for `file_id`, attaching it with `ai_suggested` source & `tag_suggestion_approved` audit log.
    pub fn approve_tag_suggestion(
        &mut self,
        file_id: u64,
        tag: &str,
        confidence: f64,
    ) -> NexusResult<()> {
        let clean_tag = validate_suggested_tag(tag)?;
        if !confidence.is_finite() || !(0.0..=1.0).contains(&confidence) {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "confidence must be finite in [0.0, 1.0]",
                false,
            ));
        }
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        self.store
            .attach_tag(FileId(file_id), clean_tag, "ai_suggested", confidence)?;
        self.store.append_audit(
            "user",
            "tag_suggestion_approved",
            Some(&file.rel_path),
            "ok",
            Some(&format!(
                "{{\"file_id\":{file_id},\"tag\":{},\"confidence\":{confidence:.3}}}",
                serde_json::to_string(clean_tag).unwrap_or_else(|_| "\"\"".to_owned())
            )),
            now_ms(),
        )?;
        Ok(())
    }

    /// Explicitly reject a suggested tag for `file_id` (zero tag writes; recorded in `audit_log`).
    pub fn reject_tag_suggestion(
        &mut self,
        file_id: u64,
        tag: &str,
        reason: Option<&str>,
    ) -> NexusResult<()> {
        let clean_tag = validate_suggested_tag(tag)?;
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let meta = match reason.map(str::trim).filter(|s| !s.is_empty()) {
            Some(r) => format!(
                "{{\"file_id\":{file_id},\"tag\":{},\"reason\":{}}}",
                serde_json::to_string(clean_tag).unwrap_or_else(|_| "\"\"".to_owned()),
                serde_json::to_string(truncate_utf8_bytes(r, 256))
                    .unwrap_or_else(|_| "\"\"".to_owned()),
            ),
            None => format!(
                "{{\"file_id\":{file_id},\"tag\":{}}}",
                serde_json::to_string(clean_tag).unwrap_or_else(|_| "\"\"".to_owned()),
            ),
        };
        self.store.append_audit(
            "user",
            "tag_suggestion_rejected",
            Some(&file.rel_path),
            "ok",
            Some(&meta),
            now_ms(),
        )?;
        Ok(())
    }

    /// Honestly refuse RAG queries until a real local or consent-gated cloud LLM runtime is linked.
    pub fn ask_rag_honest(&self, _query: &str) -> NexusResult<String> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "No local LLM runtime or consented cloud AI adapter is configured (Stage 5 BUG-003 / OQ-08).",
            false,
        ))
    }

    /// Atomically ingest factual metadata entities/edges (format, folder, tags) into the KG (`S5-P5.3-01`).
    pub fn kg_ingest_file(&mut self, file_id: u64) -> NexusResult<usize> {
        nexus_knowledge::ingest_file_metadata_projection(&mut self.store, FileId(file_id), now_ms())
    }

    /// Query related indexed files sharing high-confidence entities in the SQLite knowledge graph.
    pub fn kg_related_files(
        &self,
        file_id: u64,
        min_confidence: f64,
        limit: usize,
    ) -> NexusResult<Vec<RelatedFileDto>> {
        Ok(KnowledgeGraph::related_files(
            &self.store,
            FileId(file_id),
            min_confidence,
            limit.clamp(1, MAX_PAGE_LIMIT),
        )?
        .into_iter()
        .map(|r| RelatedFileDto {
            file_id: r.file_id.0,
            shared_entity_count: r.shared_entity_count,
            max_confidence: r.max_confidence,
        })
        .collect())
    }

    /// Return read-only Storage Intelligence snapshot.
    pub fn storage_summary(&self) -> NexusResult<StorageSummaryDto> {
        let s = self.store.storage_summary("sha256")?;
        Ok(StorageSummaryDto {
            total_active_files: s.total_active_files,
            total_bytes: s.total_bytes,
            offline_or_missing_files: s.offline_or_missing_files,
            reclaimable_duplicate_bytes: s.reclaimable_duplicate_bytes,
            by_root: s
                .by_root
                .into_iter()
                .map(|r| RootUsageDto {
                    root_id: r.root_id.0,
                    file_count: r.file_count,
                    total_bytes: r.total_bytes,
                })
                .collect(),
            by_extension: s
                .by_extension
                .into_iter()
                .map(|e| ExtensionUsageDto {
                    ext: e.ext,
                    file_count: e.file_count,
                    total_bytes: e.total_bytes,
                })
                .collect(),
        })
    }

    /// Return largest indexed files (read-only).
    pub fn large_files(&self, min_bytes: u64, limit: usize) -> NexusResult<Vec<FileRef>> {
        self.store
            .large_files(min_bytes, limit.clamp(1, MAX_PAGE_LIMIT))
    }

    /// Return read-only, approval-gated cleanup recommendations (`dry_run = true`).
    pub fn cleanup_recommendations(
        &self,
        min_large_bytes: u64,
        stale_before_ms: i64,
        limit: usize,
    ) -> NexusResult<Vec<CleanupRecDto>> {
        Ok(self
            .store
            .cleanup_recommendations(
                "sha256",
                min_large_bytes,
                stale_before_ms,
                limit.clamp(1, MAX_PAGE_LIMIT),
            )?
            .into_iter()
            .map(|r| CleanupRecDto {
                kind: match r.kind {
                    CleanupKind::DuplicateCopy => "duplicate_copy",
                    CleanupKind::LargeFile => "large_file",
                    CleanupKind::StaleFile => "stale_file",
                    CleanupKind::MissingEntry => "missing_entry",
                }
                .to_owned(),
                file_ids: r.file_ids.into_iter().map(|id| id.0).collect(),
                estimated_reclaim_bytes: r.estimated_reclaim_bytes,
                reason: r.reason,
                requires_approval: r.requires_approval,
                dry_run: r.dry_run,
            })
            .collect())
    }

    /// Return honest per-format editing tier registry (`FullRoundTrip` vs `ReadOnly`).
    pub fn supported_edit_formats(&self) -> Vec<FormatSupportDto> {
        format_support_registry()
            .iter()
            .map(|f| FormatSupportDto {
                format_id: f.format_id.to_owned(),
                current_tier: match f.current_tier {
                    EditingTier::FullRoundTrip => "full_round_trip",
                    EditingTier::ReadOnly => "read_only",
                    _ => "partial",
                }
                .to_owned(),
            })
            .collect()
    }

    /// Return detailed honest format fidelity report covering target tiers and limitations (`S6-P6.2-02`).
    pub fn format_fidelity_report(&self) -> Vec<FormatFidelityDto> {
        let tier_str = |t: EditingTier| match t {
            EditingTier::FullRoundTrip => "full_round_trip",
            EditingTier::StructuredEdit => "structured_edit",
            EditingTier::Annotate => "annotate",
            EditingTier::ReadOnly => "read_only",
        };
        format_support_registry()
            .iter()
            .map(|f| FormatFidelityDto {
                format_id: f.format_id.to_owned(),
                current_tier: tier_str(f.current_tier).to_owned(),
                target_tier: tier_str(f.target_tier).to_owned(),
                note: f.note.to_owned(),
            })
            .collect()
    }

    /// Open a UTF-8 edit session for an indexed `txt`/`md`/`csv`/`tsv` file.
    pub fn open_edit_session(
        &mut self,
        session_id: &str,
        file_id: u64,
    ) -> NexusResult<EditSessionDto> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let ext = file.ext.to_ascii_lowercase();
        if !matches!(ext.as_str(), "txt" | "md" | "markdown" | "csv" | "tsv") {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "format '.{ext}' is currently ReadOnly (binary editor backend pending Stage 6)"
                ),
                false,
            ));
        }
        let root_path = self.canonical_root_path(&file.root_id.0)?;
        let session = EditSession::open(
            session_id,
            &root_path,
            &file.rel_path,
            DEFAULT_MAX_SESSION_BYTES,
            DEFAULT_MAX_UNDO_HISTORY,
        )?;
        let dto = session_to_dto(&session)?;
        self.edit_sessions.insert(session_id.to_owned(), session);
        Ok(dto)
    }

    /// Replace active edit-session buffer with new UTF-8 text (pushes previous state to undo stack).
    pub fn apply_edit_text(
        &mut self,
        session_id: &str,
        new_text: &str,
    ) -> NexusResult<EditSessionDto> {
        let session = self.edit_sessions.get_mut(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        session.apply_edit(new_text.as_bytes().to_vec());
        session_to_dto(session)
    }

    /// Undo the most recent edit in an active session.
    pub fn undo_edit(&mut self, session_id: &str) -> NexusResult<EditSessionDto> {
        let session = self.edit_sessions.get_mut(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        let _ = session.undo();
        session_to_dto(session)
    }

    /// Redo a previously undone edit in an active session.
    pub fn redo_edit(&mut self, session_id: &str) -> NexusResult<EditSessionDto> {
        let session = self.edit_sessions.get_mut(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        let _ = session.redo();
        session_to_dto(session)
    }

    /// Atomically save an active edit session (enforces `EC-11` external-edit conflict check).
    pub fn save_edit_session(
        &mut self,
        session_id: &str,
        root_id: &str,
    ) -> NexusResult<EditSessionDto> {
        let root_path = self.canonical_root_path(root_id)?;
        let session = self.edit_sessions.get_mut(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        session.save(&root_path)?;
        let rel = session.rel_path().to_owned();
        let dto = session_to_dto(session)?;
        self.store
            .append_audit("user", "save_edit", Some(&rel), "ok", None, now_ms())?;
        Ok(dto)
    }

    /// Save an active edit session as a non-clobbering sibling conflict copy inside `root_id` (`EC-11`).
    pub fn save_edit_session_as_conflict_copy(
        &mut self,
        session_id: &str,
        root_id: &str,
        stamp: &str,
    ) -> NexusResult<String> {
        let root_path = self.canonical_root_path(root_id)?;
        let session = self.edit_sessions.get(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        let copy_rel = session.save_conflict_copy(&root_path, stamp)?;
        self.store.append_audit(
            "user",
            "save_edit_conflict_copy",
            Some(&copy_rel),
            "ok",
            None,
            now_ms(),
        )?;
        Ok(copy_rel)
    }

    /// Close an active in-memory edit session without modifying the original file on disk.
    pub fn close_edit_session(&mut self, session_id: &str) -> bool {
        self.edit_sessions.remove(session_id).is_some()
    }

    /// Atomically persist an `NXRS` autosave crash-recovery snapshot for an active session (`S6-P6.1-01`).
    pub fn autosave_edit_session(
        &self,
        session_id: &str,
        recovery_dir: &Path,
    ) -> NexusResult<PathBuf> {
        let session = self.edit_sessions.get(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        write_autosave(recovery_dir, session)
    }

    /// List checksum-verified `NXRS` crash-recovery drafts in `recovery_dir`.
    pub fn list_recovery_drafts(&self, recovery_dir: &Path) -> NexusResult<Vec<RecoveryDraftDto>> {
        if !recovery_dir.exists() {
            return Ok(Vec::new());
        }
        let mut drafts = Vec::new();
        for entry in std::fs::read_dir(recovery_dir).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("cannot read recovery dir: {e}"),
                false,
            )
        })? {
            let entry = entry.map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("recovery dir entry error: {e}"),
                    false,
                )
            })?;
            let path = entry.path();
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if path.extension().and_then(|s| s.to_str()) != Some("nxrs") {
                continue;
            }
            if let Ok(snap) = load_recovery(recovery_dir, stem) {
                drafts.push(RecoveryDraftDto {
                    session_id: snap.session_id,
                    rel_path: snap.rel_path,
                    byte_len: snap.working_bytes.len(),
                    base_mtime_ms: snap.base_mtime_ms,
                });
            }
        }
        drafts.sort_by(|a, b| a.session_id.cmp(&b.session_id));
        Ok(drafts)
    }

    /// Restore an `NXRS` crash-recovery snapshot into `edit_sessions`, flagging external drift.
    pub fn recover_edit_session(
        &mut self,
        root_id: &str,
        recovery_dir: &Path,
        session_id: &str,
    ) -> NexusResult<RecoveryResultDto> {
        let root_path = self.canonical_root_path(root_id)?;
        let outcome = recover_session(
            &root_path,
            recovery_dir,
            session_id,
            DEFAULT_MAX_UNDO_HISTORY,
        )?;
        let dto = session_to_dto(&outcome.session)?;
        self.edit_sessions
            .insert(outcome.session.session_id().to_owned(), outcome.session);
        Ok(RecoveryResultDto {
            session: dto,
            external_changed_since_open: outcome.external_changed_since_open,
        })
    }

    /// Remove an `NXRS` crash-recovery snapshot from disk without touching user originals.
    pub fn discard_recovery_draft(
        &self,
        recovery_dir: &Path,
        session_id: &str,
    ) -> NexusResult<bool> {
        discard_recovery(recovery_dir, session_id)
    }

    /// Inspect BOM, line-ending, and line-count metadata of an active text/Markdown session (`S6-P6.2-01`).
    pub fn inspect_text_session(&self, session_id: &str) -> NexusResult<TextMetaDto> {
        let session = self.edit_sessions.get(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        let doc = TextDocument::parse(session.buffer())?;
        let meta = doc.meta();
        Ok(TextMetaDto {
            has_utf8_bom: meta.has_utf8_bom,
            line_ending: line_ending_wire(meta.line_ending).to_owned(),
            trailing_newline: meta.trailing_newline,
            line_count: doc.lines().len(),
        })
    }

    /// Replace or prepend YAML frontmatter in an active Markdown session preserving BOM/CRLF (`S6-P6.2-01`).
    pub fn set_markdown_frontmatter(
        &mut self,
        session_id: &str,
        yaml_body: &str,
    ) -> NexusResult<EditSessionDto> {
        let session = self.edit_sessions.get_mut(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        let mut doc = TextDocument::parse(session.buffer())?;
        doc.set_markdown_frontmatter(yaml_body);
        doc.apply_to_session(session);
        session_to_dto(session)
    }

    /// Parse and inspect an active CSV/TSV session with bounded row output and formula-risk detection (`S6-P6.2-01`).
    pub fn inspect_tabular_session(
        &self,
        session_id: &str,
        delimiter: char,
        max_rows: usize,
    ) -> NexusResult<TabularPreviewDto> {
        let session = self.edit_sessions.get(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        let doc = CsvDocument::parse(session.buffer(), delimiter)?;
        let row_cap = max_rows.clamp(1, 500);
        let formula_risk_cells = doc.formula_injection_cells();
        Ok(TabularPreviewDto {
            delimiter: delimiter.to_string(),
            has_utf8_bom: doc.has_utf8_bom(),
            line_ending: line_ending_wire(doc.line_ending()).to_owned(),
            row_count: doc.rows().len(),
            rows: doc.rows().iter().take(row_cap).cloned().collect(),
            formula_risk_cells,
        })
    }

    /// Validate a non-destructive video trim recipe against `NFR-LIC-01` banned codecs (`S6-P6.3-01`).
    pub fn validate_video_edit_recipe(
        &self,
        duration_ms: u64,
        trim_start_ms: u64,
        trim_end_ms: u64,
        target_codec: &str,
    ) -> NexusResult<VideoRecipeCheckDto> {
        let ops = [VideoEditOp::Trim {
            start_ms: trim_start_ms,
            end_ms: trim_end_ms,
        }];
        validate_video_edit_plan(duration_ms, &ops, target_codec, &MediaLimits::default())?;
        Ok(VideoRecipeCheckDto {
            valid: true,
            target_codec: target_codec.trim().to_ascii_lowercase(),
            encoder_available: false,
            note: "Recipe passes NFR-LIC-01 licensing gate; video export requires LGPL FFmpeg or OS encoder (ENV-05).".to_owned(),
        })
    }

    /// Export a non-destructive PCM16 WAV edit to a new sibling path inside the root (never modifies original).
    pub fn export_wav_edit_non_destructive(
        &mut self,
        file_id: u64,
        req: &WavExportRequestDto,
    ) -> NexusResult<String> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        if file.rel_path == req.output_rel_path {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "non-destructive WAV export must write to a distinct output_rel_path",
                false,
            ));
        }
        let root_path = self.canonical_root_path(&file.root_id.0)?;
        let src_abs = nexus_filesystem::resolve_within_root(&root_path, &file.rel_path)?;
        let dst_abs = nexus_filesystem::resolve_within_root(&root_path, &req.output_rel_path)?;
        if dst_abs.exists() {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                format!("export target already exists: '{}'", req.output_rel_path),
                false,
            ));
        }
        let meta = std::fs::metadata(&src_abs).map_err(|e| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("cannot stat WAV: {e}"),
                false,
            )
        })?;
        if meta.len() > nexus_editor::MAX_WAV_BYTES as u64 {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                "WAV source exceeds in-memory cap",
                false,
            ));
        }
        let raw = std::fs::read(&src_abs).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("cannot read WAV: {e}"),
                false,
            )
        })?;
        let limits = MediaLimits::default();
        let parsed = parse_wav_pcm16(&raw, &limits)?;
        let recipe = WavEditRecipe {
            trim_ms: req.trim_ms,
            fade_in_frames: req.fade_in_frames,
            fade_out_frames: req.fade_out_frames,
            normalize_peak: req.normalize_peak,
        };
        let encoded = apply_wav_recipe(&parsed, &recipe, &limits)?;
        nexus_filesystem::atomic_write_if_unchanged(
            &root_path,
            &req.output_rel_path,
            None,
            &encoded,
        )?;
        self.store.append_audit(
            "user",
            "export_wav_edit",
            Some(&req.output_rel_path),
            "ok",
            None,
            now_ms(),
        )?;
        Ok(req.output_rel_path.clone())
    }

    /// Update a single CSV/TSV cell inside an active edit session without numeric coercion (`S6-P6.2-01`).
    pub fn update_tabular_cell(
        &mut self,
        session_id: &str,
        delimiter: char,
        row: usize,
        col: usize,
        value: &str,
        neutralize_formulas: bool,
    ) -> NexusResult<EditSessionDto> {
        let session = self.edit_sessions.get_mut(session_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("edit session not found: '{session_id}'"),
                false,
            )
        })?;
        let mut doc = CsvDocument::parse(session.buffer(), delimiter)?;
        doc.set_cell(row, col, value)?;
        doc.apply_to_session(session, neutralize_formulas);
        session_to_dto(session)
    }

    /// Return strictly allowlisted workflow actions (arbitrary shell/JS/macro exec is unrepresentable).
    pub fn list_allowlisted_workflow_actions(&self) -> Vec<WorkflowActionInfoDto> {
        vec![
            WorkflowActionInfoDto {
                id: "attach_rule_tag".to_owned(),
                description:
                    "Attach a rule-sourced tag in canonical SQLite (never modifies files)."
                        .to_owned(),
                requires_approval: true,
            },
            WorkflowActionInfoDto {
                id: "request_cleanup_review".to_owned(),
                description:
                    "Queue a read-only dry-run cleanup review notice (never deletes originals)."
                        .to_owned(),
                requires_approval: true,
            },
            WorkflowActionInfoDto {
                id: "queue_sync_upload".to_owned(),
                description:
                    "Request an E2E encrypted upload only when root selective sync is opted in."
                        .to_owned(),
                requires_approval: true,
            },
        ]
    }

    /// Evaluate a tag workflow rule strictly in `dry_run = true` mode with `EC-16` untrusted guard (`S7-P7.3-01`).
    pub fn preview_workflow_tag_rule(
        &mut self,
        rule_id: &str,
        name: &str,
        file_id: u64,
        ext_filter: Option<&str>,
        tag: &str,
        source_is_untrusted_content: bool,
    ) -> NexusResult<Vec<WorkflowPreviewDto>> {
        let clean_tag = validate_suggested_tag(tag)?;
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let tags = self.store.list_tags_for_file(FileId(file_id))?;
        let rule = WorkflowRule::new(
            rule_id,
            name,
            WorkflowTrigger::FileIndexed,
            WorkflowCondition {
                ext: ext_filter.map(str::to_owned),
                ..WorkflowCondition::default()
            },
            vec![WorkflowAction::AttachRuleTag {
                tag: clean_tag.to_owned(),
            }],
        );
        let ctx = WorkflowEventContext {
            trigger: WorkflowTrigger::FileIndexed,
            file_id: file.id,
            root_id: file.root_id.clone(),
            root_sync_enabled: false,
            display_name: file.display_name,
            ext: file.ext,
            size_bytes: file.size_bytes,
            tags,
            source_is_untrusted_content,
        };
        let outcomes = execute_workflow(&mut self.store, &rule, &ctx, false, now_ms())?;
        Ok(outcomes
            .into_iter()
            .map(|o| {
                let (outcome, detail) = match o {
                    StepOutcome::DryRunPreview { action } => (
                        "dry_run_preview",
                        format!("Would run {action:?} (dry_run=true, zero side effects)"),
                    ),
                    StepOutcome::BlockedUntrusted { .. } => (
                        "blocked_untrusted",
                        "Blocked by EC-16 untrusted-content firewall (FR-AI-07)".to_owned(),
                    ),
                    StepOutcome::AwaitingApproval { .. } => (
                        "awaiting_approval",
                        "Paused awaiting explicit user approval".to_owned(),
                    ),
                    StepOutcome::BlockedConsent { .. } => (
                        "blocked_consent",
                        "Blocked because root selective sync opt-in is disabled".to_owned(),
                    ),
                    StepOutcome::Executed { .. } => ("executed", "Executed".to_owned()),
                };
                WorkflowPreviewDto {
                    rule_id: rule_id.to_owned(),
                    file_id,
                    action: "attach_rule_tag".to_owned(),
                    outcome: outcome.to_owned(),
                    detail,
                }
            })
            .collect())
    }

    /// Return honest runtime security & privacy posture snapshot (`S8-P8.1-01`).
    pub fn security_posture(&self) -> NexusResult<SecurityPostureDto> {
        let active_consent_grants = self
            .store
            .list_consent_grants()?
            .into_iter()
            .filter(|g| g.revoked_at_ms.is_none())
            .count();
        Ok(SecurityPostureDto {
            sqlite_at_rest_encrypted: false,
            os_keystore_available: false,
            active_consent_grants,
            offline_first_enforced: true,
            untrusted_firewall_active: true,
            e2e_sync_configured: false,
            summary_note: "XChaCha20-Poly1305/Argon2id/Ed25519 vault active; SQLite at-rest encryption (DEBT-017), OS keystore adapter, and self-hosted sync relay (DEBT-020) remain honestly pending.".to_owned(),
        })
    }

    /// Return honest sync status (no fake relay connection!).
    pub fn sync_status(&self) -> SyncStatusDto {
        SyncStatusDto {
            configured: false,
            connected: false,
            status_message: "Self-hosted E2E sync relay is not configured (Stage 8 DEBT-020)."
                .to_owned(),
        }
    }
}

fn session_to_dto(session: &EditSession) -> NexusResult<EditSessionDto> {
    let content = std::str::from_utf8(session.buffer())
        .map_err(|_| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "edit session buffer is not valid UTF-8",
                false,
            )
        })?
        .to_owned();
    let state = match session.state() {
        EditSessionState::Active => "active",
        EditSessionState::Saved => "saved",
        EditSessionState::Conflict => "conflict",
        EditSessionState::Recovered => "recovered",
        EditSessionState::Discarded => "discarded",
    }
    .to_owned();
    Ok(EditSessionDto {
        session_id: session.session_id().to_owned(),
        rel_path: session.rel_path().to_owned(),
        state,
        is_dirty: session.is_dirty(),
        can_undo: session.can_undo(),
        can_redo: session.can_redo(),
        content,
    })
}

const MAX_CLASSIFY_EXCERPT_BYTES: usize = 4096;
const MAX_SUGGESTED_TAG_BYTES: usize = 64;

fn validate_suggested_tag(tag: &str) -> NexusResult<&str> {
    let trimmed = tag.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_SUGGESTED_TAG_BYTES {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("suggested tag must be 1..={MAX_SUGGESTED_TAG_BYTES} bytes"),
            false,
        ));
    }
    if trimmed.chars().any(char::is_control) {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "suggested tag must not contain control characters",
            false,
        ));
    }
    Ok(trimmed)
}

fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = 0;
    for (idx, ch) in s.char_indices() {
        let next = idx + ch.len_utf8();
        if next > max_bytes {
            break;
        }
        end = next;
    }
    &s[..end]
}

fn line_ending_wire(le: LineEnding) -> &'static str {
    match le {
        LineEnding::Lf => "lf",
        LineEnding::CrLf => "crlf",
        LineEnding::Mixed => "mixed",
    }
}

fn format_reason(reason: RecommendationReason) -> String {
    match reason {
        RecommendationReason::SharedEntities { count: 1 } => "Shares 1 graph entity".to_owned(),
        RecommendationReason::SharedEntities { count } => {
            format!("Shares {count} graph entities")
        }
        RecommendationReason::SharedTag { tag } => format!("Shares tag '{tag}'"),
        RecommendationReason::SameFormat { ext } => format!("Same format (.{ext})"),
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

/// Serializable hybrid lexical + semantic RRF hit (`S5-P5.1-01`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HybridHitDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// Combined Reciprocal Rank Fusion score.
    pub rrf_score: f32,
    /// 1-based lexical rank if matched in Tantivy.
    pub lexical_rank: Option<usize>,
    /// 1-based semantic rank if matched in `QuantizedVectorStore`.
    pub semantic_rank: Option<usize>,
    /// Best-matching semantic chunk ID for citation provenance.
    pub best_chunk_id: Option<u64>,
    /// Best-matching semantic cosine similarity score.
    pub best_semantic_score: Option<f32>,
}

impl EngineSession {
    /// Initialize an in-memory `QuantizedVectorStore` (`NXV1`) for the given model ID and dim.
    pub fn open_vector_store(&mut self, model_id: &str, dim: usize) -> NexusResult<()> {
        self.vector_store = Some(nexus_semantic::QuantizedVectorStore::new(model_id, dim)?);
        Ok(())
    }

    /// Persist the active `NXV1` vector shard atomically with SHA-256 checksum verification.
    pub fn save_vector_shard(&self, path: impl AsRef<std::path::Path>) -> NexusResult<()> {
        let store = self.vector_store.as_ref().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "vector store is not open; call open_vector_store or load_vector_shard first",
                false,
            )
        })?;
        store.save_to_path(path)
    }

    /// Load and SHA-256-verify an `NXV1` vector shard from disk.
    pub fn load_vector_shard(&mut self, path: impl AsRef<std::path::Path>) -> NexusResult<usize> {
        let store = nexus_semantic::QuantizedVectorStore::load_from_path(path)?;
        let count = nexus_semantic::VectorIndex::live_count(&store);
        self.vector_store = Some(store);
        Ok(count)
    }

    /// Return count of live (non-tombstoned) vectors in the active `NXV1` store.
    pub fn vector_live_count(&self) -> NexusResult<usize> {
        let store = self.vector_store.as_ref().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "vector store is not open",
                false,
            )
        })?;
        Ok(nexus_semantic::VectorIndex::live_count(store))
    }

    /// Insert or update a single real embedding vector inside the active `NXV1` store.
    pub fn upsert_chunk_vector(
        &mut self,
        chunk_id: u64,
        file_id: u64,
        root_id: &str,
        modality: nexus_semantic::ChunkModality,
        embedding: &[f32],
    ) -> NexusResult<()> {
        use nexus_semantic::VectorIndex;
        let store = self.vector_store.as_mut().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "vector store is not open",
                false,
            )
        })?;
        let rid = nexus_kernel::RootId(root_id.to_owned());
        store.upsert(nexus_semantic::VectorRecord {
            chunk_id,
            file_id: FileId(file_id),
            root_id: &rid,
            modality,
            embedding,
        })
    }

    /// Run permission-aware hybrid lexical (Tantivy) + semantic (`NXV1`) RRF fusion search (`S5-P5.1-01`).
    pub fn hybrid_search(
        &self,
        req: &crate::slice2::SearchRequestDto,
        query_embedding: &[f32],
        allowed_roots: Option<&[String]>,
        limit: usize,
    ) -> NexusResult<Vec<HybridHitDto>> {
        self.hybrid_search_filtered(req, query_embedding, allowed_roots, None, limit)
    }

    /// Run permission- and modality-isolated hybrid lexical + semantic RRF fusion search (`S5-P5.1-02`).
    pub fn hybrid_search_filtered(
        &self,
        req: &crate::slice2::SearchRequestDto,
        query_embedding: &[f32],
        allowed_roots: Option<&[String]>,
        allowed_modalities: Option<&[nexus_semantic::ChunkModality]>,
        limit: usize,
    ) -> NexusResult<Vec<HybridHitDto>> {
        use nexus_semantic::{RrfConfig, VectorIndex, VectorSearchFilter, rrf_fuse};
        use std::collections::HashSet;

        let search_idx = self.search_index.as_ref().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "search index is not open",
                false,
            )
        })?;
        let vec_store = self.vector_store.as_ref().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "vector store is not open",
                false,
            )
        })?;

        let allowed_set: Option<HashSet<nexus_kernel::RootId>> = allowed_roots.map(|roots| {
            roots
                .iter()
                .map(|r| nexus_kernel::RootId(r.clone()))
                .collect()
        });
        let allowed_mod_set: Option<HashSet<nexus_semantic::ChunkModality>> =
            allowed_modalities.map(|m| m.iter().copied().collect());

        let lex_hits = search_idx.search(&nexus_search::SearchQuery {
            text: req.text.clone(),
            root_id: req
                .root_id
                .as_deref()
                .map(|s| nexus_kernel::RootId(s.to_owned())),
            ext: req.ext.clone(),
            tag: req.tag.clone(),
            min_size_bytes: req.min_size_bytes,
            fuzzy: req.fuzzy,
            limit: limit.clamp(1, MAX_PAGE_LIMIT),
            offset: 0,
        })?;
        // Strict root isolation on lexical hits as well when `allowed_roots` is supplied.
        let filtered_lex: Vec<nexus_search::SearchHit> = if let Some(allowed) = &allowed_set {
            lex_hits
                .into_iter()
                .filter(|h| {
                    self.store
                        .get_file(h.file_id)
                        .ok()
                        .flatten()
                        .is_some_and(|f| allowed.contains(&f.root_id))
                })
                .collect()
        } else {
            lex_hits
        };

        let sem_hits = vec_store.search(
            query_embedding,
            &VectorSearchFilter {
                allowed_roots: allowed_set,
                allowed_modalities: allowed_mod_set,
                limit: limit.clamp(1, MAX_PAGE_LIMIT),
            },
        )?;

        let fused = rrf_fuse(
            &filtered_lex,
            &sem_hits,
            &RrfConfig {
                limit: limit.clamp(1, MAX_PAGE_LIMIT),
                ..RrfConfig::default()
            },
        );
        Ok(fused
            .into_iter()
            .map(|h| HybridHitDto {
                file_id: h.file_id.0,
                rrf_score: h.rrf_score,
                lexical_rank: h.lexical_rank,
                semantic_rank: h.semantic_rank,
                best_chunk_id: h.best_chunk_id,
                best_semantic_score: h.best_semantic_score,
            })
            .collect())
    }
}

/// Serializable persisted opt-in consent grant (`DEBT-018`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConsentGrantDto {
    /// Unique grant identifier.
    pub id: String,
    /// Normalized lowercase provider ID.
    pub provider: String,
    /// Scope string (`cloud_inference`, `cloud_embedding`, etc.).
    pub scope: String,
    /// Grant creation timestamp (Unix ms).
    pub granted_at_ms: i64,
    /// Optional revocation timestamp (`None` = active).
    pub revoked_at_ms: Option<i64>,
}

impl EngineSession {
    /// Persist an explicit opt-in consent grant to canonical SQLite `consent_grants` (`DEBT-018`).
    pub fn grant_consent(
        &mut self,
        id: &str,
        provider: &str,
        scope: &str,
    ) -> NexusResult<ConsentGrantDto> {
        let now = now_ms();
        let rec = self.store.grant_consent(id, provider, scope, now)?;
        self.store.append_audit(
            "user",
            "consent_granted",
            Some(&format!("{}:{}", rec.provider, rec.scope)),
            "ok",
            None,
            now,
        )?;
        Ok(ConsentGrantDto {
            id: rec.id,
            provider: rec.provider,
            scope: rec.scope,
            granted_at_ms: rec.granted_at_ms,
            revoked_at_ms: rec.revoked_at_ms,
        })
    }

    /// Immediately revoke active consent grants for `(provider, scope)` in SQLite.
    pub fn revoke_consent(&mut self, provider: &str, scope: &str) -> NexusResult<usize> {
        let now = now_ms();
        let count = self.store.revoke_consent(provider, scope, now)?;
        self.store.append_audit(
            "user",
            "consent_revoked",
            Some(&format!("{provider}:{scope}")),
            "ok",
            Some(&format!("{{\"count\":{count}}}")),
            now,
        )?;
        Ok(count)
    }

    /// Check whether an active, non-revoked consent grant exists in SQLite (`default OFF`).
    pub fn is_consent_granted(&self, provider: &str, scope: &str) -> NexusResult<bool> {
        self.store.is_consent_granted(provider, scope)
    }

    /// List all persisted consent grants (active and revoked).
    pub fn list_consent_grants(&self) -> NexusResult<Vec<ConsentGrantDto>> {
        Ok(self
            .store
            .list_consent_grants()?
            .into_iter()
            .map(|r| ConsentGrantDto {
                id: r.id,
                provider: r.provider,
                scope: r.scope,
                granted_at_ms: r.granted_at_ms,
                revoked_at_ms: r.revoked_at_ms,
            })
            .collect())
    }

    /// Export canonical metadata (`roots`, `collections`, `consent_grants`, recent `audit_log`)
    /// into an `NXBK` v1 `Argon2id` + `XChaCha20-Poly1305` encrypted snapshot (`GA-04`).
    ///
    /// Refuses to overwrite an existing `dest_path`, writes atomically via a sibling temp file,
    /// and never logs or persists `passphrase`. Does not claim live DB page encryption (`DEBT-017`).
    pub fn export_encrypted_metadata_snapshot(
        &mut self,
        dest_path: &Path,
        passphrase: &[u8],
        kdf_params: nexus_crypto::Argon2Params,
    ) -> NexusResult<usize> {
        if dest_path.exists() {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                "snapshot destination already exists; refusing to overwrite",
                false,
            ));
        }
        let payload = serde_json::json!({
            "format": "nexus_metadata_snapshot",
            "version": 1,
            "schema_version": self.schema_version()?,
            "roots": self.list_roots()?,
            "collections": self.list_collections()?,
            "consent_grants": self.list_consent_grants()?,
            "audit_log": self.list_audit_log(MAX_PAGE_LIMIT)?,
        });
        let raw = serde_json::to_vec(&payload).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("snapshot serialization failed: {e}"),
                false,
            )
        })?;
        let sealed = nexus_crypto::seal_snapshot(&raw, passphrase, kdf_params)?;
        let parent = dest_path.parent().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "snapshot destination has no parent directory",
                false,
            )
        })?;
        let file_name = dest_path
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    "snapshot destination has invalid filename",
                    false,
                )
            })?;
        nexus_filesystem::atomic_write_if_unchanged(parent, file_name, None, &sealed)?;
        self.store.append_audit(
            "user",
            "export_encrypted_snapshot",
            Some(file_name),
            "ok",
            Some(&format!("{{\"bytes\":{}}}", sealed.len())),
            now_ms(),
        )?;
        Ok(sealed.len())
    }

    /// Authenticate, decrypt, and JSON-validate an `NXBK` v1 metadata snapshot without modifying the live DB.
    pub fn verify_encrypted_metadata_snapshot(
        &self,
        snapshot_path: &Path,
        passphrase: &[u8],
    ) -> NexusResult<usize> {
        let meta = std::fs::metadata(snapshot_path).map_err(|e| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("cannot stat snapshot: {e}"),
                false,
            )
        })?;
        if meta.len() > (nexus_crypto::MAX_SNAPSHOT_BYTES + 256) as u64 {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                "snapshot file exceeds maximum allowed size",
                false,
            ));
        }
        let blob = std::fs::read(snapshot_path).map_err(|e| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("cannot read snapshot: {e}"),
                false,
            )
        })?;
        let plain = nexus_crypto::open_snapshot(&blob, passphrase)?;
        let parsed: serde_json::Value = serde_json::from_slice(&plain).map_err(|e| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                format!("decrypted snapshot is not valid JSON: {e}"),
                false,
            )
        })?;
        if parsed.get("format").and_then(|v| v.as_str()) != Some("nexus_metadata_snapshot") {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "unexpected metadata snapshot format marker",
                false,
            ));
        }
        Ok(plain.len())
    }
}
