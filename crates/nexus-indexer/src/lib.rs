//! NEXUS Layer 2 module `indexer` — incremental discovery, live watching, SQLite & outbox reconciliation.

pub mod watcher;

pub use watcher::{
    DEFAULT_WATCH_QUEUE_CAP, RootWatcher, WatchBatch, WatchHealth, process_notify_result,
};

use nexus_domain::Availability;
use nexus_events::{DomainEvent, EventBus};
use nexus_filesystem::{DiscoveryOptions, discover_root};
use nexus_kernel::{CancelToken, NexusErrorCode, NexusResult, RootId};
use nexus_metadata::extract_basic_metadata;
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
    /// Whether to compute streaming SHA-256 content hashes for exact duplicates.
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

/// Run an incremental, location-preserving reconciliation pass for `root_path`.
///
/// Never mutates user files and never marks unseen files deleted on partial (`cancelled`/`truncated`) scans.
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

    let existing_list = store.list_active_files_for_root(root_id)?;
    let existing: HashMap<String, (nexus_kernel::FileId, u64, i64)> = existing_list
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
        report.indexed += 1;
        if let Some(b) = bus {
            b.publish(DomainEvent::FileIndexed {
                file_id,
                generation,
            });
        }
    }

    // Only reconcile missing/deleted files after a complete, uncancelled scan.
    if !report.cancelled && !report.truncated {
        for (rel, (file_id, _, _)) in existing {
            if !seen_rel.contains(&rel) && store.mark_file_deleted(file_id, now_ms)? {
                report.removed += 1;
                if let Some(b) = bus {
                    b.publish(DomainEvent::FileRemoved { file_id });
                }
            }
        }
    }

    Ok(report)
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
