//! Layer 5 stateful facade (`EngineSession`) — Slice 1 (`S2-P2.2-01`):
//! system lifecycle, storage roots, indexing, browsing, safe file ops, jobs, cancellation, and audit log.

use crate::{ContractInfo, get_contract_info};
use nexus_domain::{Availability, FileRef, JobStatus};
use nexus_editor::EditSession;
use nexus_filesystem::path_guard::resolve_within_root;
use nexus_filesystem::{
    check_root_availability, discover_volumes, probe_root_permissions as probe_fs_permissions,
    safe_copy, safe_move, safe_rename,
};
use nexus_indexer::{IndexOptions, index_storage_root};
use nexus_jobs::{DiagnosticsSnapshot, JobScheduler};
use nexus_kernel::{CancelToken, FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use nexus_search::NexusSearchIndex;
use nexus_semantic::QuantizedVectorStore;
use nexus_storage::NexusStore;
use nexus_storage::collections::{BrowseFilter, BrowseSort};
use nexus_storage::repo::StorageRootRecord;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// Maximum items returned per paginated call (`API_BRIDGE_CONTRACTS.md`).
pub const MAX_PAGE_LIMIT: usize = 500;

/// Serializable pagination input.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PageRequest {
    /// Maximum items (`1..=500`).
    pub limit: usize,
    /// Zero-based offset.
    pub offset: usize,
}

impl Default for PageRequest {
    fn default() -> Self {
        Self {
            limit: 100,
            offset: 0,
        }
    }
}

/// Serializable visual folder summary for Gallery Folders Grid (`Subphase 7.2.1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderSummaryDto {
    /// Owning storage root ID.
    pub root_id: String,
    /// Normalized root-relative folder path (`""` for files directly inside the root).
    pub rel_path: String,
    /// Friendly leaf folder name (or root label when `rel_path` is empty).
    pub name: String,
    /// Number of active files directly inside this folder.
    pub item_count: usize,
    /// Total byte size across active files directly inside this folder.
    pub total_bytes: u64,
    /// Newest media file ID (or newest file ID) used as primary cover thumbnail.
    pub cover_file_id: Option<u64>,
    /// Up to 4 newest file IDs for optional 2×2 collage covers.
    #[serde(default)]
    pub preview_file_ids: Vec<u64>,
    /// Latest file modification timestamp (Unix ms).
    pub latest_mtime_ms: i64,
}

/// Serializable detected local volume descriptor (`S3-P3.1-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VolumeDto {
    /// Stable normalized identifier (e.g., `win:C`, `posix:/`).
    pub id: String,
    /// Human-readable mount label.
    pub label: String,
    /// Local mount path string.
    pub mount_path: String,
    /// Coarse volume classification (`fixed`, `removable`, `network`, `unknown`).
    pub kind: String,
    /// Observed accessibility (`read_write`, `read_only`, `permission_denied`, `unavailable`).
    pub access: String,
    /// True when currently reachable and readable.
    pub available: bool,
    /// True only when mount evidence indicates a removable device.
    pub is_removable: bool,
    /// Free capacity in bytes when reported safely by the OS (`None` if unavailable).
    #[serde(default)]
    pub free_bytes: Option<u64>,
    /// Total capacity in bytes when reported safely by the OS (`None` if unavailable).
    #[serde(default)]
    pub total_bytes: Option<u64>,
}

/// Serializable non-destructive root permission probe result (`S3-P3.1-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RootPermissionDto {
    /// Probed filesystem path string.
    pub path: String,
    /// True when the path exists.
    pub exists: bool,
    /// True when the path is a directory.
    pub is_dir: bool,
    /// True when directory enumeration succeeds.
    pub readable: bool,
    /// Best-effort indicator from OS metadata (`!readonly`); never writes probe files.
    pub writable: bool,
    /// Honest diagnostic or caveat explaining probe status.
    pub reason: Option<String>,
}

/// Serialized hidden or `.nomedia`-excluded folder entry (`Subphase 11.2.1`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiddenFolderDto {
    /// Owning storage root ID.
    pub root_id: String,
    /// Normalized root-relative folder path (`""` = root itself).
    pub rel_path: String,
    /// `"user_hidden"` or `"nomedia"`.
    pub reason: String,
    /// Creation timestamp (Unix ms).
    pub created_at_ms: i64,
}

/// Serialized PIN-locked folder entry (`Subphase 15.2.1`).
/// Never includes salt/hash material or plaintext PINs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LockedFolderDto {
    /// Owning storage root ID.
    pub root_id: String,
    /// Normalized root-relative folder path (`""` = root itself).
    pub rel_path: String,
    /// Whether this folder has been unlocked for the current in-memory session.
    pub is_unlocked: bool,
    /// Creation timestamp (Unix ms).
    pub created_at_ms: i64,
}

/// Serializable storage root descriptor.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RootDto {
    /// Stable root identifier.
    pub id: String,
    /// User-friendly label.
    pub label: String,
    /// Canonical filesystem path or platform URI.
    pub canonical_uri: String,
    /// Optional removable volume UUID.
    pub volume_uuid: Option<String>,
    /// Current online/offline availability.
    pub availability: Availability,
    /// Whether selective sync is enabled.
    pub sync_enabled: bool,
    /// Creation timestamp (Unix ms).
    pub created_at_ms: i64,
}

impl From<StorageRootRecord> for RootDto {
    fn from(r: StorageRootRecord) -> Self {
        Self {
            id: r.id.0,
            label: r.label,
            canonical_uri: r.canonical_uri,
            volume_uuid: r.volume_uuid,
            availability: r.availability,
            sync_enabled: r.sync_enabled,
            created_at_ms: r.created_at_ms,
        }
    }
}

/// Serializable immediate directory entry returned by [`EngineSession::list_directory`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirEntryDto {
    /// Root-relative path using forward slashes.
    pub rel_path: String,
    /// Entry basename (raw Unicode).
    pub name: String,
    /// True when the entry is a directory.
    pub is_dir: bool,
    /// File size in bytes (`0` for directories).
    pub size_bytes: u64,
    /// Last modification timestamp in Unix ms (`0` if unavailable).
    pub mtime_ms: i64,
}

