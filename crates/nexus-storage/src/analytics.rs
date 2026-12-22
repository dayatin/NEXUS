//! Read-only storage analytics and non-destructive cleanup recommendations (`FR-STG-01`).

use crate::{NexusStore, map_sqlite_err};
use nexus_domain::{Availability, FileRef};
use nexus_kernel::{FileId, NexusResult, RootId};
use rusqlite::params;

/// Aggregate storage usage for a single configured storage root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootUsage {
    /// Storage root ID.
    pub root_id: RootId,
    /// Number of active (non-deleted) files under this root.
    pub file_count: u64,
    /// Total bytes across active files under this root.
    pub total_bytes: u64,
}

/// Aggregate storage usage grouped by lowercase file extension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtensionUsage {
    /// Lowercase extension (empty string for extensionless files).
    pub ext: String,
    /// Number of active files sharing this extension.
    pub file_count: u64,
    /// Total bytes across active files sharing this extension.
    pub total_bytes: u64,
}

/// Snapshot summary powering NEXUS Storage Intelligence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageSummary {
    /// Total active (non-deleted) indexed files.
    pub total_active_files: u64,
    /// Total bytes across active indexed files.
    pub total_bytes: u64,
    /// Count of active entries whose drive/file is offline or missing.
    pub offline_or_missing_files: u64,
    /// Estimated bytes reclaimable if keeping one copy per exact duplicate group.
    pub reclaimable_duplicate_bytes: u64,
    /// Per-root usage sorted by bytes descending.
    pub by_root: Vec<RootUsage>,
    /// Per-extension usage sorted by bytes descending.
    pub by_extension: Vec<ExtensionUsage>,
}

/// Category of a non-destructive cleanup recommendation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupKind {
    /// Exact duplicate copies (always keeping at least one original!).
    DuplicateCopy,
    /// Unusually large files exceeding configured threshold.
    LargeFile,
    /// Old files untouched past configured cutoff timestamp.
    StaleFile,
    /// Index entries pointing to missing/offline files.
    MissingEntry,
}

/// Approval-gated cleanup recommendation (always read-only / `dry_run = true`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanupRecommendation {
    /// Recommendation category.
    pub kind: CleanupKind,
    /// Candidate file IDs (never auto-deleted or moved by analytics).
    pub file_ids: Vec<FileId>,
    /// Estimated bytes reclaimable if user approves cleanup (`0` for missing entries).
    pub estimated_reclaim_bytes: u64,
    /// Honest explanation shown to the user before any confirmation.
    pub reason: String,
    /// Mandatory approval invariant (`true`).
    pub requires_approval: bool,
    /// Mandatory dry-run invariant (`true` until user explicitly approves execution).
    pub dry_run: bool,
}

fn db_to_avail(s: &str) -> Availability {
    match s {
        "online" => Availability::Online,
        "offline" => Availability::OfflineDrive,
        "missing" => Availability::Missing,
        "revoked" => Availability::Revoked,
        _ => Availability::Missing,
    }
}

