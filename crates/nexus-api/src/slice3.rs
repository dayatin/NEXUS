//! Layer 5 `EngineSession` — Slice 3 (`S2-P2.2-03`):
//! AI classification & honest unavailable RAG, knowledge graph queries, storage analytics,
//! UTF-8 edit sessions, format support registry, workflow dry-run status, and honest sync status.

use crate::engine::{EngineSession, MAX_PAGE_LIMIT};
use nexus_ai::classify::{ClassificationCandidate, classify_file};
use nexus_domain::FileRef;
use nexus_editor::formats::{EditingTier, format_support_registry};
use nexus_editor::session::{DEFAULT_MAX_SESSION_BYTES, DEFAULT_MAX_UNDO_HISTORY, EditSession};
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult};
use nexus_knowledge::KnowledgeGraph;
use nexus_storage::analytics::CleanupKind;
use serde::{Deserialize, Serialize};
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

/// Serializable editor session state returned to Flutter UI.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditSessionDto {
    /// Session identifier.
    pub session_id: String,
    /// Root-relative path being edited.
    pub rel_path: String,
    /// True when unsaved changes exist.
    pub is_dirty: bool,
    /// True when undo stack is non-empty.
    pub can_undo: bool,
    /// True when redo stack is non-empty.
    pub can_redo: bool,
    /// Current buffer text (UTF-8).
    pub content: String,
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
    pub fn classify_indexed_file(&self, file_id: u64) -> NexusResult<Vec<TagSuggestionDto>> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let suggestions = classify_file(&ClassificationCandidate {
            file_id: file.id,
            display_name: &file.display_name,
            ext: &file.ext,
            mime: &file.mime,
            excerpt_sample: "",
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

    /// Honestly refuse RAG queries until a real local or consent-gated cloud LLM runtime is linked.
    pub fn ask_rag_honest(&self, _query: &str) -> NexusResult<String> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "No local LLM runtime or consented cloud AI adapter is configured (Stage 5 BUG-003 / OQ-08).",
            false,
        ))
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
    Ok(EditSessionDto {
        session_id: session.session_id().to_owned(),
        rel_path: session.rel_path().to_owned(),
        is_dirty: session.is_dirty(),
        can_undo: session.can_undo(),
        can_redo: session.can_redo(),
        content,
    })
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}