/// Paginated directory listing response.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirPageDto {
    /// Immediate children in the requested page.
    pub entries: Vec<DirEntryDto>,
    /// Total accessible entries seen before pagination.
    pub total: usize,
    /// Entries skipped due to permission errors or unsafe symlinks.
    pub skipped: usize,
}

/// Serializable summary returned by [`EngineSession::index_root`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexSummaryDto {
    /// Root ID indexed.
    pub root_id: String,
    /// Newly inserted or updated files.
    pub indexed: usize,
    /// Unchanged files skipped.
    pub unchanged: usize,
    /// Missing files marked deleted.
    pub removed: usize,
    /// Files skipped gracefully (permissions, symlinks, cancellation).
    pub skipped: usize,
    /// True when cancelled cooperatively.
    pub cancelled: bool,
    /// True when bounded discovery cap was reached.
    pub truncated: bool,
}

/// Serializable browse query filter.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BrowseRequest {
    /// Optional root ID filter.
    pub root_id: Option<String>,
    /// Optional lowercase extension filter (no leading dot).
    pub ext: Option<String>,
    /// Optional exact tag filter.
    pub tag: Option<String>,
    /// Optional filename substring filter.
    pub name_contains: Option<String>,
    /// Optional minimum file size in bytes.
    pub min_size_bytes: Option<u64>,
    /// Optional sort order.
    pub sort: Option<BrowseSort>,
    /// Page window.
    pub page: PageRequest,
}

/// Serializable result of a safe file operation (`rename`, `copy`, `move`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileOpDto {
    /// Operation name (`rename`, `copy`, or `move`).
    pub kind: String,
    /// Original root-relative path.
    pub from_rel: String,
    /// Resulting root-relative path.
    pub to_rel: String,
    /// Verified destination byte size.
    pub size_bytes: u64,
}

/// Serializable audit log entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditDto {
    /// Monotonic audit row ID.
    pub id: i64,
    /// Actor (`user`, `system`, etc.).
    pub actor: String,
    /// Action name.
    pub action: String,
    /// Optional target resource or relative path.
    pub target: Option<String>,
    /// Outcome (`ok`, `cancelled`, `failed`, `denied`).
    pub outcome: String,
    /// Optional JSON payload.
    pub meta_json: Option<String>,
    /// Event timestamp in Unix ms.
    pub created_at_ms: i64,
}

/// Serializable job scheduler diagnostics.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiagnosticsDto {
    /// Queued job count.
    pub queued: usize,
    /// Running job count.
    pub running: usize,
    /// Paused job count.
    pub paused: usize,
    /// Completed job count.
    pub completed: usize,
    /// Failed job count.
    pub failed: usize,
    /// Cancelled job count.
    pub cancelled: usize,
    /// Active throttle reason if constrained.
    pub active_throttle_reason: Option<String>,
}

impl From<DiagnosticsSnapshot> for DiagnosticsDto {
    fn from(d: DiagnosticsSnapshot) -> Self {
        Self {
            queued: d.queued,
            running: d.running,
            paused: d.paused,
            completed: d.completed,
            failed: d.failed,
            cancelled: d.cancelled,
            active_throttle_reason: d.active_throttle_reason,
        }
    }
}

/// Stateful pure-Rust engine session backing `nexus-frb-glue` and direct Rust tests.
pub struct EngineSession {
    pub(crate) store: NexusStore,
    pub(crate) search_index: Option<NexusSearchIndex>,
    pub(crate) vector_store: Option<QuantizedVectorStore>,
    pub(crate) multi_shard_store: Option<nexus_semantic::MultiShardVectorStore>,
    pub(crate) vectors_dir: Option<PathBuf>,
    pub(crate) models_dir: Option<PathBuf>,
    pub(crate) edit_sessions: HashMap<String, EditSession>,
    pub(crate) scheduler: JobScheduler,
    cancel_tokens: HashMap<String, CancelToken>,
    pub(crate) unlocked_folders: std::collections::HashSet<(String, String)>,
    pub(crate) next_job_seq: u64,
}

fn derive_sibling_data_dirs(db_path: &Path) -> (Option<PathBuf>, Option<PathBuf>) {
    // Convention used across Android, Windows, Linux & macOS: <dataDir>/db/nexus.sqlite
    let base = db_path.parent().and_then(|parent| {
        if parent
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("db"))
        {
            parent.parent()
        } else {
            Some(parent)
        }
    });
    match base {
        Some(dir) if !dir.as_os_str().is_empty() => {
            (Some(dir.join("vectors")), Some(dir.join("models")))
        }
        _ => (None, None),
    }
}

impl EngineSession {
    /// Open or create a persistent SQLite WAL-backed engine session under `db_path`.
    pub fn open(db_path: impl AsRef<Path>) -> NexusResult<Self> {
        let path = db_path.as_ref();
        let (vectors_dir, models_dir) = derive_sibling_data_dirs(path);
        let store = NexusStore::open(path, now_ms())?;
        let mut session = Self {
            store,
            search_index: None,
            vector_store: None,
            multi_shard_store: None,
            vectors_dir,
            models_dir,
            edit_sessions: HashMap::new(),
            scheduler: JobScheduler::new(128),
            cancel_tokens: HashMap::new(),
            unlocked_folders: std::collections::HashSet::new(),
            next_job_seq: 1,
        };
        let vdir = session.resolved_vectors_dir();
        session.multi_shard_store = nexus_semantic::MultiShardVectorStore::open_dir(&vdir).ok();
        Ok(session)
    }

    /// Open or create a live SQLCipher-encrypted engine session keyed by `key` (`DEBT-017`).
    pub fn open_encrypted(
        db_path: impl AsRef<Path>,
        key: &nexus_crypto::KeyBytes,
    ) -> NexusResult<Self> {
        let path = db_path.as_ref();
        let (vectors_dir, models_dir) = derive_sibling_data_dirs(path);
        let store = NexusStore::open_encrypted(path, key, now_ms())?;
        let mut session = Self {
            store,
            search_index: None,
            vector_store: None,
            multi_shard_store: None,
            vectors_dir,
            models_dir,
            edit_sessions: HashMap::new(),
            scheduler: JobScheduler::new(128),
            cancel_tokens: HashMap::new(),
            unlocked_folders: std::collections::HashSet::new(),
            next_job_seq: 1,
        };
        let vdir = session.resolved_vectors_dir();
        session.multi_shard_store = nexus_semantic::MultiShardVectorStore::open_dir(&vdir).ok();
        Ok(session)
    }

