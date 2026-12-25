//! Layer 5 `EngineSession` Ã¢â‚¬â€ Slice 3 (`S2-P2.2-03`):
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

/// Timestamped media citation locator exposed across `nexus-api` and `nexus-frb-glue` (`Subphase 6.2.3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaLocatorDto {
    /// Locator kind (`timestamp_ms`).
    pub kind: String,
    /// Segment start time in milliseconds.
    pub start_ms: u64,
    /// Segment end time in milliseconds.
    pub end_ms: u64,
    /// Bounded untrusted transcript excerpt.
    pub excerpt: String,
}

/// Summary returned after policy-governed Whisper + optional CLAP audio indexing (`Subphase 6.2.3`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AudioIndexResultDto {
    /// Canonical indexed file ID.
    pub file_id: u64,
    /// Transcript chunks inserted into SQLite/Tantivy.
    pub transcript_chunks_indexed: usize,
    /// Transcript vectors inserted into `text_semantic.nxv1`.
    pub text_vectors_indexed: usize,
    /// Audio-event vectors inserted into `audio_event.nxv1`.
    pub audio_event_vectors_indexed: usize,
    /// Optional policy throttle/pause reason.
    pub throttle_reason: Option<String>,
    /// `indexed`, `paused`, or `unavailable`.
    pub status: String,
    /// Timestamped transcript locators persisted for this media file.
    pub locators: Vec<MediaLocatorDto>,
}

/// Result returned after policy-governed visual/keyframe + OCR indexing (`Subphase 6.2.2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualIndexResultDto {
    /// Canonical indexed file ID.
    pub file_id: u64,
    /// Number of image or video keyframe vectors written to `visual_semantic.nxv1`.
    pub visual_vectors_indexed: usize,
    /// Number of OCR text chunks indexed into SQLite/Tantivy.
    pub ocr_chunks_indexed: usize,
    /// Optional policy throttle/pause reason (`battery_low`, `thermal_critical`, etc.).
    pub throttle_reason: Option<String>,
    /// `indexed`, `paused`, or `unavailable`.
    pub status: String,
}

/// Wire DTO mirror of [`nexus_ai::ModelPackSpec`] (`Subphase 6.2.1` expanded).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelPackDto {
    /// Stable pack ID (`text_docs`, `visual_search`, `speech_audio`).
    pub id: String,
    /// Human-readable pack title.
    pub display_name: String,
    /// Capabilities unlocked offline by this pack.
    pub description: String,
    /// Included model names.
    pub models: Vec<String>,
    /// SPDX license identifier (`Apache-2.0` / `MIT`).
    pub license_spdx: String,
    /// Informational on-disk size estimate in bytes.
    pub estimated_bytes: u64,
    /// Recommended free RAM in bytes.
    pub min_ram_bytes: u64,
    /// Associated `NXV1` vector shard filenames.
    pub target_shards: Vec<String>,
    /// True only when local model weights are detected on disk.
    pub installed: bool,
    /// True when a valid 64-char SHA-256 stamp file exists alongside weights.
    pub checksum_present: bool,
    /// True **only** when every entry in `SHA256SUM` matched its real computed SHA-256 digest.
    #[serde(default)]
    pub checksum_verified: bool,
    /// Honest installation/integrity status (`not_installed`, `unverified`, `checksum_mismatch`, `verified`).
    pub status: String,
    /// Concise integrity summary explaining `status`.
    #[serde(default)]
    pub verification_detail: String,
    /// Local target directory path.
    pub pack_dir: String,
}

impl From<nexus_ai::ModelPackSpec> for ModelPackDto {
    fn from(p: nexus_ai::ModelPackSpec) -> Self {
        Self {
            id: p.id.as_str().to_owned(),
            display_name: p.display_name.to_owned(),
            description: p.description.to_owned(),
            models: p.models.into_iter().map(str::to_owned).collect(),
            license_spdx: p.license_spdx.to_owned(),
            estimated_bytes: p.estimated_bytes,
            min_ram_bytes: p.min_ram_bytes,
            target_shards: p.target_shards.into_iter().map(str::to_owned).collect(),
            installed: p.installed,
            checksum_present: p.checksum_present,
            checksum_verified: p.checksum_verified,
            status: p.status.to_owned(),
            verification_detail: p.verification_detail,
            pack_dir: p.pack_dir.to_string_lossy().into_owned(),
        }
    }
}

/// Summary status for the 3-shard `NXV1` multimodal vector store & optional CLIs (`Subphase 6.2.1` expanded).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MultimodalIndexStatusSummaryDto {
    /// Directory backing `text_semantic.nxv1`, `visual_semantic.nxv1`, `audio_event.nxv1`.
    pub vectors_dir: String,
    /// Live vector count in `text_semantic.nxv1`.
    pub text_vectors: usize,
    /// Live vector count in `visual_semantic.nxv1`.
    pub visual_vectors: usize,
    /// Live vector count in `audio_event.nxv1`.
    pub audio_vectors: usize,
    /// Active cosine similarity cutoff for text semantic search.
    pub text_min_score: f32,
    /// Active cosine similarity cutoff for visual search.
    pub visual_min_score: f32,
    /// Active cosine similarity cutoff for audio-event search.
    pub audio_min_score: f32,
    /// True when local `tesseract` CLI is callable on host PATH.
    pub tesseract_available: bool,
    /// True when local `whisper-cli` is callable on host PATH.
    pub whisper_available: bool,
}

/// Serializable local document expiry/action radar finding (`Subphase 6.2.2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExpiryFindingDto {
    /// Source file ID.
    pub file_id: u64,
    /// Display filename.
    pub display_name: String,
    /// Root-relative path.
    pub rel_path: String,
    /// Owning storage root ID.
    pub root_id: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Category (`expiry`, `renewal`, `due_date`, `warranty`, `policy`, `invoice`).
    pub category: String,
    /// Normalized ISO date (`YYYY-MM-DD`).
    pub date_iso: String,
    /// Bounded line excerpt around match (untrusted data).
    pub excerpt: String,
    /// Detection timestamp (Unix ms).
    pub detected_at_ms: i64,
}

/// Honest runtime availability & adaptive policy status for local OCR/STT tools (`Subphase 6.2.1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultimodalIndexStatusDto {
    /// True when `tesseract` CLI is detected on host PATH.
    pub tesseract_available: bool,
    /// True when `whisper-cli` and the provided model file are available locally.
    pub whisper_available: bool,
    /// `normal`, `throttled`, or `paused` per `nexus_jobs::evaluate_policy`.
    pub policy_decision: String,
    /// Allowed worker concurrency under current resource policy.
    pub max_workers: usize,
    /// Optional human-readable throttle or pause reason (`battery_low`, `thermal_critical`, etc.).
    pub throttle_reason: Option<String>,
}

/// Summary returned after policy-governed local OCR or speech transcription (`Subphase 6.2.1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MultimodalIndexResultDto {
    /// Canonical indexed file ID.
    pub file_id: u64,
    /// `ocr` or `transcript`.
    pub modality: String,
    /// Number of SQLite chunks persisted & reflected in Tantivy.
    pub chunks_indexed: usize,
    /// Engine label (`tesseract`, `whisper-cli`, or injected test backend).
    pub engine_used: String,
    /// Optional policy throttle/pause reason.
    pub throttle_reason: Option<String>,
    /// `indexed`, `empty`, or `paused`.
    pub status: String,
}

/// Wire DTO mirror of [`nexus_ai::ParsedVirtualView`] (`Subphase 6.1.2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedVirtualViewDto {
    /// Original plain-English prompt.
    pub original_prompt: String,
    /// Extracted topic/keyword query string.
    pub query: String,
    /// Optional single lowercase extension filter.
    pub ext: Option<String>,
    /// Matched modality names (`documents`, `images`, `videos`, `audio`).
    pub modalities: Vec<String>,
    /// Optional inclusive minimum file size in bytes.
    pub min_bytes: Option<u64>,
    /// Optional inclusive maximum file size in bytes.
    pub max_bytes: Option<u64>,
    /// Optional recency window in days.
    pub modified_after_days: Option<u32>,
    /// Optional matched tag name.
    pub tag: Option<String>,
    /// Human-readable summary of parsed filters.
    pub summary: String,
}

impl From<nexus_ai::ParsedVirtualView> for ParsedVirtualViewDto {
    fn from(v: nexus_ai::ParsedVirtualView) -> Self {
        Self {
            original_prompt: v.original_prompt,
            query: v.query,
            ext: v.ext,
            modalities: v.modalities,
            min_bytes: v.min_bytes,
            max_bytes: v.max_bytes,
            modified_after_days: v.modified_after_days,
            tag: v.tag,
            summary: v.summary,
        }
    }
}

/// Serializable ambient Smart Lens bucket (`Subphase 6.1.1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartLensBucketDto {
    /// Stable lens identifier (`books_research`, `finance_invoices`, etc.).
    pub id: String,
    /// Human-friendly lens title.
    pub title: String,
    /// Short lens description.
    pub description: String,
    /// Total matching active files across scanned catalog.
    pub file_count: usize,
    /// Combined byte size across matching files.
    pub total_bytes: u64,
    /// Bounded preview list of matching files (newest first).
    pub files: Vec<FileRef>,
}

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

/// Serializable node inside [`KnowledgeGraphSubgraphDto`] (`Subphase 5.2.1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GraphNodeDto {
    /// Wire node identifier (decimal canonical file ID).
    pub id: String,
    /// Canonical numeric file ID.
    pub file_id: u64,
    /// Display filename.
    pub label: String,
    /// Coarse modality (`document`, `image`, `video`, `audio`, `other`).
    pub modality: String,
    /// Cluster label (owning root ID).
    pub cluster: String,
    /// Owning storage root ID.
    pub root_id: String,
    /// Root-relative path.
    pub rel_path: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Canonical file size in bytes.
    pub size_bytes: u64,
}

/// Serializable weighted edge inside [`KnowledgeGraphSubgraphDto`] (`Subphase 5.2.1`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GraphEdgeDto {
    /// Source node ID.
    pub source: String,
    /// Target node ID.
    pub target: String,
    /// Normalized edge weight `(0.0, 1.0]`.
    pub weight: f64,
    /// Human-readable relation reason.
    pub reason: String,
}

/// Subgraph snapshot returned by [`EngineSession::get_knowledge_graph_subgraph`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KnowledgeGraphSubgraphDto {
    /// Optional center file ID used to anchor neighborhood expansion.
    pub center_file_id: Option<String>,
    /// Graph nodes (capped at `max_nodes`).
    pub nodes: Vec<GraphNodeDto>,
    /// Undirected weighted edges between included nodes.
    pub edges: Vec<GraphEdgeDto>,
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
    /// Mandatory dry-run invariant (`true` Ã¢â‚¬â€ planning never writes tags).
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

/// Serializable unified exact (SHA-256) or visual (`dHash`) duplicate cluster (`Subphase 4.1.1`).
/// Size threshold (`500 MiB`) classifying large videos in Smart Cleanup (`Subphase 15.1.1`).
pub const LARGE_VIDEO_THRESHOLD_BYTES: u64 = 500 * 1024 * 1024;

/// Single reviewable item inside [SmartCleanupSummaryDto] (never auto-deleted).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartCleanupItemDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// Owning storage root ID.
    pub root_id: String,
    /// Root-relative path.
    pub rel_path: String,
    /// Display filename.
    pub display_name: String,
    /// Lowercase extension.
    pub ext: String,
    /// Canonical byte size.
    pub size_bytes: u64,
    /// Human-readable reason (`"Large video (>500 MB)"` or `"Screenshot"`).
    pub reason: String,
}