impl NexusStore {
    /// Compute read-only storage breakdown across roots, extensions, availability & duplicates.
    pub fn storage_summary(&self, hash_algo: &str) -> NexusResult<StorageSummary> {
        let (total_active_files, total_bytes, offline_or_missing_files): (u64, u64, u64) = self
            .conn
            .query_row(
                "SELECT
                    COUNT(*),
                    COALESCE(SUM(size_bytes), 0),
                    COALESCE(SUM(CASE WHEN availability IN ('offline','missing') THEN 1 ELSE 0 END), 0)
                 FROM files WHERE is_deleted = 0",
                [],
                |r| Ok((r.get::<_, i64>(0)? as u64, r.get::<_, i64>(1)? as u64, r.get::<_, i64>(2)? as u64)),
            )
            .map_err(map_sqlite_err)?;

        let mut root_stmt = self
            .conn
            .prepare(
                "SELECT root_id, COUNT(*), COALESCE(SUM(size_bytes), 0)
                 FROM files WHERE is_deleted = 0
                 GROUP BY root_id
                 ORDER BY SUM(size_bytes) DESC, root_id ASC",
            )
            .map_err(map_sqlite_err)?;
        let by_root = root_stmt
            .query_map([], |r| {
                Ok(RootUsage {
                    root_id: RootId(r.get(0)?),
                    file_count: r.get::<_, i64>(1)? as u64,
                    total_bytes: r.get::<_, i64>(2)? as u64,
                })
            })
            .map_err(map_sqlite_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(map_sqlite_err)?;

        let mut ext_stmt = self
            .conn
            .prepare(
                "SELECT ext, COUNT(*), COALESCE(SUM(size_bytes), 0)
                 FROM files WHERE is_deleted = 0
                 GROUP BY ext
                 ORDER BY SUM(size_bytes) DESC, ext ASC",
            )
            .map_err(map_sqlite_err)?;
        let by_extension = ext_stmt
            .query_map([], |r| {
                Ok(ExtensionUsage {
                    ext: r.get(0)?,
                    file_count: r.get::<_, i64>(1)? as u64,
                    total_bytes: r.get::<_, i64>(2)? as u64,
                })
            })
            .map_err(map_sqlite_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(map_sqlite_err)?;

        let reclaimable_duplicate_bytes = self
            .duplicate_report(hash_algo)?
            .into_iter()
            .map(|g| g.reclaimable_bytes)
            .sum();

        Ok(StorageSummary {
            total_active_files,
            total_bytes,
            offline_or_missing_files,
            reclaimable_duplicate_bytes,
            by_root,
            by_extension,
        })
    }

    /// Return largest active files meeting `min_bytes`.
    pub fn large_files(&self, min_bytes: u64, limit: usize) -> NexusResult<Vec<FileRef>> {
        let min_i64 = i64::try_from(min_bytes).unwrap_or(i64::MAX);
        let lim = limit.clamp(1, 500) as i64;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, root_id, rel_path, display_name, ext, mime, size_bytes, mtime_ms, availability
                 FROM files
                 WHERE is_deleted = 0 AND size_bytes >= ?1
                 ORDER BY size_bytes DESC, id ASC
                 LIMIT ?2",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![min_i64, lim], map_file_row)
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Return active files untouched since before `older_than_ms`.
    pub fn stale_files(&self, older_than_ms: i64, limit: usize) -> NexusResult<Vec<FileRef>> {
        let lim = limit.clamp(1, 500) as i64;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, root_id, rel_path, display_name, ext, mime, size_bytes, mtime_ms, availability
                 FROM files
                 WHERE is_deleted = 0 AND mtime_ms < ?1
                 ORDER BY mtime_ms ASC, id ASC
                 LIMIT ?2",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![older_than_ms, lim], map_file_row)
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Generate strictly non-destructive, approval-required cleanup recommendations (`dry_run = true`).
    pub fn cleanup_recommendations(
        &self,
        hash_algo: &str,
        min_large_bytes: u64,
        stale_before_ms: i64,
        limit: usize,
    ) -> NexusResult<Vec<CleanupRecommendation>> {
        let lim = limit.clamp(1, 200);
        let mut recs = Vec::new();

        for group in self.duplicate_report(hash_algo)?.into_iter().take(lim) {
            if group.files.len() > 1 {
                // Keep first file as reference copy; suggest remaining IDs for user review only.
                let dup_ids: Vec<FileId> = group.files.iter().skip(1).map(|f| f.id).collect();
                recs.push(CleanupRecommendation {
                    kind: CleanupKind::DuplicateCopy,
                    file_ids: dup_ids,
                    estimated_reclaim_bytes: group.reclaimable_bytes,
                    reason: format!(
                        "Exact {hash_algo} duplicate group of {} files (keeps 1 copy untouched).",
                        group.files.len()
                    ),
                    requires_approval: true,
                    dry_run: true,
                });
            }
        }

        let large = self.large_files(min_large_bytes, lim)?;
        if !large.is_empty() {
            let bytes: u64 = large.iter().map(|f| f.size_bytes).sum();
            recs.push(CleanupRecommendation {
                kind: CleanupKind::LargeFile,
                file_ids: large.into_iter().map(|f| f.id).collect(),
                estimated_reclaim_bytes: bytes,
                reason: format!("Files at or above {min_large_bytes} bytes."),
                requires_approval: true,
                dry_run: true,
            });
        }

        let stale = self.stale_files(stale_before_ms, lim)?;
        if !stale.is_empty() {
            let bytes: u64 = stale.iter().map(|f| f.size_bytes).sum();
            recs.push(CleanupRecommendation {
                kind: CleanupKind::StaleFile,
                file_ids: stale.into_iter().map(|f| f.id).collect(),
                estimated_reclaim_bytes: bytes,
                reason: format!("Files last modified before {stale_before_ms} ms."),
                requires_approval: true,
                dry_run: true,
            });
        }

        let mut miss_stmt = self
            .conn
            .prepare(
                "SELECT id FROM files
                 WHERE is_deleted = 0 AND availability = 'missing'
                 ORDER BY id ASC LIMIT ?1",
            )
            .map_err(map_sqlite_err)?;
        let missing_ids: Vec<FileId> = miss_stmt
            .query_map(params![lim as i64], |r| {
                Ok(FileId(r.get::<_, i64>(0)? as u64))
            })
            .map_err(map_sqlite_err)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(map_sqlite_err)?;
        if !missing_ids.is_empty() {
            recs.push(CleanupRecommendation {
                kind: CleanupKind::MissingEntry,
                file_ids: missing_ids,
                estimated_reclaim_bytes: 0,
                reason: "Indexed entries whose source files are currently missing.".into(),
                requires_approval: true,
                dry_run: true,
            });
        }

        Ok(recs)
    }
}

fn map_file_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<FileRef> {
    let avail: String = r.get(8)?;
    Ok(FileRef {
        id: FileId(r.get::<_, i64>(0)? as u64),
        root_id: RootId(r.get(1)?),
        rel_path: r.get(2)?,
        display_name: r.get(3)?,
        ext: r.get(4)?,
        mime: r.get(5)?,
        size_bytes: r.get::<_, i64>(6)? as u64,
        mtime_ms: r.get(7)?,
        content_hash: None,
        availability: db_to_avail(&avail),
        tags: Vec::new(),
    })
}