    /// Create an isolated in-memory engine session (tests / ephemeral sessions).
    pub fn open_in_memory() -> NexusResult<Self> {
        let store = NexusStore::open_in_memory(now_ms())?;
        Ok(Self {
            store,
            search_index: None,
            vector_store: None,
            multi_shard_store: None,
            vectors_dir: None,
            models_dir: None,
            edit_sessions: HashMap::new(),
            scheduler: JobScheduler::new(128),
            cancel_tokens: HashMap::new(),
            unlocked_folders: std::collections::HashSet::new(),
            next_job_seq: 1,
        })
    }

    /// Explicitly open or reload the persistent multi-shard `NXV1` vector store from `dir`.
    pub fn open_multishard_vectors(&mut self, dir: impl AsRef<Path>) -> NexusResult<()> {
        let path = dir.as_ref().to_path_buf();
        let store = nexus_semantic::MultiShardVectorStore::open_dir(&path)?;
        self.vectors_dir = Some(path);
        self.multi_shard_store = Some(store);
        Ok(())
    }

    /// Prune deleted `file_id`s queued in `search_outbox` from the active multi-shard vector store.
    pub(crate) fn prune_deleted_vectors_from_outbox(&mut self) -> usize {
        let Some(vectors) = self.multi_shard_store.as_mut() else {
            return 0;
        };
        let Ok(pending) = self.store.pending_outbox(5_000) else {
            return 0;
        };
        let mut removed = 0usize;
        for entry in pending {
            if entry.op == "delete" {
                removed += vectors.delete_file(entry.file_id);
            }
        }
        if removed > 0 {
            let _ = vectors.save_all();
        }
        removed
    }

    /// Return a `SigLipLocalRunner` **only** when the local Visual Search Pack passes real
    /// SHA-256 checksum verification (`Subphase 18.2` + `18.3` tamper safety).
    pub fn verified_siglip_runner(&self) -> Option<nexus_semantic::SigLipLocalRunner> {
        let pack_dir = self.resolved_models_dir().join("visual-search");
        let report = nexus_ai::verify_pack_checksums(&pack_dir);
        if report.status == nexus_ai::PackVerificationStatus::Verified {
            Some(nexus_semantic::SigLipLocalRunner::new(pack_dir))
        } else {
            None
        }
    }

    /// Override per-session persistent directories for `NXV1` vector shards and local model packs
    /// (fixes Android/Linux/macOS fallback to ephemeral `std::env::temp_dir()`).
    pub fn set_multimodal_dirs(
        &mut self,
        vectors_dir: Option<PathBuf>,
        models_dir: Option<PathBuf>,
    ) {
        self.vectors_dir = vectors_dir.clone();
        self.models_dir = models_dir;
        if let Some(dir) = vectors_dir {
            self.multi_shard_store = nexus_semantic::MultiShardVectorStore::open_dir(&dir).ok();
        }
    }

    /// Resolve active `vectors/` directory (env override > session app dir > platform default).
    pub(crate) fn resolved_vectors_dir(&self) -> PathBuf {
        if let Some(env_dir) = std::env::var_os("NEXUS_VECTORS_DIR")
            && !env_dir.is_empty()
        {
            return PathBuf::from(env_dir);
        }
        self.vectors_dir
            .clone()
            .unwrap_or_else(nexus_semantic::resolve_default_vectors_dir)
    }

    /// Resolve active `models/` directory (env override > session app dir > platform default).
    pub(crate) fn resolved_models_dir(&self) -> PathBuf {
        if let Some(env_dir) = std::env::var_os("NEXUS_MODELS_DIR")
            && !env_dir.is_empty()
        {
            return PathBuf::from(env_dir);
        }
        self.models_dir
            .clone()
            .unwrap_or_else(nexus_ai::resolve_default_models_dir)
    }

    /// Return honest contract handshake metadata.
    pub fn contract_info(&self) -> ContractInfo {
        get_contract_info()
    }

    /// Run SQLite `PRAGMA integrity_check;`.
    pub fn integrity_check(&self) -> NexusResult<bool> {
        self.store.integrity_check()
    }

    /// Return current canonical SQLite schema version.
    pub fn schema_version(&self) -> NexusResult<i64> {
        self.store.schema_version()
    }

    /// List all registered storage roots.
    pub fn list_roots(&self) -> NexusResult<Vec<RootDto>> {
        Ok(self
            .store
            .list_roots()?
            .into_iter()
            .map(RootDto::from)
            .collect())
    }

    /// Enumerate visible local storage volumes/mounts using safe non-destructive OS probes (`S3-P3.1-01`).
    pub fn list_volumes(&self) -> Vec<VolumeDto> {
        discover_volumes()
            .into_iter()
            .map(|v| VolumeDto {
                id: v.id,
                label: v.label,
                mount_path: v.mount_path.to_string_lossy().into_owned(),
                kind: v.kind.as_str().to_owned(),
                access: v.access.as_str().to_owned(),
                available: v.available,
                is_removable: v.is_removable,
                free_bytes: None,
                total_bytes: None,
            })
            .collect()
    }

    /// Non-destructively probe permissions for a candidate or registered root path (`S3-P3.1-01`).
    pub fn probe_root_permissions(&self, path: &Path) -> RootPermissionDto {
        let status = probe_fs_permissions(path);
        RootPermissionDto {
            path: path.to_string_lossy().into_owned(),
            exists: status.exists,
            is_dir: status.is_dir,
            readable: status.readable,
            writable: status.writable,
            reason: status.reason,
        }
    }