/// Real Smart Cleanup summary returned to Storage Studio (`Subphase 15.1.1`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartCleanupSummaryDto {
    /// Bytes reclaimable from exact SHA-256 duplicate copies.
    pub duplicate_reclaimable_bytes: u64,
    /// Combined size of videos `>= 500 MiB`.
    pub large_videos_bytes: u64,
    /// Combined size of detected screenshots.
    pub screenshots_bytes: u64,
    /// Sum of reviewable bytes across buckets.
    pub total_reviewable_bytes: u64,
    /// Videos `>= 500 MiB` sorted largest-first.
    pub large_videos: Vec<SmartCleanupItemDto>,
    /// Detected screenshots sorted largest-first.
    pub screenshots: Vec<SmartCleanupItemDto>,
}

/// Unified duplicate cluster entry (`exact` SHA-256 or `visual` dHash).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateClusterDto {
    /// Deterministic cluster identifier (`exact:<sha256_prefix>` or `visual:<anchor_id>`).
    pub cluster_id: String,
    /// Match type (`"exact"` or `"visual"`).
    pub match_type: String,
    /// Estimated bytes reclaimable if keeping the single largest copy.
    pub reclaimable_bytes: u64,
    /// Member indexed files ordered deterministically by canonical ID.
    pub files: Vec<FileRef>,
}

/// Cleanup execution mode for approval-gated duplicate/file removal (`Subphase 4.1.3`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CleanupMode {
    /// Move removed files to NEXUS's recoverable trash directory (default safe mode).
    #[default]
    RecycleBin,
    /// Permanently delete files from disk (requires explicit `APPROVE-DELETE:` opt-in token).
    PermanentDelete,
}

impl CleanupMode {
    /// Wire identifier matching `serde` serialization.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RecycleBin => "recycle_bin",
            Self::PermanentDelete => "permanent_delete",
        }
    }
}

/// Per-file failure detail returned by [`EngineSession::execute_approved_cleanup`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupFailureDto {
    /// File ID string that could not be removed.
    pub file_id: String,
    /// Honest failure reason.
    pub reason: String,
}

/// Result payload returned by [`EngineSession::execute_approved_cleanup`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanupResultDto {
    /// Executed mode (`"recycle_bin"` or `"permanent_delete"`).
    pub mode: String,
    /// Canonical file IDs removed and soft-deleted in SQLite + `search_outbox`.
    pub removed_file_ids: Vec<u64>,
    /// Total bytes reclaimed across removed files.
    pub reclaimed_bytes: u64,
    /// Per-file failures skipped safely without aborting valid siblings.
    pub failed: Vec<CleanupFailureDto>,
    /// True when the Tantivy `search_outbox` was synced after deletions.
    pub search_outbox_synced: bool,
}

/// Serializable recoverable item inside the NEXUS Recycle Bin (`Subphase 8.1.2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BinItemDto {
    /// Safe filename identifier inside the trash directory (no separators).
    pub bin_id: String,
    /// Former SQLite canonical file ID.
    pub file_id: u64,
    /// Original owning storage root ID.
    pub root_id: String,
    /// Original root-relative path.
    pub rel_path: String,
    /// Original file display name.
    pub display_name: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Original byte size.
    pub size_bytes: u64,
    /// Unix timestamp (ms) when moved to Recycle Bin.
    pub trashed_at_ms: i64,
    /// Full local path inside NEXUS trash directory.
    pub trash_path: String,
    /// True when the payload file still exists on disk inside trash.
    pub exists_on_disk: bool,
}

/// Result returned after confirmation-gated [`EngineSession::empty_bin`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmptyBinResultDto {
    /// Number of trashed items permanently removed.
    pub deleted_count: usize,
    /// Total bytes reclaimed.
    pub reclaimed_bytes: u64,
    /// Number of items that failed to delete.
    pub failed_count: usize,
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

/// Honest local Ollama loopback runtime health snapshot (`Subphase 5.1.1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalAiHealthDto {
    /// Loopback endpoint checked (`http://127.0.0.1:11434`).
    pub endpoint: String,
    /// True only when a live loopback Ollama server responded HTTP 200.
    pub available: bool,
    /// Installed model tags returned by `/api/tags`.
    pub models: Vec<String>,
    /// First installed model tag when available.
    pub default_model: Option<String>,
    /// Always `false` Ã¢â‚¬â€ strictly loopback-only.
    pub outbound_network_used: bool,
    /// Honest diagnostic or setup hint.
    pub status_message: String,
}

/// Verified citation returned by [`EngineSession::ask_library_rag`] (`Subphase 5.1.1`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RagCitationWireDto {
    /// Prompt marker (e.g., `S1`).
    pub marker: String,
    /// Canonical file ID.
    pub file_id: u64,
    /// Source display filename.
    pub display_name: String,
    /// Owning storage root ID.
    pub root_id: String,
    /// Root-relative path.
    pub rel_path: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Human-readable source span summary.
    pub span_summary: String,
    /// Optional 1-based page number when available.
    pub page: Option<u32>,
    /// Untrusted quoted excerpt backing the citation.
    pub excerpt: String,
    /// Retrieval confidence in `[0.0, 1.0]`.
    pub confidence: f32,
    /// Always `true` for verified resolved markers.
    pub verified: bool,
}

