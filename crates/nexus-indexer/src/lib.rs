//! NEXUS Layer 2 module `indexer` — incremental discovery, live watching, SQLite & outbox reconciliation.

pub mod watcher;

pub use watcher::{
    DEFAULT_WATCH_QUEUE_CAP, RootWatcher, WatchBatch, WatchHealth, process_notify_result,
};

use nexus_domain::Availability;
use nexus_events::{DomainEvent, EventBus};
use nexus_filesystem::{DiscoveredEntry, DiscoveryOptions, discover_root};
use nexus_kernel::{CancelToken, FileId, NexusErrorCode, NexusResult, RootId};
use nexus_metadata::{ExtractedMetadata, extract_basic_metadata};
use nexus_storage::NexusStore;
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "indexer";

/// Architectural DAG layer (2 = filesystem/metadata/indexing).
pub const MODULE_LAYER: u8 = 2;

/// Summary produced by a single [`index_storage_root`] reconciliation pass.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IndexReport {
    /// Files newly inserted or updated (with outbox `upsert`).
    pub indexed: usize,
    /// Unambiguous 1-to-1 renamed/moved files reconciled in place preserving `file_id`.
    pub renamed: usize,
    /// Unchanged files skipped without re-hashing or outbox churn.
    pub unchanged: usize,
    /// Previously indexed files soft-deleted because they disappeared from disk.
    pub removed: usize,
    /// Files skipped gracefully (symlinks, permission errors, cancellation during read).
    pub skipped: usize,
    /// True if stopped early by `CancelToken` (no stale deletions performed).
    pub cancelled: bool,
    /// True if discovery hit `max_entries` cap (no stale deletions performed).
    pub truncated: bool,
}

/// Configuration for an incremental indexing pass.
#[derive(Clone, Debug)]
pub struct IndexOptions {
    /// Discovery bounds & symlink settings.
    pub discovery: DiscoveryOptions,
    /// Whether to compute streaming SHA-256 content hashes for exact duplicates and rename tracking.
    pub compute_hashes: bool,
}

impl Default for IndexOptions {
    fn default() -> Self {
        Self {
            discovery: DiscoveryOptions::default(),
            compute_hashes: true,
        }
    }
}

/// Mark a root and all of its active indexed files as `Availability::OfflineDrive` without
/// purging SQLite metadata, Tantivy full-text entries, or cached thumbnails (`Subphase 4.3.1`).
pub fn mark_root_offline(store: &mut NexusStore, root_id: &RootId) -> NexusResult<usize> {
    if let Some(mut rec) = store.list_roots()?.into_iter().find(|r| r.id == *root_id) {
        rec.availability = Availability::OfflineDrive;
        store.upsert_root(&rec)?;
    }
    store.set_root_files_availability(root_id, Availability::OfflineDrive)
}