    /// Re-check all registered roots on disk and update `online`/`offline` availability (`S3-P3.1-01`).
    ///
    /// Preserves `volume_uuid`, `sync_enabled`, and `created_at_ms` without deleting user records.
    pub fn refresh_root_availability(&mut self) -> NexusResult<Vec<RootDto>> {
        let existing = self.store.list_roots()?;
        let now = now_ms();
        let mut updated = Vec::with_capacity(existing.len());
        for mut rec in existing {
            let (online, status) = check_root_availability(&rec.canonical_uri);
            let has_indexed_files = !self.store.list_active_files_for_root(&rec.id)?.is_empty();
            let (next_avail, outcome) = if online {
                (Availability::Online, "online")
            } else if status.reason.as_deref() == Some("permission_denied") {
                (Availability::Revoked, "revoked")
            } else if !status.exists && !has_indexed_files {
                (Availability::Missing, "missing")
            } else {
                // Keep cold-storage catalog entries searchable as OfflineDrive without purging.
                (Availability::OfflineDrive, "offline_drive")
            };
            if rec.availability != next_avail {
                rec.availability = next_avail;
                if next_avail == Availability::OfflineDrive {
                    let _ = nexus_indexer::mark_root_offline(&mut self.store, &rec.id)?;
                } else {
                    self.store.upsert_root(&rec)?;
                    if next_avail == Availability::Online {
                        let _ = self
                            .store
                            .set_root_files_availability(&rec.id, Availability::Online)?;
                    }
                }
                self.store.append_audit(
                    "system",
                    "root_availability_changed",
                    Some(&rec.canonical_uri),
                    outcome,
                    None,
                    now,
                )?;
            }
            updated.push(RootDto::from(rec));
        }
        Ok(updated)
    }