/// Grounded local RAG answer returned by [`EngineSession::ask_library_rag`] (`Subphase 5.1.1`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RagAnswerWireDto {
    /// Model-generated answer text.
    pub answer: String,
    /// Model identifier that produced the answer.
    pub model_id: String,
    /// Always `false` for loopback Ollama execution.
    pub outbound_network_used: bool,
    /// Verified citations mapped to indexed files.
    pub citations: Vec<RagCitationWireDto>,
    /// Out-of-range/hallucinated `[S#]` markers rejected by the verifier.
    pub rejected_markers: Vec<String>,
    /// Prompt-injection diagnostics flagged in untrusted source content (`FR-AI-07`).
    pub injection_warnings: Vec<String>,
    /// True when answer text is non-empty yet produced zero verified citations.
    pub has_ungrounded_claims: bool,
    /// Number of retrieved library sources passed into the grounded prompt.
    pub retrieved_source_count: usize,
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
    /// Return persisted timestamped transcript locators for an audio/video file (`Subphase 6.2.3`).
    pub fn list_media_locators(&self, file_id: u64) -> NexusResult<Vec<MediaLocatorDto>> {
        let chunks = self.store.list_chunks_for_file(FileId(file_id))?;
        let mut out = Vec::new();
        for ch in chunks {
            if ch.modality != "transcript" {
                continue;
            }
            if let Ok(nexus_domain::CitationLocator::TimestampMs { start_ms, end_ms }) =
                serde_json::from_str::<nexus_domain::CitationLocator>(&ch.locator_json)
            {
                out.push(MediaLocatorDto {
                    kind: "timestamp_ms".to_owned(),
                    start_ms,
                    end_ms,
                    excerpt: ch.text_excerpt.unwrap_or_default(),
                });
            } else if let Ok(v) = serde_json::from_str::<serde_json::Value>(&ch.locator_json)
                && v.get("kind").and_then(serde_json::Value::as_str) == Some("timestamp_ms")
                && let (Some(start_ms), Some(end_ms)) = (
                    v.get("start_ms").and_then(serde_json::Value::as_u64),
                    v.get("end_ms").and_then(serde_json::Value::as_u64),
                )
            {
                out.push(MediaLocatorDto {
                    kind: "timestamp_ms".to_owned(),
                    start_ms,
                    end_ms,
                    excerpt: ch.text_excerpt.unwrap_or_default(),
                });
            }
        }
        out.sort_by_key(|l| l.start_ms);
        Ok(out)
    }

    /// Policy-governed Whisper transcript + optional text-embedding + optional CLAP audio-event indexing (`Subphase 6.2.3`).
    #[allow(clippy::too_many_arguments)]
    pub fn index_audio_media_with_backends<T, E, A>(
        &mut self,
        file_id: u64,
        audio_bytes: &[u8],
        snapshot: &nexus_jobs::ResourceSnapshot,
        base_workers: usize,
        vectors: &mut nexus_semantic::MultiShardVectorStore,
        transcriber: Option<&T>,
        text_embedder: Option<&E>,
        audio_encoder: Option<&A>,
    ) -> NexusResult<AudioIndexResultDto>
    where
        T: nexus_media::Transcriber,
        E: nexus_semantic::EmbeddingProvider,
        A: nexus_semantic::AudioEventEncoder,
    {
        let plan = nexus_jobs::plan_multimodal_batch(snapshot, base_workers, 1);
        if !plan.allowed {
            return Ok(AudioIndexResultDto {
                file_id,
                transcript_chunks_indexed: 0,
                text_vectors_indexed: 0,
                audio_event_vectors_indexed: 0,
                throttle_reason: plan.reason.map(str::to_owned),
                status: "paused".to_owned(),
                locators: Vec::new(),
            });
        }

        let mut file_ref = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let abs_path_str = self.resolve_file_abs_path(file_id)?;
        let abs_path = Path::new(&abs_path_str);

        let job_id = format!("aud-{}", self.next_job_seq);
        self.next_job_seq = self.next_job_seq.saturating_add(1);
        let cancel = self
            .scheduler
            .submit(&job_id, "audio_index", 0, None, None)?;
        let decision = nexus_jobs::evaluate_policy(snapshot, base_workers);
        let _ = self.scheduler.next_runnable(&decision, None);

        let mut transcript_count = 0usize;
        let mut text_vecs = 0usize;
        let mut audio_vecs = 0usize;
        let mut combined_body = String::new();
        let mut locators = Vec::new();
        let mut any_unavailable = false;

        if let Some(stt) = transcriber {
            match stt.transcribe(abs_path, None, &cancel) {
                Ok(segments) => {
                    for (idx, seg) in segments.into_iter().enumerate() {
                        let trimmed = seg.text.trim();
                        if trimmed.is_empty() {
                            continue;
                        }
                        let span_hash = nexus_crypto::sha256_bytes(trimmed.as_bytes());
                        let locator = format!(
                            r#"{{"kind":"timestamp_ms","start_ms":{},"end_ms":{}}}"#,
                            seg.start_ms, seg.end_ms
                        );
                        let chunk_id = self.store.insert_chunk(
                            FileId(file_id),
                            "transcript",
                            &locator,
                            Some(trimmed),
                            &span_hash,
                            1,
                        )?;
                        if !combined_body.is_empty() {
                            combined_body.push('\n');
                        }
                        combined_body.push_str(trimmed);
                        transcript_count += 1;
                        locators.push(MediaLocatorDto {
                            kind: "timestamp_ms".to_owned(),
                            start_ms: seg.start_ms,
                            end_ms: seg.end_ms,
                            excerpt: trimmed.to_owned(),
                        });

                        if let Some(embedder) = text_embedder
                            && let Ok(mut vecs) = embedder.embed_batch(&[trimmed], &cancel)
                            && let Some(emb) = vecs.pop()
                        {
                            let _ = idx;
                            vectors.upsert(
                                nexus_semantic::VectorShardKind::TextSemantic,
                                embedder.model_id(),
                                nexus_semantic::VectorRecord {
                                    chunk_id: chunk_id as u64,
                                    file_id: FileId(file_id),
                                    root_id: &file_ref.root_id,
                                    modality: nexus_semantic::ChunkModality::Transcript,
                                    embedding: &emb,
                                },
                                Some(seg.start_ms),
                            )?;
                            text_vecs += 1;
                        }
                    }
                    if transcript_count > 0
                        && let Some(idx_ref) = &self.search_index
                    {
                        file_ref.tags = self.store.list_tags_for_file(FileId(file_id))?;
                        idx_ref.upsert_document(&file_ref, &combined_body)?;
                    }
                }
                Err(e) if e.code == NexusErrorCode::ModelUnavailable => {
                    any_unavailable = true;
                }
                Err(e) => {
                    let _ = self.scheduler.fail(&job_id, e.clone(), None);
                    return Err(e);
                }
            }
        }

        if let Some(clap) = audio_encoder {
            match clap.encode_audio_clip(audio_bytes, &cancel) {
                Ok(emb) => {
                    let chunk_id = file_id.saturating_mul(10_000).saturating_add(1);
                    vectors.upsert(
                        nexus_semantic::VectorShardKind::AudioEvent,
                        clap.model_id(),
                        nexus_semantic::VectorRecord {
                            chunk_id,
                            file_id: FileId(file_id),
                            root_id: &file_ref.root_id,
                            modality: nexus_semantic::ChunkModality::AudioEvent,
                            embedding: &emb,
                        },
                        Some(0),
                    )?;
                    audio_vecs += 1;
                }
                Err(e) if e.code == NexusErrorCode::ModelUnavailable => {
                    any_unavailable = true;
                }
                Err(e) => {
                    let _ = self.scheduler.fail(&job_id, e.clone(), None);
                    return Err(e);
                }
            }
        }

        let _ = self.scheduler.complete(&job_id, None);
        let status = if transcript_count > 0 || audio_vecs > 0 {
            "indexed"
        } else if any_unavailable {
            "unavailable"
        } else {
            "indexed"
        };
        Ok(AudioIndexResultDto {
            file_id,
            transcript_chunks_indexed: transcript_count,
            text_vectors_indexed: text_vecs,
            audio_event_vectors_indexed: audio_vecs,
            throttle_reason: plan.reason.map(str::to_owned),
            status: status.to_owned(),
            locators,
        })
    }

    /// Policy-governed image or video-keyframe visual indexing into `visual_semantic.nxv1` + optional OCR (`Subphase 6.2.2`).
    #[allow(clippy::too_many_arguments)]
    pub fn index_visual_media_with_backends<V, O>(
        &mut self,
        file_id: u64,
        image_or_keyframes: &[(u64, &[u8])],
        scene_boundaries_ms: &[u64],
        duration_ms: u64,
        snapshot: &nexus_jobs::ResourceSnapshot,
        base_workers: usize,
        vectors: &mut nexus_semantic::MultiShardVectorStore,
        encoder: &V,
        ocr_engine: Option<&O>,
    ) -> NexusResult<VisualIndexResultDto>
    where
        V: nexus_semantic::VisualEncoder,
        O: nexus_documents::OcrEngine,
    {
        let plan = nexus_jobs::plan_multimodal_batch(
            snapshot,
            base_workers,
            image_or_keyframes.len().max(1),
        );
        if !plan.allowed {
            return Ok(VisualIndexResultDto {
                file_id,
                visual_vectors_indexed: 0,
                ocr_chunks_indexed: 0,
                throttle_reason: plan.reason.map(str::to_owned),
                status: "paused".to_owned(),
            });
        }

        let mut file_ref = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let ext = file_ref.ext.to_ascii_lowercase();
        let is_video = matches!(ext.as_str(), "mp4" | "mkv" | "mov" | "webm" | "avi" | "m4v");
        let target_ts: Vec<u64> = if is_video {
            nexus_semantic::sample_keyframe_timestamps_ms(duration_ms, scene_boundaries_ms)
        } else {
            vec![0]
        };

        let job_id = format!("vis-{}", self.next_job_seq);
        self.next_job_seq = self.next_job_seq.saturating_add(1);
        let cancel = self
            .scheduler
            .submit(&job_id, "visual_encode", 0, None, None)?;
        let decision = nexus_jobs::evaluate_policy(snapshot, base_workers);
        let _ = self.scheduler.next_runnable(&decision, None);

        let mut visual_indexed = 0usize;
        let mut ocr_indexed = 0usize;

        for (idx, ts) in target_ts.iter().enumerate() {
            let frame_bytes = image_or_keyframes
                .iter()
                .find(|(fts, _)| fts == ts)
                .or_else(|| image_or_keyframes.get(idx))
                .map(|(_, b)| *b);
            let Some(bytes) = frame_bytes else {
                continue;
            };
            let emb = match encoder.encode_image(bytes, &cancel) {
                Ok(v) => v,
                Err(e) if e.code == NexusErrorCode::ModelUnavailable => {
                    let _ = self.scheduler.fail(&job_id, e, None);
                    return Ok(VisualIndexResultDto {
                        file_id,
                        visual_vectors_indexed: visual_indexed,
                        ocr_chunks_indexed: ocr_indexed,
                        throttle_reason: plan.reason.map(str::to_owned),
                        status: "unavailable".to_owned(),
                    });
                }
                Err(e) => {
                    let _ = self.scheduler.fail(&job_id, e.clone(), None);
                    return Err(e);
                }
            };

            let chunk_id = file_id.saturating_mul(1_000).saturating_add(idx as u64 + 1);
            let modality = if is_video {
                nexus_semantic::ChunkModality::VideoScene
            } else {
                nexus_semantic::ChunkModality::Image
            };
            vectors.upsert(
                nexus_semantic::VectorShardKind::VisualSemantic,
                encoder.model_id(),
                nexus_semantic::VectorRecord {
                    chunk_id,
                    file_id: FileId(file_id),
                    root_id: &file_ref.root_id,
                    modality,
                    embedding: &emb,
                },
                is_video.then_some(*ts),
            )?;
            visual_indexed += 1;

            if !is_video
                && idx == 0
                && let Some(ocr) = ocr_engine
                && let Ok(res) = ocr.recognize_image(bytes, "eng", &cancel)
            {
                let trimmed = res.text.trim();
                if !trimmed.is_empty() {
                    let span_hash = nexus_crypto::sha256_bytes(trimmed.as_bytes());
                    self.store.insert_chunk(
                        FileId(file_id),
                        "ocr",
                        r#"{"kind":"region","page":null,"x":0.0,"y":0.0,"w":1.0,"h":1.0}"#,
                        Some(trimmed),
                        &span_hash,
                        1,
                    )?;
                    ocr_indexed += 1;
                    if let Some(idx_ref) = &self.search_index {
                        file_ref.tags = self.store.list_tags_for_file(FileId(file_id))?;
                        idx_ref.upsert_document(&file_ref, trimmed)?;
                    }
                }
            }
        }

        let _ = self.scheduler.complete(&job_id, None);
        Ok(VisualIndexResultDto {
            file_id,
            visual_vectors_indexed: visual_indexed,
            ocr_chunks_indexed: ocr_indexed,
            throttle_reason: plan.reason.map(str::to_owned),
            status: "indexed".to_owned(),
        })
    }

    /// Incrementally encode unindexed images in `root_id` using a **SHA-256 verified** local
    /// `SigLipLocalRunner`, governed by `evaluate_policy` thermal/battery/RAM budgets (`Subphase 18.4`).
    pub fn index_verified_images_batch(
        &mut self,
        root_id: &str,
        snapshot: &nexus_jobs::ResourceSnapshot,
        max_images: usize,
    ) -> NexusResult<VisualIndexResultDto> {
        let Some(runner) = self.verified_siglip_runner() else {
            return Ok(VisualIndexResultDto {
                file_id: 0,
                visual_vectors_indexed: 0,
                ocr_chunks_indexed: 0,
                throttle_reason: Some("Visual Search Pack missing or unverified".to_owned()),
                status: "unavailable".to_owned(),
            });
        };
        self.index_visual_images_with_encoder(root_id, snapshot, max_images, &runner)
    }

    /// Incrementally encode unindexed images in `root_id` using `encoder` into `multi_shard_store`.
    ///
    /// Skips hidden/locked folders and already-indexed files, enforces a `32 MiB` per-image read
    /// cap, persists `visual_semantic.nxv1` only when new vectors are written, and degrades cleanly
    /// on `ModelUnavailable` or low-resource policy pause.
    pub fn index_visual_images_with_encoder<V: nexus_semantic::VisualEncoder>(
        &mut self,
        root_id: &str,
        snapshot: &nexus_jobs::ResourceSnapshot,
        max_images: usize,
        encoder: &V,
    ) -> NexusResult<VisualIndexResultDto> {
        const IMAGE_EXTS: &[&str] = &["jpg", "jpeg", "png", "webp", "bmp"];
        const MAX_VISUAL_FILE_BYTES: u64 = 32 * 1024 * 1024;
        let limit = max_images.clamp(1, 500);
        let plan = nexus_jobs::plan_multimodal_batch(snapshot, 2, limit);
        if !plan.allowed {
            return Ok(VisualIndexResultDto {
                file_id: 0,
                visual_vectors_indexed: 0,
                ocr_chunks_indexed: 0,
                throttle_reason: plan.reason.map(str::to_owned),
                status: "paused".to_owned(),
            });
        }
        if self.multi_shard_store.is_none() {
            let vdir = self.resolved_vectors_dir();
            self.multi_shard_store = Some(nexus_semantic::MultiShardVectorStore::open_dir(&vdir)?);
        }
        let root = self
            .store
            .list_roots()?
            .into_iter()
            .find(|r| r.id.0 == root_id)
            .ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::NotFound,
                    format!("storage root not found: {root_id}"),
                    false,
                )
            })?;
        let root_path = PathBuf::from(&root.canonical_uri);
        let hidden = self.hidden_folder_set();
        let locked = self.locked_folder_set();
        let cancel = nexus_kernel::CancelToken::new();

        let files = self
            .store
            .browse_files(&nexus_storage::collections::BrowseFilter {
                root_id: Some(nexus_kernel::RootId(root_id.to_owned())),
                limit: 500,
                ..Default::default()
            })?;

        let mut indexed = 0usize;
        let mut saw_unavailable = false;
        let mut candidates_checked = 0usize;

        for f in files {
            if candidates_checked >= limit {
                break;
            }
            let ext = f.ext.to_ascii_lowercase();
            if !IMAGE_EXTS.contains(&ext.as_str())
                || f.size_bytes == 0
                || f.size_bytes > MAX_VISUAL_FILE_BYTES
            {
                continue;
            }
            let parent_rel = nexus_storage::hidden_folders::parent_folder_rel(&f.rel_path);
            if nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                &f.root_id.0,
                &parent_rel,
                &hidden,
            ) || nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                &f.root_id.0,
                &parent_rel,
                &locked,
            ) {
                continue;
            }
            if self.multi_shard_store.as_ref().is_some_and(|s| {
                s.has_file_in_shard(nexus_semantic::VectorShardKind::VisualSemantic, f.id)
            }) {
                continue;
            }
            let abs = root_path.join(f.rel_path.replace('/', std::path::MAIN_SEPARATOR_STR));
            if !abs.is_file() {
                continue;
            }
            candidates_checked += 1;
            let Ok(bytes) = std::fs::read(&abs) else {
                continue;
            };
            match encoder.encode_image(&bytes, &cancel) {
                Ok(emb) => {
                    if let Some(store) = self.multi_shard_store.as_mut() {
                        store.upsert(
                            nexus_semantic::VectorShardKind::VisualSemantic,
                            encoder.model_id(),
                            nexus_semantic::VectorRecord {
                                chunk_id: f.id.0,
                                file_id: f.id,
                                root_id: &f.root_id,
                                modality: nexus_semantic::ChunkModality::Image,
                                embedding: &emb,
                            },
                            None,
                        )?;
                        indexed += 1;
                    }
                }
                Err(e) if e.code == NexusErrorCode::ModelUnavailable => {
                    saw_unavailable = true;
                    break;
                }
                Err(_) => continue,
            }
        }

        if indexed > 0
            && let Some(store) = self.multi_shard_store.as_mut()
        {
            store.save_all()?;
        }

        Ok(VisualIndexResultDto {
            file_id: 0,
            visual_vectors_indexed: indexed,
            ocr_chunks_indexed: 0,
            throttle_reason: plan.reason.map(str::to_owned),
            status: if indexed > 0 || !saw_unavailable {
                "indexed".to_owned()
            } else {
                "unavailable".to_owned()
            },
        })
    }

    /// List opt-in local multimodal AI model packs with honest disk presence (`Subphase 6.2.1` expanded).
    pub fn list_model_packs(&self) -> Vec<ModelPackDto> {
        let models_dir = self.resolved_models_dir();
        nexus_ai::list_model_packs(Some(&models_dir))
            .into_iter()
            .map(ModelPackDto::from)
            .collect()
    }

    /// Return live multi-shard `NXV1` vector counts, calibrated `min_score` thresholds & CLI status (`Subphase 6.2.1` expanded).
    pub fn get_multimodal_index_status(&self) -> NexusResult<MultimodalIndexStatusSummaryDto> {
        let stats = if let Some(store) = self.multi_shard_store.as_ref() {
            store.stats()
        } else {
            let vectors_dir = self.resolved_vectors_dir();
            nexus_semantic::MultiShardVectorStore::open_dir(&vectors_dir)?.stats()
        };
        let ocr = nexus_documents::CliOcrEngine::default();
        let stt = nexus_media::CliWhisperTranscriber::default();
        Ok(MultimodalIndexStatusSummaryDto {
            vectors_dir: stats.vectors_dir.to_string_lossy().into_owned(),
            text_vectors: stats.text_vectors,
            visual_vectors: stats.visual_vectors,
            audio_vectors: stats.audio_vectors,
            text_min_score: stats.text_min_score,
            visual_min_score: stats.visual_min_score,
            audio_min_score: stats.audio_min_score,
            tesseract_available: ocr.is_available(),
            whisper_available: stt.is_available(),
        })
    }

    /// Scan indexed documents for expiry/renewal/action dates, persist in SQLite, and return upcoming items (`Subphase 6.2.2`).
    pub fn scan_expiry_radar(
        &mut self,
        max_files: usize,
        limit: usize,
    ) -> NexusResult<Vec<ExpiryFindingDto>> {
        const DOC_EXTS: &[&str] = &[
            "pdf", "md", "txt", "csv", "tsv", "docx", "odt", "xlsx", "rtf",
        ];
        const MAX_FALLBACK_READ_BYTES: u64 = 256 * 1024;
        let max_scan = max_files.clamp(1, 500);
        let now = now_ms();
        let mut offset = 0usize;
        let mut scanned = 0usize;
        let mut files_to_scan = Vec::new();

        while scanned < max_scan {
            let page = self
                .store
                .browse_files(&nexus_storage::collections::BrowseFilter {
                    limit: MAX_PAGE_LIMIT,
                    offset,
                    ..nexus_storage::collections::BrowseFilter::default()
                })?;
            if page.is_empty() {
                break;
            }
            let page_len = page.len();
            for file in page {
                if scanned >= max_scan {
                    break;
                }
                let ext = file.ext.to_ascii_lowercase();
                if !DOC_EXTS.contains(&ext.as_str()) {
                    continue;
                }
                scanned += 1;
                files_to_scan.push(file);
            }
            if page_len < MAX_PAGE_LIMIT {
                break;
            }
            offset += page_len;
        }

        for file in files_to_scan {
            let mut text = String::new();
            if let Ok(chunks) = self.store.list_chunks_for_file(file.id) {
                for ch in chunks {
                    if let Some(excerpt) = ch.text_excerpt
                        && !excerpt.is_empty()
                    {
                        if !text.is_empty() {
                            text.push('\n');
                        }
                        text.push_str(&excerpt);
                    }
                }
            }
            if text.is_empty()
                && matches!(
                    file.ext.to_ascii_lowercase().as_str(),
                    "txt" | "md" | "csv" | "tsv" | "rtf"
                )
                && let Ok(abs) = self.resolve_file_abs_path(file.id.0)
                && let Ok(meta) = std::fs::metadata(&abs)
                && meta.len() <= MAX_FALLBACK_READ_BYTES
                && let Ok(bytes) = std::fs::read(&abs)
            {
                text = String::from_utf8_lossy(&bytes).into_owned();
            }

            let findings = nexus_documents::extract_expiry_findings(&text);
            let rows: Vec<(String, String, String)> = findings
                .into_iter()
                .map(|f| (f.category.to_owned(), f.date_iso, f.excerpt))
                .collect();
            self.store
                .replace_expiry_findings_for_file(file.id, &rows, now)?;
        }

        self.list_expiry_findings(limit)
    }

    /// List upcoming persisted document expiry/action findings (`Subphase 6.2.2`).
    pub fn list_expiry_findings(&self, limit: usize) -> NexusResult<Vec<ExpiryFindingDto>> {
        let rows = self.store.list_expiry_findings(limit)?;
        Ok(rows
            .into_iter()
            .map(|row| ExpiryFindingDto {
                file_id: row.file.id.0,
                display_name: row.file.display_name,
                rel_path: row.file.rel_path,
                root_id: row.file.root_id.0,
                ext: row.file.ext,
                category: row.category,
                date_iso: row.date_iso,
                excerpt: row.excerpt,
                detected_at_ms: row.detected_at_ms,
            })
            .collect())
    }

    /// Default nominal resource snapshot convenience wrapper for bridge callers (`Subphase 6.2.1`).
    pub fn check_multimodal_tools_default(
        &self,
        whisper_model_path: Option<&Path>,
    ) -> MultimodalIndexStatusDto {
        self.check_multimodal_tools(whisper_model_path, &default_multimodal_snapshot(), 2)
    }

    /// Default nominal resource snapshot convenience wrapper for bridge callers (`Subphase 6.2.1`).
    pub fn index_file_multimodal_default(
        &mut self,
        file_id: u64,
        language: Option<&str>,
        whisper_model_path: Option<&Path>,
    ) -> NexusResult<MultimodalIndexResultDto> {
        self.index_file_multimodal(
            file_id,
            language,
            whisper_model_path,
            &default_multimodal_snapshot(),
            2,
        )
    }

    /// Report local `tesseract` / `whisper-cli` availability and adaptive policy state (`Subphase 6.2.1`).
    pub fn check_multimodal_tools(
        &self,
        whisper_model_path: Option<&Path>,
        snapshot: &nexus_jobs::ResourceSnapshot,
        base_workers: usize,
    ) -> MultimodalIndexStatusDto {
        let ocr = nexus_documents::CliOcrEngine::default();
        let stt = nexus_media::CliWhisperTranscriber {
            model_path: whisper_model_path.map(Path::to_path_buf),
            ..nexus_media::CliWhisperTranscriber::default()
        };
        let decision = nexus_jobs::evaluate_policy(snapshot, base_workers);
        let (policy_decision, max_workers, throttle_reason) = match decision {
            nexus_jobs::ThrottleDecision::Normal { max_workers } => ("normal", max_workers, None),
            nexus_jobs::ThrottleDecision::Throttled {
                max_workers,
                reason,
                ..
            } => ("throttled", max_workers, Some(reason.to_owned())),
            nexus_jobs::ThrottleDecision::Paused { reason, .. } => {
                ("paused", 0, Some(reason.to_owned()))
            }
        };
        MultimodalIndexStatusDto {
            tesseract_available: ocr.is_available(),
            whisper_available: stt.is_available(),
            policy_decision: policy_decision.to_owned(),
            max_workers,
            throttle_reason,
        }
    }

    /// Run policy-governed local OCR (images) or speech transcription (audio/video) (`Subphase 6.2.1`).
    pub fn index_file_multimodal(
        &mut self,
        file_id: u64,
        language: Option<&str>,
        whisper_model_path: Option<&Path>,
        snapshot: &nexus_jobs::ResourceSnapshot,
        base_workers: usize,
    ) -> NexusResult<MultimodalIndexResultDto> {
        let ocr = nexus_documents::CliOcrEngine::default();
        let stt = nexus_media::CliWhisperTranscriber {
            model_path: whisper_model_path.map(Path::to_path_buf),
            ..nexus_media::CliWhisperTranscriber::default()
        };
        self.index_file_multimodal_with_backends(
            file_id,
            language,
            snapshot,
            base_workers,
            &ocr,
            &stt,
        )
    }

    /// Injectable variant of [`Self::index_file_multimodal`] for deterministic integration tests.
    pub fn index_file_multimodal_with_backends<O, T>(
        &mut self,
        file_id: u64,
        language: Option<&str>,
        snapshot: &nexus_jobs::ResourceSnapshot,
        base_workers: usize,
        ocr_engine: &O,
        transcriber: &T,
    ) -> NexusResult<MultimodalIndexResultDto>
    where
        O: nexus_documents::OcrEngine,
        T: nexus_media::Transcriber,
    {
        const MAX_OCR_IMAGE_BYTES: u64 = 32 * 1024 * 1024;
        const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp", "tif", "tiff"];
        const MEDIA_EXTS: &[&str] = &[
            "mp3", "wav", "m4a", "flac", "ogg", "opus", "aac", "mp4", "mkv", "mov", "webm", "avi",
            "m4v",
        ];

        let mut file_ref = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let ext = file_ref.ext.to_ascii_lowercase();
        let is_image = IMAGE_EXTS.contains(&ext.as_str());
        let is_media = MEDIA_EXTS.contains(&ext.as_str());
        if !is_image && !is_media {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("multimodal indexing supports images, audio, and video (got '.{ext}')"),
                false,
            ));
        }

        let modality = if is_image { "ocr" } else { "transcript" };
        let engine_used = if is_image { "tesseract" } else { "whisper-cli" };
        let decision = nexus_jobs::evaluate_policy(snapshot, base_workers);
        self.scheduler.apply_policy(&decision, None);

        let throttle_reason = match &decision {
            nexus_jobs::ThrottleDecision::Normal { .. } => None,
            nexus_jobs::ThrottleDecision::Throttled { reason, .. } => Some((*reason).to_owned()),
            nexus_jobs::ThrottleDecision::Paused { reason, .. } => {
                return Ok(MultimodalIndexResultDto {
                    file_id,
                    modality: modality.to_owned(),
                    chunks_indexed: 0,
                    engine_used: engine_used.to_owned(),
                    throttle_reason: Some((*reason).to_owned()),
                    status: "paused".to_owned(),
                });
            }
        };

        let abs_path_str = self.resolve_file_abs_path(file_id)?;
        let abs_path = Path::new(&abs_path_str);
        if !abs_path.is_file() {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!("file missing on disk: {}", file_ref.rel_path),
                false,
            ));
        }

        let job_id = format!("mm-{}-{}", modality, self.next_job_seq);
        self.next_job_seq = self.next_job_seq.saturating_add(1);
        let cancel = self.scheduler.submit(
            &job_id,
            if is_image {
                "ocr_extract"
            } else {
                "stt_transcribe"
            },
            0,
            None,
            None,
        )?;
        let _ = self.scheduler.next_runnable(&decision, None);

        let result: NexusResult<usize> = (|| {
            let mut inserted = 0usize;
            if is_image {
                let meta = std::fs::metadata(abs_path)
                    .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
                if meta.len() > MAX_OCR_IMAGE_BYTES {
                    return Err(NexusError::new(
                        NexusErrorCode::ResourceLimit,
                        format!(
                            "image exceeds OCR safety cap ({} > {MAX_OCR_IMAGE_BYTES} bytes)",
                            meta.len()
                        ),
                        false,
                    ));
                }
                let bytes = std::fs::read(abs_path)
                    .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
                let lang = language.unwrap_or("eng");
                let ocr_out = ocr_engine.recognize_image(&bytes, lang, &cancel)?;
                let trimmed = ocr_out.text.trim();
                if !trimmed.is_empty() {
                    let span_hash = nexus_crypto::sha256_bytes(trimmed.as_bytes());
                    let locator =
                        r#"{"kind":"region","page":null,"x":0.0,"y":0.0,"w":1.0,"h":1.0}"#;
                    self.store.insert_chunk(
                        FileId(file_id),
                        "ocr",
                        locator,
                        Some(trimmed),
                        &span_hash,
                        1,
                    )?;
                    inserted = 1;
                }
            } else {
                let segments = transcriber.transcribe(abs_path, language, &cancel)?;
                for seg in segments {
                    let trimmed = seg.text.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let span_hash = nexus_crypto::sha256_bytes(trimmed.as_bytes());
                    let locator = format!(
                        r#"{{"kind":"timestamp_ms","start_ms":{},"end_ms":{}}}"#,
                        seg.start_ms, seg.end_ms
                    );
                    self.store.insert_chunk(
                        FileId(file_id),
                        "transcript",
                        &locator,
                        Some(trimmed),
                        &span_hash,
                        1,
                    )?;
                    inserted += 1;
                }
            }

            if inserted > 0
                && let Some(idx) = &self.search_index
            {
                file_ref.tags = self.store.list_tags_for_file(FileId(file_id))?;
                let chunks = self.store.list_chunks_for_file(FileId(file_id))?;
                let mut combined = String::new();
                for ch in chunks {
                    if let Some(txt) = ch.text_excerpt
                        && !txt.is_empty()
                    {
                        if !combined.is_empty() {
                            combined.push('\n');
                        }
                        combined.push_str(&txt);
                    }
                }
                idx.upsert_document(&file_ref, &combined)?;
            }
            Ok(inserted)
        })();

        match result {
            Ok(chunks_indexed) => {
                let _ = self.scheduler.complete(&job_id, None);
                self.store.append_audit(
                    "system",
                    "multimodal_index",
                    Some(&file_ref.rel_path),
                    "ok",
                    Some(&format!(
                        r#"{{"modality":"{modality}","chunks_indexed":{chunks_indexed},"engine":"{engine_used}"}}"#
                    )),
                    now_ms(),
                )?;
                Ok(MultimodalIndexResultDto {
                    file_id,
                    modality: modality.to_owned(),
                    chunks_indexed,
                    engine_used: engine_used.to_owned(),
                    throttle_reason,
                    status: if chunks_indexed > 0 {
                        "indexed"
                    } else {
                        "empty"
                    }
                    .to_owned(),
                })
            }
            Err(err) => {
                let _ = self.scheduler.fail(&job_id, err.clone(), None);
                Err(err)
            }
        }
    }

    /// Deterministically translate a plain-English virtual view query into structured filters (`Subphase 6.1.2`).
    pub fn parse_nl_virtual_view(&self, prompt: &str) -> ParsedVirtualViewDto {
        ParsedVirtualViewDto::from(nexus_ai::parse_nl_virtual_view(prompt))
    }

    /// Parse a natural-language virtual view prompt and persist it as a smart collection in SQLite (`Subphase 6.1.2`).
    pub fn save_nl_virtual_view(
        &mut self,
        name: &str,
        prompt: &str,
    ) -> NexusResult<crate::slice2::CollectionDto> {
        let clean_name = name.trim();
        if clean_name.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "virtual view name must not be empty",
                false,
            ));
        }
        let parsed = nexus_ai::parse_nl_virtual_view(prompt);
        let rule = nexus_storage::collections::SmartCollectionRule {
            root_id: None,
            ext: parsed.ext.clone(),
            tag: parsed.tag.clone(),
            min_size_bytes: parsed.min_bytes,
            name_contains: (!parsed.query.is_empty()).then_some(parsed.query.clone()),
        };
        let rule_json = serde_json::to_string(&rule).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("cannot serialize virtual view rule: {e}"),
                false,
            )
        })?;
        let now = now_ms();
        let dto = crate::slice2::CollectionDto {
            id: format!("sv-{now}"),
            name: clean_name.to_owned(),
            kind: nexus_domain::CollectionKind::Smart,
            rule_json: Some(rule_json),
            created_at_ms: now,
        };
        self.create_collection(&dto)?;
        self.store.append_audit(
            "user",
            "save_virtual_view",
            Some(clean_name),
            "ok",
            Some(&format!(
                "{{\"prompt\":{},\"summary\":{}}}",
                serde_json::to_string(&parsed.original_prompt)
                    .unwrap_or_else(|_| "\"\"".to_owned()),
                serde_json::to_string(&parsed.summary).unwrap_or_else(|_| "\"\"".to_owned()),
            )),
            now,
        )?;
        Ok(dto)
    }

    /// Compute live ambient Smart Lenses across indexed files using `nexus-ai::classify_file` (`Subphase 6.1.1`).
    pub fn list_smart_lenses(
        &self,
        max_items_per_lens: usize,
    ) -> NexusResult<Vec<SmartLensBucketDto>> {
        let cap = max_items_per_lens.clamp(1, 200);
        let specs: [(&str, &str, &str); 5] = [
            (
                "books_research",
                "Books & Research",
                "PDFs, papers, whitepapers, and reading notes.",
            ),
            (
                "finance_invoices",
                "Finance & Invoices",
                "Invoices, receipts, budgets, and tax statements.",
            ),
            (
                "code_devops",
                "Code & DevOps",
                "Source code, configs, Dockerfiles, and scripts.",
            ),
            (
                "screenshots_receipts",
                "Screenshots & Receipts",
                "Screen captures and receipt photos.",
            ),
            (
                "installers_archives",
                "Installers & Archives",
                "Installers, disk images, ZIPs, and compressed bundles.",
            ),
        ];
        let mut buckets: Vec<SmartLensBucketDto> = specs
            .iter()
            .map(|(id, title, desc)| SmartLensBucketDto {
                id: (*id).to_owned(),
                title: (*title).to_owned(),
                description: (*desc).to_owned(),
                file_count: 0,
                total_bytes: 0,
                files: Vec::new(),
            })
            .collect();

        let mut offset = 0usize;
        let mut scanned = 0usize;
        const MAX_SCAN: usize = 2_000;
        while scanned < MAX_SCAN {
            let page = self
                .store
                .browse_files(&nexus_storage::collections::BrowseFilter {
                    limit: MAX_PAGE_LIMIT,
                    offset,
                    ..nexus_storage::collections::BrowseFilter::default()
                })?;
            if page.is_empty() {
                break;
            }
            let page_len = page.len();
            for file in page {
                scanned += 1;
                let excerpt = self
                    .store
                    .list_chunks_for_file(file.id)
                    .ok()
                    .and_then(|c| c.into_iter().find_map(|x| x.text_excerpt))
                    .unwrap_or_default();
                let bounded = truncate_utf8_bytes(&excerpt, MAX_CLASSIFY_EXCERPT_BYTES);
                let tags = classify_file(&ClassificationCandidate {
                    file_id: file.id,
                    display_name: &file.display_name,
                    ext: &file.ext,
                    mime: &file.mime,
                    excerpt_sample: bounded,
                });
                let lens_ids =
                    nexus_ai::smart_lenses_for_file(&tags, &file.ext, &file.display_name);
                for lid in lens_ids {
                    if let Some(bucket) = buckets.iter_mut().find(|b| b.id == lid) {
                        bucket.file_count += 1;
                        bucket.total_bytes = bucket.total_bytes.saturating_add(file.size_bytes);
                        if bucket.files.len() < cap {
                            bucket.files.push(file.clone());
                        }
                    }
                }
                if scanned >= MAX_SCAN {
                    break;
                }
            }
            if page_len < MAX_PAGE_LIMIT {
                break;
            }
            offset += page_len;
        }
        Ok(buckets)
    }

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

    /// Probe loopback-only Ollama (`127.0.0.1:11434/api/tags`) honestly with zero external egress (`Subphase 5.1.1`).
    pub fn check_local_ai_health(&self) -> LocalAiHealthDto {
        const ENDPOINT: &str = "http://127.0.0.1:11434";
        let timeout = std::time::Duration::from_millis(1_200);
        match nexus_ai::probe_ollama_models("127.0.0.1", 11434, timeout) {
            Ok(models) => {
                let default_model = models.first().cloned();
                let status_message = if models.is_empty() {
                    "Ollama is running on 127.0.0.1:11434, but no models are installed. Run: ollama pull llama3.2".to_owned()
                } else {
                    format!(
                        "Connected locally to Ollama ({} model{} ready).",
                        models.len(),
                        if models.len() == 1 { "" } else { "s" }
                    )
                };
                LocalAiHealthDto {
                    endpoint: ENDPOINT.to_owned(),
                    available: true,
                    models,
                    default_model,
                    outbound_network_used: false,
                    status_message,
                }
            }
            Err(_) => LocalAiHealthDto {
                endpoint: ENDPOINT.to_owned(),
                available: false,
                models: Vec::new(),
                default_model: None,
                outbound_network_used: false,
                status_message: "Ollama is offline at 127.0.0.1:11434. Start Ollama locally and run: ollama pull llama3.2".to_owned(),
            },
        }
    }

    /// Answer a library question via `rrf_fuse` hybrid retrieval, `FR-AI-07` XML-nonce firewall,
    /// loopback-only Ollama (`127.0.0.1:11434`), and citation verification (`Subphase 5.1.1`, `GA-10`).
    pub fn ask_library_rag(
        &self,
        prompt: String,
        root_ids: Vec<String>,
        model: Option<String>,
    ) -> NexusResult<RagAnswerWireDto> {
        let chosen_model = match model.as_deref().map(str::trim).filter(|m| !m.is_empty()) {
            Some(m) => m.to_owned(),
            None => {
                let health = self.check_local_ai_health();
                if !health.available {
                    return Err(NexusError::new(
                        NexusErrorCode::ModelUnavailable,
                        health.status_message,
                        true,
                    ));
                }
                health.default_model.ok_or_else(|| {
                    NexusError::new(
                        NexusErrorCode::ModelUnavailable,
                        health.status_message,
                        false,
                    )
                })?
            }
        };
        let runner = nexus_ai::LoopbackLlmRunner::ollama_default(chosen_model)?;
        self.ask_library_rag_with_runner(&prompt, &root_ids, &runner)
    }

    /// Execute grounded hybrid RAG using any caller-supplied local [`nexus_ai::LlmRunner`].
    pub fn ask_library_rag_with_runner<R: nexus_ai::LlmRunner>(
        &self,
        prompt: &str,
        root_ids: &[String],
        runner: &R,
    ) -> NexusResult<RagAnswerWireDto> {
        use nexus_ai::{RagSourceChunk, answer_with_rag};
        use nexus_domain::CitationLocator;
        use nexus_semantic::{RrfConfig, rrf_fuse};

        let question = prompt.trim();
        if question.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "RAG question must not be empty",
                false,
            ));
        }

        let search_idx = self.search_index.as_ref().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "search index is not open; open the engine search directory first",
                false,
            )
        })?;

        let scoped_req = nexus_search::ScopedSearchQuery {
            query: question.to_owned(),
            root_ids: root_ids.to_vec(),
            limit: 8,
            ..nexus_search::ScopedSearchQuery::default()
        };
        let lex_page = search_idx.scoped_search_page(
            &scoped_req,
            &self.store,
            &nexus_kernel::CancelToken::new(),
        )?;
        let lex_hits: Vec<nexus_search::SearchHit> = lex_page
            .hits
            .iter()
            .map(|h| nexus_search::SearchHit {
                file_id: h.file_id,
                score: h.score,
            })
            .collect();
        let snippet_by_id: std::collections::HashMap<FileId, Option<String>> = lex_page
            .hits
            .iter()
            .map(|h| (h.file_id, h.snippet.clone()))
            .collect();

        let fused = rrf_fuse(
            &lex_hits,
            &[],
            &RrfConfig {
                limit: 6,
                ..RrfConfig::default()
            },
        );

        let mut sources: Vec<RagSourceChunk> = Vec::with_capacity(fused.len());
        let mut meta_by_file: std::collections::HashMap<FileId, (String, String, String)> =
            std::collections::HashMap::new();

        for hit in fused {
            let Some(file) = self.store.get_file(hit.file_id)? else {
                continue;
            };
            let chunks = self.store.list_chunks_for_file(hit.file_id)?;
            let excerpt = chunks
                .iter()
                .find_map(|c| c.text_excerpt.clone())
                .or_else(|| snippet_by_id.get(&hit.file_id).cloned().flatten())
                .or_else(|| {
                    if matches!(
                        file.ext.to_ascii_lowercase().as_str(),
                        "txt" | "md" | "markdown" | "csv" | "tsv"
                    ) {
                        self.extract_text_preview(hit.file_id.0, 1_500)
                            .ok()
                            .map(|p| {
                                p.chunks
                                    .into_iter()
                                    .map(|c| c.text)
                                    .collect::<Vec<_>>()
                                    .join("\n")
                            })
                            .filter(|s| !s.trim().is_empty())
                    } else {
                        None
                    }
                })
                .unwrap_or_else(|| {
                    format!(
                        "File: {} (path: {}, size: {} bytes)",
                        file.display_name, file.rel_path, file.size_bytes
                    )
                });
            let bounded_excerpt = truncate_utf8_bytes(&excerpt, 1_500).to_owned();
            let digest = nexus_crypto::sha256_bytes(bounded_excerpt.as_bytes());
            let mut span_hash = [0u8; 16];
            span_hash.copy_from_slice(&digest[..16]);

            let locator = chunks
                .first()
                .and_then(|c| serde_json::from_str::<CitationLocator>(&c.locator_json).ok())
                .unwrap_or(CitationLocator::LineRange { start: 1, end: 1 });

            meta_by_file.insert(
                hit.file_id,
                (
                    file.root_id.0.clone(),
                    file.rel_path.clone(),
                    file.ext.clone(),
                ),
            );
            sources.push(RagSourceChunk {
                file_id: hit.file_id,
                display_name: file.display_name,
                locator,
                excerpt: bounded_excerpt,
                span_hash,
                confidence: hit.rrf_score.clamp(0.0, 1.0),
            });
        }

        let retrieved_source_count = sources.len();
        let system_prompt = "You are NEXUS, a privacy-first local file assistant. Answer concisely \
            using ONLY the provided untrusted source excerpts and cite each claim with [S1], [S2], \
            etc. If the sources do not contain the answer, say so honestly.";
        let verified = answer_with_rag(
            runner,
            system_prompt,
            question,
            &sources,
            512,
            0.2,
            &nexus_kernel::CancelToken::new(),
        )?;

        let citations = verified
            .citations
            .into_iter()
            .enumerate()
            .map(|(idx, c)| {
                let (root_id, rel_path, ext) =
                    meta_by_file.get(&c.file_id).cloned().unwrap_or_default();
                let (span_summary, page) = match c.locator {
                    CitationLocator::Page { page } => (format!("p.{page}"), Some(page)),
                    CitationLocator::LineRange { start, end } => (format!("L{start}-{end}"), None),
                    CitationLocator::TimestampMs { start_ms, end_ms } => {
                        (format!("{start_ms}-{end_ms}ms"), None)
                    }
                    CitationLocator::Region { .. } => ("region".to_owned(), None),
                };
                RagCitationWireDto {
                    marker: format!("S{}", idx + 1),
                    file_id: c.file_id.0,
                    display_name: c.display_name,
                    root_id,
                    rel_path,
                    ext,
                    span_summary,
                    page,
                    excerpt: c.excerpt,
                    confidence: c.confidence,
                    verified: true,
                }
            })
            .collect();

        let injection_warnings = verified
            .injection_warnings
            .into_iter()
            .map(|w| {
                format!(
                    "{} (file #{}): {}",
                    w.marker,
                    w.file_id.0,
                    w.signals.join(", ")
                )
            })
            .collect();

        Ok(RagAnswerWireDto {
            answer: verified.answer_text,
            model_id: verified.model_id,
            outbound_network_used: verified.outbound_network_used,
            citations,
            rejected_markers: verified.rejected_markers,
            injection_warnings,
            has_ungrounded_claims: verified.has_ungrounded_claims,
            retrieved_source_count,
        })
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

    /// Return a bounded 2D subgraph of indexed files and weighted entity/tag edges (`Subphase 5.2.1`).
    pub fn get_knowledge_graph_subgraph(
        &self,
        center_file_id: Option<&str>,
        max_nodes: usize,
    ) -> NexusResult<KnowledgeGraphSubgraphDto> {
        use std::collections::{BTreeMap, BTreeSet};

        let cap = max_nodes.clamp(1, 120);
        let center_id: Option<u64> = center_file_id
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .and_then(|s| s.parse::<u64>().ok());

        let mut selected: BTreeMap<u64, FileRef> = BTreeMap::new();
        let mut edge_map: BTreeMap<(u64, u64), (f64, String)> = BTreeMap::new();

        if let Some(cid) = center_id
            && let Some(center_file) = self.store.get_file(FileId(cid))?
        {
            selected.insert(cid, center_file);
            if let Ok(related) =
                KnowledgeGraph::related_files(&self.store, FileId(cid), 0.3, cap.saturating_sub(1))
            {
                for r in related {
                    if selected.len() >= cap {
                        break;
                    }
                    if let Some(f) = self.store.get_file(r.file_id)? {
                        selected.insert(r.file_id.0, f);
                        let key = (cid.min(r.file_id.0), cid.max(r.file_id.0));
                        edge_map.insert(
                            key,
                            (
                                r.max_confidence.clamp(0.1, 1.0),
                                format!("{} shared entities", r.shared_entity_count),
                            ),
                        );
                    }
                }
            }
            if selected.len() < cap
                && let Ok(recs) =
                    nexus_knowledge::recommend_related_files(&self.store, FileId(cid), 0.3, cap)
            {
                for rec in recs {
                    if selected.len() >= cap {
                        break;
                    }
                    if !selected.contains_key(&rec.file_id.0)
                        && let Some(f) = self.store.get_file(rec.file_id)?
                    {
                        selected.insert(rec.file_id.0, f);
                        let key = (cid.min(rec.file_id.0), cid.max(rec.file_id.0));
                        let reason = rec
                            .reasons
                            .into_iter()
                            .next()
                            .map(format_reason)
                            .unwrap_or_else(|| "related".to_owned());
                        edge_map
                            .entry(key)
                            .or_insert(((rec.score / 5.0).clamp(0.2, 1.0), reason));
                    }
                }
            }
        } else {
            let files = self
                .store
                .browse_files(&nexus_storage::collections::BrowseFilter {
                    limit: cap,
                    offset: 0,
                    ..nexus_storage::collections::BrowseFilter::default()
                })?;
            for f in files {
                selected.insert(f.id.0, f);
            }
        }

        // Add real KG edges among included nodes.
        let ids: Vec<u64> = selected.keys().copied().collect();
        let id_set: BTreeSet<u64> = ids.iter().copied().collect();
        for &fid in &ids {
            if let Ok(related) = KnowledgeGraph::related_files(&self.store, FileId(fid), 0.3, 12) {
                for r in related {
                    if r.file_id.0 != fid && id_set.contains(&r.file_id.0) {
                        let key = (fid.min(r.file_id.0), fid.max(r.file_id.0));
                        edge_map.entry(key).or_insert((
                            r.max_confidence.clamp(0.1, 1.0),
                            format!("{} shared entities", r.shared_entity_count),
                        ));
                    }
                }
            }
        }

        // Add real shared-tag edges when present (bounded to avoid O(n^2) clutter).
        let mut by_tag: BTreeMap<String, Vec<u64>> = BTreeMap::new();
        for &fid in &ids {
            if let Ok(tags) = self.store.list_tags_for_file(FileId(fid)) {
                for tag in tags {
                    by_tag.entry(tag).or_default().push(fid);
                }
            }
        }
        for (tag, members) in by_tag {
            if members.len() < 2 {
                continue;
            }
            for pair in members.windows(2) {
                let key = (pair[0].min(pair[1]), pair[0].max(pair[1]));
                edge_map
                    .entry(key)
                    .or_insert((0.55, format!("shared tag '{tag}'")));
            }
        }

        let nodes = selected
            .into_values()
            .map(|f| GraphNodeDto {
                id: f.id.0.to_string(),
                file_id: f.id.0,
                label: f.display_name,
                modality: classify_graph_modality(&f.ext).to_owned(),
                cluster: f.root_id.0.clone(),
                root_id: f.root_id.0,
                rel_path: f.rel_path,
                ext: f.ext,
                size_bytes: f.size_bytes,
            })
            .collect();

        let edges = edge_map
            .into_iter()
            .map(|((a, b), (weight, reason))| GraphEdgeDto {
                source: a.to_string(),
                target: b.to_string(),
                weight,
                reason,
            })
            .collect();

        Ok(KnowledgeGraphSubgraphDto {
            center_file_id: center_id.map(|id| id.to_string()),
            nodes,
            edges,
        })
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

    /// Compute real Smart Cleanup buckets (`>500 MB` videos, deterministic screenshots,
    /// exact SHA-256 duplicates — zero auto-deletion, `Subphase 15.1.1`).
    pub fn get_smart_cleanup_summary(&self) -> NexusResult<SmartCleanupSummaryDto> {
        const VIDEO_EXTS: &[&str] = &["mp4", "mkv", "mov", "webm", "avi", "m4v"];
        let duplicate_reclaimable_bytes: u64 = self
            .store
            .duplicate_report("sha256")?
            .into_iter()
            .filter(|g| g.files.len() >= 2)
            .map(|g| g.reclaimable_bytes)
            .sum();

        let rows = self.store.list_media_timeline_rows(&[], &[], 10_000)?;
        let mut large_videos: Vec<SmartCleanupItemDto> = Vec::new();
        let mut screenshots: Vec<SmartCleanupItemDto> = Vec::new();
        for f in rows {
            let ext_lower = f.ext.to_ascii_lowercase();
            if VIDEO_EXTS.contains(&ext_lower.as_str())
                && f.size_bytes >= LARGE_VIDEO_THRESHOLD_BYTES
            {
                large_videos.push(SmartCleanupItemDto {
                    file_id: f.file_id,
                    root_id: f.root_id.clone(),
                    rel_path: f.rel_path.clone(),
                    display_name: f.display_name.clone(),
                    ext: ext_lower.clone(),
                    size_bytes: f.size_bytes,
                    reason: "Large video (>500 MB)".to_owned(),
                });
            }
            let has_camera_exif = f.camera_make.is_some() || f.camera_model.is_some();
            if nexus_media::is_likely_screenshot(
                &f.display_name,
                &f.rel_path,
                &ext_lower,
                has_camera_exif,
                f.width,
                f.height,
            ) {
                screenshots.push(SmartCleanupItemDto {
                    file_id: f.file_id,
                    root_id: f.root_id,
                    rel_path: f.rel_path,
                    display_name: f.display_name,
                    ext: ext_lower,
                    size_bytes: f.size_bytes,
                    reason: "Screenshot".to_owned(),
                });
            }
        }
        large_videos.sort_by_key(|i| std::cmp::Reverse(i.size_bytes));
        screenshots.sort_by_key(|i| std::cmp::Reverse(i.size_bytes));
        let large_videos_bytes: u64 = large_videos.iter().map(|i| i.size_bytes).sum();
        let screenshots_bytes: u64 = screenshots.iter().map(|i| i.size_bytes).sum();
        let total_reviewable_bytes = duplicate_reclaimable_bytes
            .saturating_add(large_videos_bytes)
            .saturating_add(screenshots_bytes);

        Ok(SmartCleanupSummaryDto {
            duplicate_reclaimable_bytes,
            large_videos_bytes,
            screenshots_bytes,
            total_reviewable_bytes,
            large_videos,
            screenshots,
        })
    }

    /// Compute exact SHA-256 duplicate groups plus optional visual `dHash` near-duplicate clusters (`Subphase 4.1.1`).
    ///
    /// Visual clustering never fabricates hashes: in this zero-external-decoder Apache-2.0 build,
    /// uncompressed 24-bit and 32-bit `BI_RGB` BMP images are hashed perceptually via
    /// [`nexus_media::compute_bmp_dhash_file`] + [`nexus_media::find_similar_images`], while
    /// compressed image formats without a linked pixel decoder are skipped safely.
    pub fn list_duplicate_clusters(
        &self,
        include_visual: bool,
        hamming_threshold: u32,
    ) -> NexusResult<Vec<DuplicateClusterDto>> {
        use std::collections::{HashMap, HashSet};

        let mut clusters: Vec<DuplicateClusterDto> = Vec::new();
        let mut exact_group_by_file: HashMap<FileId, usize> = HashMap::new();

        for g in self.store.duplicate_report("sha256")? {
            if g.files.len() < 2 {
                continue;
            }
            let mut hex = String::with_capacity(g.digest.len() * 2);
            for b in &g.digest {
                use std::fmt::Write;
                let _ = write!(&mut hex, "{b:02x}");
            }
            let prefix = &hex[..hex.len().min(16)];
            let mut files = g.files;
            files.sort_by_key(|f| f.id.0);
            let cluster_idx = clusters.len();
            for f in &files {
                exact_group_by_file.insert(f.id, cluster_idx);
            }
            let total: u64 = files.iter().map(|f| f.size_bytes).sum();
            let largest = files.iter().map(|f| f.size_bytes).max().unwrap_or(0);
            clusters.push(DuplicateClusterDto {
                cluster_id: format!("exact:{prefix}"),
                match_type: "exact".to_owned(),
                reclaimable_bytes: g.reclaimable_bytes.max(total.saturating_sub(largest)),
                files,
            });
        }

        if include_visual {
            let max_items = nexus_media::DEFAULT_MAX_SIMILARITY_ITEMS.min(2_000);
            let limits = MediaLimits::default();
            let mut hashed: Vec<(FileId, u64)> = Vec::new();
            let mut offset = 0usize;
            loop {
                let page = self
                    .store
                    .browse_files(&nexus_storage::collections::BrowseFilter {
                        limit: MAX_PAGE_LIMIT,
                        offset,
                        ..nexus_storage::collections::BrowseFilter::default()
                    })?;
                if page.is_empty() {
                    break;
                }
                let page_len = page.len();
                for f in page {
                    if hashed.len() >= max_items {
                        break;
                    }
                    if f.ext.eq_ignore_ascii_case("bmp")
                        && let Ok(root_path) = self.canonical_root_path(&f.root_id.0)
                        && let Ok(abs) =
                            nexus_filesystem::resolve_within_root(&root_path, &f.rel_path)
                        && let Ok(Some(hash)) = nexus_media::compute_bmp_dhash_file(&abs, &limits)
                    {
                        hashed.push((f.id, hash));
                    }
                }
                if page_len < MAX_PAGE_LIMIT || hashed.len() >= max_items {
                    break;
                }
                offset += page_len;
            }

            let groups = nexus_media::find_similar_images(
                &hashed,
                hamming_threshold.min(64),
                nexus_media::DEFAULT_MAX_SIMILARITY_ITEMS,
            )?;
            for group in groups {
                let mut files: Vec<FileRef> = group
                    .members
                    .iter()
                    .filter_map(|id| self.store.get_file(*id).ok().flatten())
                    .collect();
                if files.len() < 2 {
                    continue;
                }
                // Skip visual cluster when every member is already inside the same exact cluster.
                let exact_ids: HashSet<Option<usize>> = files
                    .iter()
                    .map(|f| exact_group_by_file.get(&f.id).copied())
                    .collect();
                if exact_ids.len() == 1 && exact_ids.iter().next().is_some_and(|e| e.is_some()) {
                    continue;
                }
                files.sort_by_key(|f| f.id.0);
                let total: u64 = files.iter().map(|f| f.size_bytes).sum();
                let largest = files.iter().map(|f| f.size_bytes).max().unwrap_or(0);
                clusters.push(DuplicateClusterDto {
                    cluster_id: format!("visual:{}", group.anchor_id.0),
                    match_type: "visual".to_owned(),
                    reclaimable_bytes: total.saturating_sub(largest),
                    files,
                });
            }
        }

        clusters.sort_by(|a, b| {
            b.reclaimable_bytes
                .cmp(&a.reclaimable_bytes)
                .then_with(|| a.cluster_id.cmp(&b.cluster_id))
        });
        Ok(clusters)
    }

    /// Execute approval-gated cleanup for explicitly selected indexed files (`Subphase 4.1.3`).
    ///
    /// Enforces:
    /// - Non-empty approval token (`len >= 8`; `PermanentDelete` requires `APPROVE-DELETE:` prefix).
    /// - Root containment check via `resolve_within_root` (blocks `../`, symlink escapes, ADS).
    /// - `RecycleBin` (default): moves files to a private per-user recoverable trash folder.
    /// - Atomic SQLite soft-delete + `search_outbox` delete entry + `audit_log` entry per file.
    pub fn execute_approved_cleanup(
        &mut self,
        file_ids: Vec<String>,
        mode: CleanupMode,
        approval_token: String,
    ) -> NexusResult<CleanupResultDto> {
        let default_trash = resolve_default_trash_dir();
        self.execute_approved_cleanup_in(file_ids, mode, approval_token, Some(&default_trash))
    }

    /// Execute approval-gated cleanup using an explicit trash directory (test-safe, zero env mutation).
    pub fn execute_approved_cleanup_in(
        &mut self,
        file_ids: Vec<String>,
        mode: CleanupMode,
        approval_token: String,
        trash_override: Option<&Path>,
    ) -> NexusResult<CleanupResultDto> {
        let token = approval_token.trim();
        if token.len() < 8 || token.chars().any(char::is_control) {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                "explicit approval token (min 8 printable chars) is required for cleanup",
                false,
            ));
        }
        if mode == CleanupMode::PermanentDelete && !token.starts_with("APPROVE-DELETE:") {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                "permanent deletion requires explicit 'APPROVE-DELETE:' approval token",
                false,
            ));
        }
        if file_ids.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "at least one file ID must be provided for cleanup",
                false,
            ));
        }

        let mut seen = std::collections::HashSet::new();
        let mut removed_file_ids = Vec::new();
        let mut reclaimed_bytes = 0u64;
        let mut failed = Vec::new();
        let now = now_ms();
        let action_name = match mode {
            CleanupMode::RecycleBin => "cleanup_recycle_bin",
            CleanupMode::PermanentDelete => "cleanup_permanent_delete",
        };
        let trash_dir = if mode == CleanupMode::RecycleBin {
            Some(
                trash_override
                    .map(Path::to_path_buf)
                    .unwrap_or_else(resolve_default_trash_dir),
            )
        } else {
            None
        };

        for raw_id in file_ids {
            let trimmed = raw_id.trim();
            if trimmed.is_empty() || !seen.insert(trimmed.to_owned()) {
                continue;
            }
            let file_id = match trimmed.parse::<u64>() {
                Ok(id) => id,
                Err(_) => {
                    failed.push(CleanupFailureDto {
                        file_id: trimmed.to_owned(),
                        reason: "invalid file ID".to_owned(),
                    });
                    continue;
                }
            };
            let Some(file) = self.store.get_file(FileId(file_id))? else {
                failed.push(CleanupFailureDto {
                    file_id: trimmed.to_owned(),
                    reason: format!("file not found: {file_id}"),
                });
                continue;
            };
            let abs = match self
                .canonical_root_path(&file.root_id.0)
                .and_then(|root| nexus_filesystem::resolve_within_root(&root, &file.rel_path))
            {
                Ok(p) => p,
                Err(e) => {
                    let _ = self.store.append_audit(
                        "user",
                        action_name,
                        Some(&file.rel_path),
                        "error",
                        Some(&format!(
                            "{{\"file_id\":{file_id},\"error\":{}}}",
                            serde_json::to_string(&e.message).unwrap_or_else(|_| "\"\"".to_owned())
                        )),
                        now,
                    );
                    failed.push(CleanupFailureDto {
                        file_id: trimmed.to_owned(),
                        reason: e.message,
                    });
                    continue;
                }
            };
            let meta = match std::fs::symlink_metadata(&abs) {
                Ok(m) if m.is_file() => m,
                Ok(_) => {
                    failed.push(CleanupFailureDto {
                        file_id: trimmed.to_owned(),
                        reason: "target is not a regular file".to_owned(),
                    });
                    continue;
                }
                Err(e) => {
                    failed.push(CleanupFailureDto {
                        file_id: trimmed.to_owned(),
                        reason: format!("cannot stat file: {e}"),
                    });
                    continue;
                }
            };

            let move_res = match (mode, trash_dir.as_deref()) {
                (CleanupMode::RecycleBin, Some(td)) => {
                    move_file_to_trash(&abs, td, file_id, &file.display_name, now).map(Some)
                }
                (CleanupMode::PermanentDelete, _) => std::fs::remove_file(&abs)
                    .map(|()| None)
                    .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false)),
                _ => Err(NexusError::new(
                    NexusErrorCode::Internal,
                    "trash directory unavailable",
                    false,
                )),
            };

            match move_res {
                Ok(trash_dest) => {
                    let size = meta.len();
                    let _ = self.store.mark_file_deleted(FileId(file_id), now)?;
                    let details = match trash_dest {
                        Some(tp) => {
                            let bin_id = tp
                                .file_name()
                                .map(|n| n.to_string_lossy().into_owned())
                                .unwrap_or_default();
                            if !bin_id.is_empty() {
                                let manifest = BinItemDto {
                                    bin_id: bin_id.clone(),
                                    file_id,
                                    root_id: file.root_id.0.clone(),
                                    rel_path: file.rel_path.clone(),
                                    display_name: file.display_name.clone(),
                                    ext: file.ext.clone(),
                                    size_bytes: size,
                                    trashed_at_ms: now,
                                    trash_path: tp.to_string_lossy().into_owned(),
                                    exists_on_disk: true,
                                };
                                let _ = write_bin_manifest(&tp, &manifest);
                            }
                            format!(
                                "{{\"file_id\":{file_id},\"mode\":\"{}\",\"reclaimed_bytes\":{size},\"trash_path\":{}}}",
                                mode.as_str(),
                                serde_json::to_string(&tp.to_string_lossy().into_owned())
                                    .unwrap_or_else(|_| "\"\"".to_owned()),
                            )
                        }
                        None => format!(
                            "{{\"file_id\":{file_id},\"mode\":\"{}\",\"reclaimed_bytes\":{size}}}",
                            mode.as_str(),
                        ),
                    };
                    self.store.append_audit(
                        "user",
                        action_name,
                        Some(&file.rel_path),
                        "ok",
                        Some(&details),
                        now,
                    )?;
                    removed_file_ids.push(file_id);
                    reclaimed_bytes = reclaimed_bytes.saturating_add(size);
                }
                Err(e) => {
                    let _ = self.store.append_audit(
                        "user",
                        action_name,
                        Some(&file.rel_path),
                        "error",
                        Some(&format!(
                            "{{\"file_id\":{file_id},\"error\":{}}}",
                            serde_json::to_string(&e.message).unwrap_or_else(|_| "\"\"".to_owned())
                        )),
                        now,
                    );
                    failed.push(CleanupFailureDto {
                        file_id: trimmed.to_owned(),
                        reason: e.message,
                    });
                }
            }
        }

        let mut search_outbox_synced = false;
        if self.search_index.is_some() && !removed_file_ids.is_empty() {
            let _ = self.sync_search_outbox(500)?;
            search_outbox_synced = true;
        }

        Ok(CleanupResultDto {
            mode: mode.as_str().to_owned(),
            removed_file_ids,
            reclaimed_bytes,
            failed,
            search_outbox_synced,
        })
    }

    /// List recoverable items inside the default per-user NEXUS Recycle Bin (`Subphase 8.1.2`).
    pub fn list_bin_items(&self) -> NexusResult<Vec<BinItemDto>> {
        self.list_bin_items_in(&resolve_default_trash_dir())
    }

    /// List recoverable items inside an explicit trash directory (newest-first).
    pub fn list_bin_items_in(&self, trash_dir: &Path) -> NexusResult<Vec<BinItemDto>> {
        if !trash_dir.exists() {
            return Ok(Vec::new());
        }
        let mut items = Vec::new();
        for entry in std::fs::read_dir(trash_dir).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("cannot read trash dir: {e}"),
                false,
            )
        })? {
            let entry = match entry {
                Ok(e) => e,
                Err(_) => continue,
            };
            let path = entry.path();
            let Some(name) = path.file_name().map(|n| n.to_string_lossy().into_owned()) else {
                continue;
            };
            if !name.ends_with(".meta.json") {
                continue;
            }
            let Ok(raw) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Ok(mut dto) = serde_json::from_str::<BinItemDto>(&raw) else {
                continue;
            };
            if !is_safe_bin_id(&dto.bin_id) {
                continue;
            }
            let payload_path = trash_dir.join(&dto.bin_id);
            dto.exists_on_disk = payload_path.is_file();
            dto.trash_path = payload_path.to_string_lossy().into_owned();
            items.push(dto);
        }
        items.sort_by(|a, b| {
            b.trashed_at_ms
                .cmp(&a.trashed_at_ms)
                .then_with(|| a.bin_id.cmp(&b.bin_id))
        });
        Ok(items)
    }

    /// Restore a Recycle Bin item to its original root-contained path (`Subphase 8.1.2`).
    pub fn restore_bin_item(&mut self, bin_id: &str) -> NexusResult<crate::engine::FileOpDto> {
        self.restore_bin_item_in(&resolve_default_trash_dir(), bin_id)
    }

    /// Restore a Recycle Bin item from an explicit trash directory (test-safe).
    pub fn restore_bin_item_in(
        &mut self,
        trash_dir: &Path,
        bin_id: &str,
    ) -> NexusResult<crate::engine::FileOpDto> {
        let trimmed = bin_id.trim();
        if !is_safe_bin_id(trimmed) {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "invalid bin_id (must be a safe filename without path separators)",
                false,
            ));
        }
        let manifest_path = trash_dir.join(format!("{trimmed}.meta.json"));
        let raw = std::fs::read_to_string(&manifest_path).map_err(|_| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("bin item manifest not found: {trimmed}"),
                false,
            )
        })?;
        let manifest: BinItemDto = serde_json::from_str(&raw).map_err(|e| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                format!("invalid bin manifest JSON: {e}"),
                false,
            )
        })?;
        let payload_path = trash_dir.join(trimmed);
        if !payload_path.is_file() {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!("bin payload missing on disk: {trimmed}"),
                false,
            ));
        }
        let dest_abs = self
            .canonical_root_path(&manifest.root_id)
            .and_then(|root| nexus_filesystem::resolve_within_root(&root, &manifest.rel_path))?;
        if dest_abs.exists() {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                format!(
                    "cannot restore over existing file at '{}'; rename or move it first",
                    manifest.rel_path
                ),
                false,
            ));
        }
        if let Some(parent) = dest_abs.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("cannot recreate destination parent directory: {e}"),
                    false,
                )
            })?;
        }
        move_file_verified(&payload_path, &dest_abs)?;
        let _ = std::fs::remove_file(&manifest_path);

        // Re-index root so SQLite & Tantivy stay in sync with the restored file.
        let _ = self.index_root(&manifest.root_id, true, None);
        if self.search_index.is_some() {
            let _ = self.sync_search_outbox(500);
        }

        let now = now_ms();
        self.store.append_audit(
            "user",
            "bin_restore",
            Some(&manifest.rel_path),
            "ok",
            Some(&format!(
                "{{\"bin_id\":{},\"root_id\":{},\"size_bytes\":{}}}",
                serde_json::to_string(trimmed).unwrap_or_else(|_| "\"\"".to_owned()),
                serde_json::to_string(&manifest.root_id).unwrap_or_else(|_| "\"\"".to_owned()),
                manifest.size_bytes,
            )),
            now,
        )?;
        Ok(crate::engine::FileOpDto {
            kind: "bin_restore".to_owned(),
            from_rel: trimmed.to_owned(),
            to_rel: manifest.rel_path,
            size_bytes: manifest.size_bytes,
        })
    }

    /// Permanently empty the default NEXUS Recycle Bin (requires `APPROVE-EMPTY-BIN:` token).
    pub fn empty_bin(&mut self, approval_token: &str) -> NexusResult<EmptyBinResultDto> {
        self.empty_bin_in(&resolve_default_trash_dir(), approval_token)
    }

    /// Permanently empty an explicit trash directory (requires `APPROVE-EMPTY-BIN:` token).
    pub fn empty_bin_in(
        &mut self,
        trash_dir: &Path,
        approval_token: &str,
    ) -> NexusResult<EmptyBinResultDto> {
        let token = approval_token.trim();
        if !token.starts_with("APPROVE-EMPTY-BIN:") {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "emptying the bin requires an explicit approval token starting with 'APPROVE-EMPTY-BIN:'",
                false,
            ));
        }
        let items = self.list_bin_items_in(trash_dir)?;
        let mut deleted_count = 0usize;
        let mut reclaimed_bytes = 0u64;
        let mut failed_count = 0usize;
        for item in items {
            if !is_safe_bin_id(&item.bin_id) {
                failed_count += 1;
                continue;
            }
            let payload_path = trash_dir.join(&item.bin_id);
            let manifest_path = trash_dir.join(format!("{}.meta.json", item.bin_id));
            let mut ok = true;
            if payload_path.is_file() {
                if std::fs::remove_file(&payload_path).is_ok() {
                    reclaimed_bytes = reclaimed_bytes.saturating_add(item.size_bytes);
                } else {
                    ok = false;
                }
            }
            if ok {
                let _ = std::fs::remove_file(&manifest_path);
                deleted_count += 1;
            } else {
                failed_count += 1;
            }
        }
        self.store.append_audit(
            "user",
            "bin_empty",
            Some("recycle_bin"),
            if failed_count == 0 { "ok" } else { "partial" },
            Some(&format!(
                "{{\"deleted_count\":{deleted_count},\"reclaimed_bytes\":{reclaimed_bytes},\"failed_count\":{failed_count}}}"
            )),
            now_ms(),
        )?;
        Ok(EmptyBinResultDto {
            deleted_count,
            reclaimed_bytes,
            failed_count,
        })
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
        let sqlite_encrypted = self.store.is_encrypted();
        let summary_note = if sqlite_encrypted {
            "SQLCipher live SQLite page encryption active; XChaCha20-Poly1305/Argon2id/Ed25519 vault active; OS keystore adapter and self-hosted sync relay (DEBT-020) remain honestly pending."
        } else {
            "XChaCha20-Poly1305/Argon2id/Ed25519 vault active; this session uses an unencrypted SQLite file (SQLCipher open_encrypted available for DEBT-017); OS keystore adapter and self-hosted sync relay (DEBT-020) remain honestly pending."
        };
        Ok(SecurityPostureDto {
            sqlite_at_rest_encrypted: sqlite_encrypted,
            os_keystore_available: false,
            active_consent_grants,
            offline_first_enforced: true,
            untrusted_firewall_active: true,
            e2e_sync_configured: false,
            summary_note: summary_note.to_owned(),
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

fn classify_graph_modality(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "markdown" | "csv" | "tsv"
        | "xlsx" | "xls" | "ppt" | "pptx" => "document",
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp" | "svg" | "tiff" => "image",
        "mp4" | "mov" | "mkv" | "webm" | "avi" | "m4v" | "wmv" => "video",
        "mp3" | "wav" | "flac" | "ogg" | "m4a" | "aac" | "wma" => "audio",
        _ => "other",
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

fn default_multimodal_snapshot() -> nexus_jobs::ResourceSnapshot {
    nexus_jobs::ResourceSnapshot {
        on_ac_power: true,
        battery_pct: 100,
        thermal: nexus_jobs::ThermalState::Nominal,
        ram_free_pct: 60,
        metered_network: false,
        offline: true,
        disk_free_bytes: 10 * 1024 * 1024 * 1024,
        cache_used_bytes: 0,
        cache_cap_bytes: 512 * 1024 * 1024,
    }
}

fn resolve_default_trash_dir() -> PathBuf {
    if let Some(override_dir) = std::env::var_os("NEXUS_TRASH_DIR")
        && !override_dir.is_empty()
    {
        return PathBuf::from(override_dir);
    }
    #[cfg(target_os = "windows")]
    if let Some(base) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA")) {
        return PathBuf::from(base).join("NEXUS").join("trash");
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("NEXUS")
            .join("trash");
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME")
            && !xdg.is_empty()
        {
            return PathBuf::from(xdg).join("NEXUS").join("trash");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("NEXUS")
                .join("trash");
        }
    }
    std::env::temp_dir().join("nexus_trash")
}

fn sanitize_trash_name(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .take(96)
        .collect();
    let trimmed = cleaned.trim_matches('.').trim_matches('_');
    if trimmed.is_empty() {
        "file".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn is_safe_bin_id(bin_id: &str) -> bool {
    !bin_id.is_empty()
        && bin_id != "."
        && bin_id != ".."
        && !bin_id.contains('/')
        && !bin_id.contains('\\')
        && !bin_id.contains('\0')
        && !bin_id.contains(':')
        && !bin_id.ends_with(".meta.json")
}

fn write_bin_manifest(payload_path: &Path, manifest: &BinItemDto) -> NexusResult<()> {
    let mut os = payload_path.as_os_str().to_os_string();
    os.push(".meta.json");
    let manifest_path = PathBuf::from(os);
    let json = serde_json::to_string_pretty(manifest).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot serialize bin manifest: {e}"),
            false,
        )
    })?;
    std::fs::write(&manifest_path, json).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot write bin manifest: {e}"),
            false,
        )
    })
}