/// Run an incremental, location-preserving reconciliation pass for `root_path`.
///
/// Never mutates user files and never marks unseen files deleted on partial (`cancelled`/`truncated`) scans.
/// On complete scans with `compute_hashes = true`, unambiguous 1-to-1 `(sha256, size_bytes)` pairs
/// between disappearing paths and newly appearing paths are reconciled in place via `relocate_file`,
/// preserving canonical `file_id` (along with attached tags, collections, and graph edges).
#[allow(clippy::too_many_arguments)]
pub fn index_storage_root(
    store: &mut NexusStore,
    root_id: &RootId,
    label: &str,
    root_path: &Path,
    options: &IndexOptions,
    cancel: &CancelToken,
    now_ms: i64,
    bus: Option<&dyn EventBus>,
) -> NexusResult<IndexReport> {
    // Preserve existing root metadata (volume_uuid, sync_enabled, created_at_ms) on re-index (BUG-008).
    let existing_root = store.list_roots()?.into_iter().find(|r| r.id == *root_id);
    store.upsert_root(&StorageRootRecord {
        id: root_id.clone(),
        label: label.to_string(),
        canonical_uri: root_path.to_string_lossy().into_owned(),
        volume_uuid: existing_root.as_ref().and_then(|r| r.volume_uuid.clone()),
        availability: Availability::Online,
        sync_enabled: existing_root.as_ref().is_some_and(|r| r.sync_enabled),
        created_at_ms: existing_root.map_or(now_ms, |r| r.created_at_ms),
    })?;
    let _ = store.set_root_files_availability(root_id, Availability::Online)?;

    let existing_list = store.list_active_files_for_root(root_id)?;
    let existing: HashMap<String, (FileId, u64, i64)> = existing_list
        .into_iter()
        .map(|(fid, rel, size, mtime)| (rel, (fid, size, mtime)))
        .collect();

    let disc = discover_root(root_path, &options.discovery, cancel)?;
    let mut report = IndexReport {
        skipped: disc.skipped.len(),
        cancelled: disc.cancelled,
        truncated: disc.truncated,
        ..IndexReport::default()
    };

    let mut seen_rel: HashSet<String> = HashSet::with_capacity(disc.entries.len());
    let mut pending_new: Vec<(DiscoveredEntry, ExtractedMetadata)> = Vec::new();

    for entry in disc.entries {
        if cancel.is_cancelled() {
            report.cancelled = true;
            break;
        }
        seen_rel.insert(entry.rel_path.clone());

        if let Some(&(_, old_size, old_mtime)) = existing.get(&entry.rel_path)
            && old_size == entry.size_bytes
            && old_mtime == entry.mtime_ms
        {
            report.unchanged += 1;
            continue;
        }

        let meta = match extract_basic_metadata(
            root_path,
            &entry.rel_path,
            &entry.ext,
            options.compute_hashes,
            cancel,
        ) {
            Ok(m) => m,
            Err(e) if e.code == NexusErrorCode::Cancelled => {
                report.cancelled = true;
                break;
            }
            Err(_) => {
                report.skipped += 1;
                continue;
            }
        };

        // Defer genuinely new paths on complete hashed scans so 1-to-1 renames preserve `file_id`.
        let is_new_path = !existing.contains_key(&entry.rel_path);
        if is_new_path && options.compute_hashes && !report.cancelled && !report.truncated {
            pending_new.push((entry, meta));
            continue;
        }

        upsert_entry(store, root_id, entry, meta, now_ms, bus)?;
        report.indexed += 1;
    }

    let can_reconcile_missing = !report.cancelled && !report.truncated;
    let mut matched_missing: HashSet<FileId> = HashSet::new();

    if can_reconcile_missing {
        // Build unambiguous (sha256, size_bytes) -> FileId map for missing files.
        let mut missing_by_key: HashMap<(Vec<u8>, u64), Option<FileId>> = HashMap::new();
        for (rel, (fid, size, _)) in &existing {
            if !seen_rel.contains(rel)
                && let Some(digest) = store.get_file_hash(*fid, "sha256")?
            {
                let key = (digest, *size);
                missing_by_key
                    .entry(key)
                    .and_modify(|slot| *slot = None)
                    .or_insert(Some(*fid));
            }
        }

        // Count occurrences among newly appearing files to ensure 1-to-1 ambiguity safety.
        let mut new_counts: HashMap<(Vec<u8>, u64), usize> = HashMap::new();
        for (entry, meta) in &pending_new {
            if let Some(digest) = &meta.sha256 {
                *new_counts
                    .entry((digest.to_vec(), entry.size_bytes))
                    .or_insert(0) += 1;
            }
        }

        for (entry, meta) in pending_new {
            let mut relocated = false;
            if let Some(digest) = &meta.sha256 {
                let key = (digest.to_vec(), entry.size_bytes);
                if new_counts.get(&key) == Some(&1)
                    && let Some(Some(old_fid)) = missing_by_key.get(&key)
                    && let Some(generation) = store.relocate_file(
                        *old_fid,
                        &entry.rel_path,
                        &entry.display_name,
                        &entry.ext,
                        &meta.mime,
                        entry.size_bytes,
                        entry.mtime_ms,
                        now_ms,
                    )?
                {
                    store.upsert_file_hash(*old_fid, "sha256", digest, now_ms)?;
                    matched_missing.insert(*old_fid);
                    report.renamed += 1;
                    relocated = true;
                    if let Some(b) = bus {
                        b.publish(DomainEvent::FileIndexed {
                            file_id: *old_fid,
                            generation,
                        });
                    }
                }
            }
            if !relocated {
                upsert_entry(store, root_id, entry, meta, now_ms, bus)?;
                report.indexed += 1;
            }
        }

        for (rel, (file_id, _, _)) in existing {
            if !seen_rel.contains(&rel)
                && !matched_missing.contains(&file_id)
                && store.mark_file_deleted(file_id, now_ms)?
            {
                report.removed += 1;
                if let Some(b) = bus {
                    b.publish(DomainEvent::FileRemoved { file_id });
                }
            }
        }
    } else {
        for (entry, meta) in pending_new {
            upsert_entry(store, root_id, entry, meta, now_ms, bus)?;
            report.indexed += 1;
        }
    }

    Ok(report)
}

fn upsert_entry(
    store: &mut NexusStore,
    root_id: &RootId,
    entry: DiscoveredEntry,
    meta: ExtractedMetadata,
    now_ms: i64,
    bus: Option<&dyn EventBus>,
) -> NexusResult<()> {
    let (file_id, generation) = store.upsert_file(
        &UpsertFileInput {
            root_id: root_id.clone(),
            rel_path: entry.rel_path,
            display_name: entry.display_name,
            ext: entry.ext,
            mime: meta.mime,
            size_bytes: entry.size_bytes,
            mtime_ms: entry.mtime_ms,
            ctime_ms: None,
            availability: Availability::Online,
        },
        now_ms,
    )?;
    if let Some(hash) = meta.sha256 {
        store.upsert_file_hash(file_id, "sha256", &hash, now_ms)?;
    }
    if let Some(b) = bus {
        b.publish(DomainEvent::FileIndexed {
            file_id,
            generation,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "indexer");
        assert_eq!(MODULE_LAYER, 2);
    }
}