    /// Register a local directory as a canonical storage root (never moves/locks user files).
    pub fn add_root(&mut self, root_id: &str, label: &str, path: &Path) -> NexusResult<RootDto> {
        let id = root_id.trim();
        let label_trimmed = label.trim();
        if id.is_empty() || label_trimmed.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "root_id and label must be non-empty",
                false,
            ));
        }
        let perm = probe_fs_permissions(path);
        if !perm.exists {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!("storage root directory does not exist: {}", path.display()),
                false,
            ));
        }
        if !perm.is_dir {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!("storage root path is not a directory: {}", path.display()),
                false,
            ));
        }
        if !perm.readable {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!(
                    "storage root directory is not readable ({}): {}",
                    perm.reason.as_deref().unwrap_or("unknown"),
                    path.display()
                ),
                false,
            ));
        }
        let canonical = std::fs::canonicalize(path).map_err(|e| {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("cannot canonicalize root path: {e}"),
                false,
            )
        })?;
        let now = now_ms();
        let record = StorageRootRecord {
            id: RootId(id.to_owned()),
            label: label_trimmed.to_owned(),
            canonical_uri: canonical.to_string_lossy().into_owned(),
            volume_uuid: None,
            availability: Availability::Online,
            sync_enabled: false,
            created_at_ms: now,
        };
        self.store.upsert_root(&record)?;
        self.store.append_audit(
            "user",
            "add_root",
            Some(&record.canonical_uri),
            "ok",
            None,
            now,
        )?;
        Ok(RootDto::from(record))
    }

    /// Remove a storage root record from NEXUS (user files on disk are NEVER deleted).
    pub fn remove_root(&mut self, root_id: &str) -> NexusResult<bool> {
        let removed = self.store.remove_root(&RootId(root_id.to_owned()))?;
        self.store.append_audit(
            "user",
            "remove_root",
            Some(root_id),
            if removed { "ok" } else { "not_found" },
            None,
            now_ms(),
        )?;
        Ok(removed)
    }

    /// Run an incremental, cancellable indexing pass on a registered root.
    pub fn index_root(
        &mut self,
        root_id: &str,
        compute_hashes: bool,
        op_id: Option<&str>,
    ) -> NexusResult<IndexSummaryDto> {
        let root = self.get_root(root_id)?;
        let root_path = PathBuf::from(&root.canonical_uri);
        if !root_path.is_dir() {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!("storage root is offline or missing: {}", root.canonical_uri),
                true,
            ));
        }

        let job_id = op_id
            .map(str::to_owned)
            .unwrap_or_else(|| self.alloc_job_id("index"));
        let cancel = self
            .cancel_tokens
            .entry(job_id.clone())
            .or_default()
            .clone();
        let _ = self.scheduler.submit(&job_id, "index_root", 10, None, None);
        let opts = IndexOptions {
            compute_hashes,
            ..IndexOptions::default()
        };

        let now = now_ms();
        let report_res = index_storage_root(
            &mut self.store,
            &root.id,
            &root.label,
            &root_path,
            &opts,
            &cancel,
            now,
            None,
        );
        self.cancel_tokens.remove(&job_id);

        match report_res {
            Ok(rep) => {
                if rep.cancelled {
                    let _ = self.scheduler.cancel(&job_id, None);
                } else {
                    // Incrementally populate SQLite media_metadata cache (EXIF, dimensions, duration)
                    // strictly for new/changed files so Gallery opens hit zero disk headers (12.1.2).
                    let _ = self.populate_media_metadata_incremental(&root.id, &root_path, &cancel);
                    if rep.removed > 0 {
                        let _ = self.prune_deleted_vectors_from_outbox();
                    }
                    let _ = self.scheduler.complete(&job_id, None);
                }
                self.store.append_audit(
                    "system",
                    "index_root",
                    Some(root_id),
                    if rep.cancelled { "cancelled" } else { "ok" },
                    Some(&format!(
                        "{{\"indexed\":{},\"unchanged\":{},\"removed\":{},\"skipped\":{}}}",
                        rep.indexed, rep.unchanged, rep.removed, rep.skipped
                    )),
                    now_ms(),
                )?;
                Ok(IndexSummaryDto {
                    root_id: root_id.to_owned(),
                    indexed: rep.indexed,
                    unchanged: rep.unchanged,
                    removed: rep.removed,
                    skipped: rep.skipped,
                    cancelled: rep.cancelled,
                    truncated: rep.truncated,
                })
            }
            Err(e) => {
                let _ = self.scheduler.fail(&job_id, e.clone(), None);
                let _ = self.store.append_audit(
                    "system",
                    "index_root",
                    Some(root_id),
                    "failed",
                    None,
                    now_ms(),
                );
                Err(e)
            }
        }
    }

    /// Incrementally extract dimensions, video/audio duration, and real EXIF metadata
    /// into SQLite `media_metadata` only for files missing from the cache or whose
    /// `(size_bytes, mtime_ms)` changed (`Subphase 12.1.2`).
    fn populate_media_metadata_incremental(
        &mut self,
        root_id: &RootId,
        root_path: &Path,
        cancel: &CancelToken,
    ) -> NexusResult<usize> {
        const IMAGE_EXTS: &[&str] = &[
            "png", "jpg", "jpeg", "webp", "gif", "bmp", "heic", "heif", "tiff", "tif",
        ];
        const EXIF_EXTS: &[&str] = &["jpg", "jpeg", "webp", "tiff", "tif"];
        const AV_EXTS: &[&str] = &[
            "mp4", "mov", "mkv", "webm", "avi", "m4v", "mp3", "wav", "flac", "ogg", "m4a",
        ];
        const MAX_SCAN: usize = 10_000;

        let lim = nexus_media::MediaLimits::default();
        let mut offset = 0usize;
        let mut scanned = 0usize;
        let mut updated = 0usize;
        while scanned < MAX_SCAN {
            if cancel.is_cancelled() {
                break;
            }
            let files = self.store.browse_files(&BrowseFilter {
                root_id: Some(root_id.clone()),
                limit: MAX_PAGE_LIMIT,
                offset,
                ..BrowseFilter::default()
            })?;
            if files.is_empty() {
                break;
            }
            let page_len = files.len();
            for f in files {
                scanned += 1;
                if cancel.is_cancelled() {
                    break;
                }
                let ext = f.ext.to_ascii_lowercase();
                let is_img = IMAGE_EXTS.contains(&ext.as_str());
                let is_av = AV_EXTS.contains(&ext.as_str());
                if !is_img && !is_av {
                    continue;
                }
                if !self
                    .store
                    .needs_media_metadata_refresh(f.id, f.size_bytes, f.mtime_ms)?
                {
                    continue;
                }
                let Ok(abs) = nexus_filesystem::resolve_within_root(root_path, &f.rel_path) else {
                    continue;
                };
                let mut rec = nexus_storage::media_meta::MediaMetadataRecord {
                    file_id: f.id.0,
                    date_source: "mtime".to_owned(),
                    updated_size_bytes: f.size_bytes,
                    updated_mtime_ms: f.mtime_ms,
                    ..nexus_storage::media_meta::MediaMetadataRecord::default()
                };
                if is_img {
                    if let Ok(header) = nexus_media::inspect_image_file_header(&abs, &lim) {
                        rec.width = Some(header.width);
                        rec.height = Some(header.height);
                    }
                    if EXIF_EXTS.contains(&ext.as_str())
                        && let Some(exif) = nexus_media::extract_exif_from_file(&abs)
                    {
                        rec.captured_at_ms = exif.captured_at_ms;
                        rec.camera_make = exif.camera_make;
                        rec.camera_model = exif.camera_model;
                        rec.lens_model = exif.lens_model;
                        rec.gps_lat = exif.gps_lat;
                        rec.gps_lon = exif.gps_lon;
                        rec.orientation = exif.orientation;
                        if rec.captured_at_ms.is_some() {
                            rec.date_source = "exif".to_owned();
                        }
                    }
                    if ext == "bmp"
                        && let Ok(colors) =
                            nexus_media::extract_bmp_dominant_colors_file(&abs, &lim, 3)
                        && !colors.is_empty()
                    {
                        let _ = self.persist_color_tags(f.id.0, &colors);
                    }
                } else if is_av && let Ok(av) = nexus_media::inspect_av_file_header(&abs, &lim) {
                    rec.duration_ms = av.duration_ms;
                }
                self.store.upsert_media_metadata(&rec)?;
                updated += 1;
            }
            if page_len < MAX_PAGE_LIMIT {
                break;
            }
            offset += page_len;
        }
        Ok(updated)
    }

    /// List immediate accessible entries inside a root-relative directory (safe & paginated).
    pub fn list_directory(
        &self,
        root_id: &str,
        rel_dir: &str,
        page: PageRequest,
    ) -> NexusResult<DirPageDto> {
        let root = self.get_root(root_id)?;
        let root_path = std::fs::canonicalize(&root.canonical_uri).map_err(|e| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("root directory unavailable: {e}"),
                true,
            )
        })?;
        let trimmed = rel_dir.trim_matches(['/', '\\']);
        let target_dir = if trimmed.is_empty() {
            root_path.clone()
        } else {
            resolve_within_root(&root_path, trimmed)?
        };
        if !target_dir.is_dir() {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!("directory not found: '{rel_dir}'"),
                false,
            ));
        }

        let read_dir = std::fs::read_dir(&target_dir).map_err(|e| {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("cannot read directory: {e}"),
                false,
            )
        })?;

        let mut entries = Vec::new();
        let mut skipped = 0usize;
        for item in read_dir {
            let Ok(entry) = item else {
                skipped += 1;
                continue;
            };
            let Ok(ft) = entry.file_type() else {
                skipped += 1;
                continue;
            };
            // Never traverse or expose escaping symlinks.
            if ft.is_symlink() {
                skipped += 1;
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let rel_path = if trimmed.is_empty() {
                name.clone()
            } else {
                format!("{trimmed}/{name}")
            };
            let (size_bytes, mtime_ms) = entry
                .metadata()
                .map(|m| {
                    let sz = if ft.is_dir() { 0 } else { m.len() };
                    let mt = m
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                        .and_then(|d| i64::try_from(d.as_millis()).ok())
                        .unwrap_or(0);
                    (sz, mt)
                })
                .unwrap_or((0, 0));
            entries.push(DirEntryDto {
                rel_path,
                name,
                is_dir: ft.is_dir(),
                size_bytes,
                mtime_ms,
            });
        }

        entries.sort_by(|a, b| {
            b.is_dir
                .cmp(&a.is_dir)
                .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
        });
        let total = entries.len();
        let limit = page.limit.clamp(1, MAX_PAGE_LIMIT);
        let slice = entries.into_iter().skip(page.offset).take(limit).collect();
        Ok(DirPageDto {
            entries: slice,
            total,
            skipped,
        })
    }

    /// Browse indexed files in canonical SQLite with deterministic filtering & sorting.
    pub fn browse_files(&self, req: &BrowseRequest) -> NexusResult<Vec<FileRef>> {
        self.store.browse_files(&BrowseFilter {
            root_id: req.root_id.as_deref().map(|s| RootId(s.to_owned())),
            ext: req.ext.clone(),
            tag: req.tag.clone(),
            name_contains: req.name_contains.clone(),
            min_size_bytes: req.min_size_bytes,
            sort: req.sort,
            limit: req.page.limit.clamp(1, MAX_PAGE_LIMIT),
            offset: req.page.offset,
        })
    }

    /// Fetch a single indexed file record by canonical ID.
    pub fn stat_file(&self, file_id: u64) -> NexusResult<Option<FileRef>> {
        self.store.get_file(FileId(file_id))
    }

    /// Safely rename a file inside `root_id` (no overwrite) and record an audit entry.
    pub fn rename_file(
        &mut self,
        root_id: &str,
        from_rel: &str,
        to_rel: &str,
    ) -> NexusResult<FileOpDto> {
        let root_path = self.canonical_root_path(root_id)?;
        let rec = safe_rename(&root_path, from_rel, to_rel)?;
        self.record_file_op("rename", &rec.from_rel, &rec.to_rel, rec.size_bytes)
    }

    /// Safely copy a file inside `root_id` (no overwrite) and record an audit entry.
    pub fn copy_file(
        &mut self,
        root_id: &str,
        from_rel: &str,
        to_rel: &str,
    ) -> NexusResult<FileOpDto> {
        let root_path = self.canonical_root_path(root_id)?;
        let rec = safe_copy(&root_path, from_rel, to_rel)?;
        self.record_file_op("copy", &rec.from_rel, &rec.to_rel, rec.size_bytes)
    }

    /// Summarize indexed folders with cover thumbnails, item counts, sizes, and sort order (`Subphase 7.2.1`).
    pub fn list_folder_summaries(
        &self,
        root_ids: &[String],
        media_only: bool,
        sort: &str,
    ) -> NexusResult<Vec<FolderSummaryDto>> {
        const MAX_SCAN: usize = 10_000;
        const MEDIA_EXTS: &[&str] = &[
            "png", "jpg", "jpeg", "webp", "gif", "bmp", "heic", "tiff", "mp4", "mkv", "mov",
            "webm", "avi", "m4v",
        ];
        const IMAGE_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "heic", "tiff"];

        let roots = self.store.list_roots()?;
        let root_labels: HashMap<String, String> =
            roots.into_iter().map(|r| (r.id.0, r.label)).collect();
        let allow_set: std::collections::HashSet<&str> =
            root_ids.iter().map(String::as_str).collect();
        let hidden = self.hidden_folder_set();

        struct Acc {
            root_id: String,
            rel_path: String,
            name: String,
            item_count: usize,
            total_bytes: u64,
            latest_mtime_ms: i64,
            best_media: Option<(i64, u64)>,
            best_any: Option<(i64, u64)>,
            recent_ids: Vec<(bool, i64, u64)>,
        }

        let mut map: HashMap<(String, String), Acc> = HashMap::new();
        let mut offset = 0usize;
        let mut scanned = 0usize;
        while scanned < MAX_SCAN {
            let page = self.store.browse_files(&BrowseFilter {
                limit: MAX_PAGE_LIMIT,
                offset,
                ..BrowseFilter::default()
            })?;
            if page.is_empty() {
                break;
            }
            let page_len = page.len();
            for file in page {
                scanned += 1;
                if !allow_set.is_empty() && !allow_set.contains(file.root_id.0.as_str()) {
                    continue;
                }
                let ext = file.ext.to_ascii_lowercase();
                let is_media = MEDIA_EXTS.contains(&ext.as_str());
                if media_only && !is_media {
                    continue;
                }
                let is_img = IMAGE_EXTS.contains(&ext.as_str());
                let normalized = file.rel_path.replace('\\', "/");
                let folder_rel = match normalized.rsplit_once('/') {
                    Some((parent, _)) => parent.to_owned(),
                    None => String::new(),
                };
                if nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                    &file.root_id.0,
                    &folder_rel,
                    &hidden,
                ) {
                    continue;
                }
                let key = (file.root_id.0.clone(), folder_rel.clone());
                let entry = map.entry(key).or_insert_with(|| {
                    let name = if folder_rel.is_empty() {
                        root_labels
                            .get(&file.root_id.0)
                            .cloned()
                            .unwrap_or_else(|| file.root_id.0.clone())
                    } else {
                        folder_rel
                            .rsplit_once('/')
                            .map(|(_, leaf)| leaf.to_owned())
                            .unwrap_or_else(|| folder_rel.clone())
                    };
                    Acc {
                        root_id: file.root_id.0.clone(),
                        rel_path: folder_rel,
                        name,
                        item_count: 0,
                        total_bytes: 0,
                        latest_mtime_ms: 0,
                        best_media: None,
                        best_any: None,
                        recent_ids: Vec::new(),
                    }
                });

                entry.item_count += 1;
                entry.total_bytes = entry.total_bytes.saturating_add(file.size_bytes);
                if file.mtime_ms > entry.latest_mtime_ms {
                    entry.latest_mtime_ms = file.mtime_ms;
                }
                if entry.best_any.is_none_or(|(mt, _)| file.mtime_ms >= mt) {
                    entry.best_any = Some((file.mtime_ms, file.id.0));
                }
                if is_media && entry.best_media.is_none_or(|(mt, _)| file.mtime_ms >= mt) {
                    entry.best_media = Some((file.mtime_ms, file.id.0));
                }
                entry
                    .recent_ids
                    .push((is_img || is_media, file.mtime_ms, file.id.0));
            }
            if page_len < MAX_PAGE_LIMIT {
                break;
            }
            offset += page_len;
        }

        let mut out: Vec<FolderSummaryDto> = map
            .into_values()
            .map(|mut a| {
                a.recent_ids.sort_by(|x, y| {
                    y.0.cmp(&x.0)
                        .then_with(|| y.1.cmp(&x.1))
                        .then_with(|| y.2.cmp(&x.2))
                });
                let preview_file_ids: Vec<u64> = a
                    .recent_ids
                    .into_iter()
                    .take(4)
                    .map(|(_, _, id)| id)
                    .collect();
                let cover_file_id = a.best_media.or(a.best_any).map(|(_, id)| id);
                FolderSummaryDto {
                    root_id: a.root_id,
                    rel_path: a.rel_path,
                    name: a.name,
                    item_count: a.item_count,
                    total_bytes: a.total_bytes,
                    cover_file_id,
                    preview_file_ids,
                    latest_mtime_ms: a.latest_mtime_ms,
                }
            })
            .collect();

        match sort.trim().to_ascii_lowercase().as_str() {
            "largest" | "size" => out.sort_by(|a, b| {
                b.total_bytes
                    .cmp(&a.total_bytes)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
            "name" | "alpha" => out.sort_by(|a, b| {
                a.name
                    .to_lowercase()
                    .cmp(&b.name.to_lowercase())
                    .then_with(|| a.rel_path.cmp(&b.rel_path))
            }),
            "count" | "items" => out.sort_by(|a, b| {
                b.item_count
                    .cmp(&a.item_count)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
            _ => out.sort_by(|a, b| {
                b.latest_mtime_ms
                    .cmp(&a.latest_mtime_ms)
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            }),
        }
        Ok(out)
    }

    /// Safely create a new folder inside `root_id` (root-contained, no overwrite, audited) (`Subphase 7.2.1`).
    pub fn create_folder(&mut self, root_id: &str, rel_path: &str) -> NexusResult<FileOpDto> {
        let trimmed = rel_path.trim().replace('\\', "/");
        if trimmed.is_empty() || trimmed == "." {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "folder name must not be empty",
                false,
            ));
        }
        let root_path = self.canonical_root_path(root_id)?;
        let target = resolve_within_root(&root_path, &trimmed)?;
        if target.exists() {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                format!("folder or file already exists: '{trimmed}'"),
                false,
            ));
        }
        std::fs::create_dir(&target).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("cannot create folder '{trimmed}': {e}"),
                false,
            )
        })?;
        self.record_file_op("create_folder", &trimmed, &trimmed, 0)
    }

    /// Safely move a file inside `root_id` (no overwrite) and record an audit entry.
    pub fn move_file(
        &mut self,
        root_id: &str,
        from_rel: &str,
        to_rel: &str,
    ) -> NexusResult<FileOpDto> {
        let root_path = self.canonical_root_path(root_id)?;
        let rec = safe_move(&root_path, from_rel, to_rel)?;
        self.record_file_op("move", &rec.from_rel, &rec.to_rel, rec.size_bytes)
    }

    /// Register or signal cancellation for an operation ID (cooperative cancellation).
    pub fn cancel_op(&mut self, op_id: &str) -> bool {
        let token = self
            .cancel_tokens
            .entry(op_id.to_owned())
            .or_default()
            .clone();
        token.cancel();
        let _ = self.scheduler.cancel(op_id, None);
        true
    }

    /// Snapshot current job scheduler records.
    pub fn list_jobs(&self) -> Vec<JobStatus> {
        self.scheduler.snapshot()
    }

    /// Return job scheduler diagnostics summary.
    pub fn diagnostics(&self) -> DiagnosticsDto {
        DiagnosticsDto::from(self.scheduler.diagnostics())
    }

    /// Build the combined `(root_id, folder_rel)` set of user-hidden folders, `.nomedia` dirs,
    /// and currently-locked folders not unlocked in this session (`Subphase 11.2.1` + `15.2.1`).
    pub(crate) fn hidden_folder_set(&self) -> std::collections::HashSet<(String, String)> {
        let mut set = std::collections::HashSet::new();
        if let Ok(rows) = self.store.list_hidden_folders() {
            for r in rows {
                set.insert((r.root_id, r.rel_path));
            }
        }
        if let Ok(nomedia) = self.store.list_nomedia_folders() {
            for pair in nomedia {
                set.insert(pair);
            }
        }
        if let Ok(locked) = self.store.list_locked_folders() {
            for r in locked {
                let key = (r.root_id, r.rel_path);
                if !self.unlocked_folders.contains(&key) {
                    set.insert(key);
                }
            }
        }
        set
    }

    /// Build the `(root_id, folder_rel)` set strictly for currently-locked folders
    /// not yet unlocked in this session (`Subphase 15.2.1`).
    pub(crate) fn locked_folder_set(&self) -> std::collections::HashSet<(String, String)> {
        let mut set = std::collections::HashSet::new();
        if let Ok(locked) = self.store.list_locked_folders() {
            for r in locked {
                let key = (r.root_id, r.rel_path);
                if !self.unlocked_folders.contains(&key) {
                    set.insert(key);
                }
            }
        }
        set
    }

    /// Lock a folder behind a salted Argon2id PIN without moving or altering originals (`Subphase 15.2.1`).
    pub fn lock_folder(
        &mut self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
    ) -> NexusResult<LockedFolderDto> {
        let _ = self.get_root(root_id)?;
        let now = now_ms();
        let rec = self.store.lock_folder(root_id, rel_path, pin, now)?;
        self.unlocked_folders
            .remove(&(rec.root_id.clone(), rec.rel_path.clone()));
        let _ = self.store.append_audit(
            "user",
            "folder_lock",
            Some(root_id),
            "ok",
            Some(&serde_json::json!({ "rel_path": rec.rel_path }).to_string()),
            now,
        );
        Ok(LockedFolderDto {
            root_id: rec.root_id,
            rel_path: rec.rel_path,
            is_unlocked: false,
            created_at_ms: rec.created_at_ms,
        })
    }

    /// Verify a PIN and unlock a locked folder for the current in-memory session (`Subphase 15.2.1`).
    pub fn unlock_folder_session(
        &mut self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
    ) -> NexusResult<bool> {
        let clean_rel = nexus_storage::hidden_folders::normalize_folder_rel_path(rel_path)?;
        let ok = self
            .store
            .verify_locked_folder_pin(root_id, &clean_rel, pin)?;
        if ok {
            self.unlocked_folders
                .insert((root_id.trim().to_owned(), clean_rel.clone()));
        }
        let _ = self.store.append_audit(
            "user",
            if ok {
                "folder_unlock"
            } else {
                "folder_unlock_denied"
            },
            Some(root_id),
            if ok { "ok" } else { "denied" },
            Some(&serde_json::json!({ "rel_path": clean_rel }).to_string()),
            now_ms(),
        );
        Ok(ok)
    }

    /// Relock a session-unlocked folder immediately (`Subphase 15.2.1`).
    pub fn relock_folder(&mut self, root_id: &str, rel_path: &str) -> NexusResult<bool> {
        let clean_rel = nexus_storage::hidden_folders::normalize_folder_rel_path(rel_path)?;
        let removed = self
            .unlocked_folders
            .remove(&(root_id.trim().to_owned(), clean_rel.clone()));
        if removed {
            let _ = self.store.append_audit(
                "user",
                "folder_relock",
                Some(root_id),
                "ok",
                Some(&serde_json::json!({ "rel_path": clean_rel }).to_string()),
                now_ms(),
            );
        }
        Ok(removed)
    }

    /// Permanently remove a folder lock after verifying its PIN (`Subphase 15.2.1`).
    pub fn remove_folder_lock(
        &mut self,
        root_id: &str,
        rel_path: &str,
        pin: &str,
    ) -> NexusResult<bool> {
        let clean_rel = nexus_storage::hidden_folders::normalize_folder_rel_path(rel_path)?;
        let removed = self.store.remove_folder_lock(root_id, &clean_rel, pin)?;
        if removed {
            self.unlocked_folders
                .remove(&(root_id.trim().to_owned(), clean_rel.clone()));
            let _ = self.store.append_audit(
                "user",
                "folder_lock_remove",
                Some(root_id),
                "ok",
                Some(&serde_json::json!({ "rel_path": clean_rel }).to_string()),
                now_ms(),
            );
        }
        Ok(removed)
    }

    /// List all PIN-locked folders and their current session unlock state (`Subphase 15.2.1`).
    pub fn list_locked_folders(&self) -> NexusResult<Vec<LockedFolderDto>> {
        let mut out = Vec::new();
        for r in self.store.list_locked_folders()? {
            let is_unlocked = self
                .unlocked_folders
                .contains(&(r.root_id.clone(), r.rel_path.clone()));
            out.push(LockedFolderDto {
                root_id: r.root_id,
                rel_path: r.rel_path,
                is_unlocked,
                created_at_ms: r.created_at_ms,
            });
        }
        Ok(out)
    }

    /// Hide a folder from Gallery & Folders views without moving or altering originals (`Subphase 11.2.1`).
    pub fn hide_folder(&mut self, root_id: &str, rel_path: &str) -> NexusResult<HiddenFolderDto> {
        let _ = self.get_root(root_id)?;
        let now = now_ms();
        let rec = self
            .store
            .hide_folder(root_id, rel_path, "user_hidden", now)?;
        let _ = self.store.append_audit(
            "user",
            "folder_hide",
            Some(root_id),
            "ok",
            Some(&serde_json::json!({ "rel_path": rec.rel_path }).to_string()),
            now,
        );
        Ok(HiddenFolderDto {
            root_id: rec.root_id,
            rel_path: rec.rel_path,
            reason: rec.reason,
            created_at_ms: rec.created_at_ms,
        })
    }

    /// Unhide a previously user-hidden folder (`Subphase 11.2.1`).
    pub fn unhide_folder(&mut self, root_id: &str, rel_path: &str) -> NexusResult<bool> {
        let removed = self.store.unhide_folder(root_id, rel_path)?;
        if removed {
            let _ = self.store.append_audit(
                "user",
                "folder_unhide",
                Some(root_id),
                "ok",
                Some(&serde_json::json!({ "rel_path": rel_path }).to_string()),
                now_ms(),
            );
        }
        Ok(removed)
    }

    /// List all user-hidden and `.nomedia`-detected folders (`Subphase 11.2.1`).
    pub fn list_hidden_folders(&self) -> NexusResult<Vec<HiddenFolderDto>> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for r in self.store.list_hidden_folders()? {
            seen.insert((r.root_id.clone(), r.rel_path.clone()));
            out.push(HiddenFolderDto {
                root_id: r.root_id,
                rel_path: r.rel_path,
                reason: r.reason,
                created_at_ms: r.created_at_ms,
            });
        }
        for (root_id, rel_path) in self.store.list_nomedia_folders()? {
            if seen.insert((root_id.clone(), rel_path.clone())) {
                out.push(HiddenFolderDto {
                    root_id,
                    rel_path,
                    reason: "nomedia".to_owned(),
                    created_at_ms: 0,
                });
            }
        }
        Ok(out)
    }

    /// Return recent append-only audit log entries.
    pub fn list_audit_log(&self, limit: usize) -> NexusResult<Vec<AuditDto>> {
        Ok(self
            .store
            .recent_audit(limit.clamp(1, MAX_PAGE_LIMIT))?
            .into_iter()
            .map(|a| AuditDto {
                id: a.id,
                actor: a.actor,
                action: a.action,
                target: a.target,
                outcome: a.outcome,
                meta_json: a.meta_json,
                created_at_ms: a.created_at_ms,
            })
            .collect())
    }

    fn get_root(&self, root_id: &str) -> NexusResult<StorageRootRecord> {
        self.store
            .list_roots()?
            .into_iter()
            .find(|r| r.id.0 == root_id)
            .ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::NotFound,
                    format!("storage root not registered: '{root_id}'"),
                    false,
                )
            })
    }

    pub(crate) fn canonical_root_path(&self, root_id: &str) -> NexusResult<PathBuf> {
        let root = self.get_root(root_id)?;
        std::fs::canonicalize(&root.canonical_uri).map_err(|e| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("storage root unavailable: {e}"),
                true,
            )
        })
    }

    fn record_file_op(
        &mut self,
        kind: &str,
        from_rel: &str,
        to_rel: &str,
        size_bytes: u64,
    ) -> NexusResult<FileOpDto> {
        self.store.append_audit(
            "user",
            kind,
            Some(to_rel),
            "ok",
            Some(&format!(
                "{{\"from\":\"{}\",\"to\":\"{}\",\"size_bytes\":{}}}",
                escape_json_str(from_rel),
                escape_json_str(to_rel),
                size_bytes
            )),
            now_ms(),
        )?;
        Ok(FileOpDto {
            kind: kind.to_owned(),
            from_rel: from_rel.to_owned(),
            to_rel: to_rel.to_owned(),
            size_bytes,
        })
    }

    fn alloc_job_id(&mut self, prefix: &str) -> String {
        let id = format!("{prefix}-{}", self.next_job_seq);
        self.next_job_seq += 1;
        id
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

fn escape_json_str(s: &str) -> String {
    serde_json::to_string(s)
        .map(|q| q.trim_matches('"').to_owned())
        .unwrap_or_default()
}