fn move_file_verified(src: &Path, dest: &Path) -> NexusResult<()> {
    match std::fs::rename(src, dest) {
        Ok(()) => Ok(()),
        Err(_) => {
            let copied = std::fs::copy(src, dest).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("cross-device copy failed: {e}"),
                    false,
                )
            })?;
            let orig_len = std::fs::metadata(src).map(|m| m.len()).unwrap_or(copied);
            if copied != orig_len {
                let _ = std::fs::remove_file(dest);
                return Err(NexusError::new(
                    NexusErrorCode::Internal,
                    "cross-device copy size mismatch; original preserved",
                    false,
                ));
            }
            std::fs::remove_file(src).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("could not remove source after copy: {e}"),
                    false,
                )
            })
        }
    }
}

fn move_file_to_trash(
    src: &Path,
    trash_dir: &Path,
    file_id: u64,
    display_name: &str,
    now_ms: i64,
) -> NexusResult<PathBuf> {
    std::fs::create_dir_all(trash_dir).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot create recoverable trash dir: {e}"),
            false,
        )
    })?;
    let safe_name = sanitize_trash_name(display_name);
    let mut dest = trash_dir.join(format!("{now_ms}_{file_id}_{safe_name}"));
    let mut suffix = 1u32;
    while dest.exists() {
        dest = trash_dir.join(format!("{now_ms}_{file_id}_{suffix}_{safe_name}"));
        suffix += 1;
    }
    match std::fs::rename(src, &dest) {
        Ok(()) => Ok(dest),
        Err(_) => {
            // Cross-device fallback: verified copy before removing original.
            let copied = std::fs::copy(src, &dest).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("cross-device trash copy failed: {e}"),
                    false,
                )
            })?;
            let orig_len = std::fs::metadata(src).map(|m| m.len()).unwrap_or(copied);
            if copied != orig_len {
                let _ = std::fs::remove_file(&dest);
                return Err(NexusError::new(
                    NexusErrorCode::Internal,
                    "cross-device trash copy size mismatch; original preserved",
                    false,
                ));
            }
            std::fs::remove_file(src).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("could not remove original after trash copy: {e}"),
                    false,
                )
            })?;
            Ok(dest)
        }
    }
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
