//! Typed canonical storage records and transactional repository methods.

use crate::{NexusStore, map_sqlite_err};
use nexus_domain::{Availability, FileRef};
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use rusqlite::{OptionalExtension, params};
use unicode_normalization::UnicodeNormalization;

/// Canonical metadata for a configured storage root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StorageRootRecord {
    /// Stable root identifier.
    pub id: RootId,
    /// Human-readable label.
    pub label: String,
    /// OS path, SAF URI, or bookmark token.
    pub canonical_uri: String,
    /// Optional removable volume identifier.
    pub volume_uuid: Option<String>,
    /// Current availability state.
    pub availability: Availability,
    /// Whether selective sync is enabled.
    pub sync_enabled: bool,
    /// Creation timestamp (Unix ms).
    pub created_at_ms: i64,
}

/// Input payload for upserting an indexed file record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UpsertFileInput {
    /// Owning storage root.
    pub root_id: RootId,
    /// Relative path anchored to root (original location preserved).
    pub rel_path: String,
    /// Display filename (raw Unicode).
    pub display_name: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// MIME type string.
    pub mime: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Last modification Unix timestamp in milliseconds.
    pub mtime_ms: i64,
    /// Optional creation Unix timestamp in milliseconds.
    pub ctime_ms: Option<i64>,
    /// Current file accessibility state.
    pub availability: Availability,
}

/// Pending outbox operation synchronizing Tantivy with canonical SQLite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutboxEntry {
    /// Monotonic outbox sequence number.
    pub seq: i64,
    /// Affected file ID.
    pub file_id: FileId,
    /// Operation kind (`upsert` or `delete`).
    pub op: String,
    /// File generation counter at enqueue time.
    pub generation: u64,
    /// Enqueue timestamp (Unix ms).
    pub enqueued_at_ms: i64,
}

/// Append-only audit log record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuditEntry {
    /// Row ID.
    pub id: i64,
    /// Actor (`user`, `system`, `workflow:<id>`, etc.).
    pub actor: String,
    /// Action name.
    pub action: String,
    /// Optional target path or resource ID.
    pub target: Option<String>,
    /// Outcome (`ok`, `denied`, `failed`, etc.).
    pub outcome: String,
    /// Optional JSON metadata.
    pub meta_json: Option<String>,
    /// Event timestamp (Unix ms).
    pub created_at_ms: i64,
}

/// Persistent default-OFF opt-in consent grant record (`consent_grants`, `DEBT-018`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsentGrantRecord {
    /// Unique grant identifier.
    pub id: String,
    /// Normalized lowercase provider identifier.
    pub provider: String,
    /// Scope string (`cloud_inference`, `cloud_embedding`, `cloud_ocr`, `cloud_transcription`).
    pub scope: String,
    /// Creation timestamp (Unix ms).
    pub granted_at_ms: i64,
    /// Revocation timestamp (`None` means active).
    pub revoked_at_ms: Option<i64>,
}

fn root_avail_to_db(a: Availability) -> &'static str {
    match a {
        Availability::Online => "online",
        Availability::OfflineDrive => "offline",
        Availability::Missing => "missing",
        Availability::Revoked => "revoked",
    }
}

fn file_avail_to_db(a: Availability) -> NexusResult<&'static str> {
    match a {
        Availability::Online => Ok("online"),
        Availability::OfflineDrive => Ok("offline"),
        Availability::Missing => Ok("missing"),
        Availability::Revoked => Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "file-level availability cannot be 'revoked' (set on storage root)",
            false,
        )),
    }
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

fn normalize_nfc(input: &str) -> String {
    input.nfc().collect()
}

impl NexusStore {
    /// Insert or update a storage root.
    pub fn upsert_root(&mut self, root: &StorageRootRecord) -> NexusResult<()> {
        self.conn
            .execute(
                "INSERT INTO storage_roots (
                    id, label, canonical_uri, volume_uuid, availability, sync_enabled, created_at_ms
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(id) DO UPDATE SET
                    label = excluded.label,
                    canonical_uri = excluded.canonical_uri,
                    volume_uuid = excluded.volume_uuid,
                    availability = excluded.availability,
                    sync_enabled = excluded.sync_enabled",
                params![
                    &root.id.0,
                    &root.label,
                    &root.canonical_uri,
                    &root.volume_uuid,
                    root_avail_to_db(root.availability),
                    i64::from(root.sync_enabled),
                    root.created_at_ms,
                ],
            )
            .map_err(map_sqlite_err)?;
        Ok(())
    }

    /// List all configured storage roots ordered by creation time.
    pub fn list_roots(&self) -> NexusResult<Vec<StorageRootRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, label, canonical_uri, volume_uuid, availability, sync_enabled, created_at_ms
                 FROM storage_roots ORDER BY created_at_ms ASC, id ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map([], |r| {
                let avail: String = r.get(4)?;
                let sync_i: i64 = r.get(5)?;
                Ok(StorageRootRecord {
                    id: RootId(r.get(0)?),
                    label: r.get(1)?,
                    canonical_uri: r.get(2)?,
                    volume_uuid: r.get(3)?,
                    availability: db_to_avail(&avail),
                    sync_enabled: sync_i != 0,
                    created_at_ms: r.get(6)?,
                })
            })
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Update a storage root's availability state.
    pub fn set_root_availability(
        &mut self,
        root_id: &RootId,
        availability: Availability,
    ) -> NexusResult<bool> {
        let updated = self
            .conn
            .execute(
                "UPDATE storage_roots SET availability = ?1 WHERE id = ?2",
                params![root_avail_to_db(availability), &root_id.0],
            )
            .map_err(map_sqlite_err)?;
        Ok(updated > 0)
    }

    /// Remove a storage root (cascades canonical metadata; never deletes user files).
    pub fn remove_root(&mut self, root_id: &RootId) -> NexusResult<bool> {
        let deleted = self
            .conn
            .execute(
                "DELETE FROM storage_roots WHERE id = ?1",
                params![&root_id.0],
            )
            .map_err(map_sqlite_err)?;
        Ok(deleted > 0)
    }

    /// Atomically upsert a file and enqueue a `search_outbox` `upsert` in the same transaction.
    pub fn upsert_file(
        &mut self,
        input: &UpsertFileInput,
        now_ms: i64,
    ) -> NexusResult<(FileId, u64)> {
        let avail_str = file_avail_to_db(input.availability)?;
        let nfc_name = normalize_nfc(&input.display_name);
        let size_i64 = i64::try_from(input.size_bytes).map_err(|_| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "size_bytes exceeds SQLite signed 64-bit range",
                false,
            )
        })?;

        let tx = self.conn.transaction().map_err(map_sqlite_err)?;
        tx.execute(
            "INSERT INTO files (
                root_id, rel_path, display_name, display_name_nfc, ext, mime,
                size_bytes, mtime_ms, ctime_ms, availability, generation, is_deleted
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, 0)
             ON CONFLICT(root_id, rel_path) DO UPDATE SET
                display_name = excluded.display_name,
                display_name_nfc = excluded.display_name_nfc,
                ext = excluded.ext,
                mime = excluded.mime,
                size_bytes = excluded.size_bytes,
                mtime_ms = excluded.mtime_ms,
                ctime_ms = excluded.ctime_ms,
                availability = excluded.availability,
                generation = files.generation + 1,
                is_deleted = 0",
            params![
                &input.root_id.0,
                &input.rel_path,
                &input.display_name,
                &nfc_name,
                &input.ext,
                &input.mime,
                size_i64,
                input.mtime_ms,
                input.ctime_ms,
                avail_str,
            ],
        )
        .map_err(map_sqlite_err)?;

        let (id, generation): (i64, i64) = tx
            .query_row(
                "SELECT id, generation FROM files WHERE root_id = ?1 AND rel_path = ?2",
                params![&input.root_id.0, &input.rel_path],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .map_err(map_sqlite_err)?;

        tx.execute(
            "INSERT INTO search_outbox (file_id, op, generation, enqueued_at_ms)
             VALUES (?1, 'upsert', ?2, ?3)",
            params![id, generation, now_ms],
        )
        .map_err(map_sqlite_err)?;

        tx.commit().map_err(map_sqlite_err)?;
        Ok((FileId(id as u64), generation as u64))
    }

    /// Fetch a non-deleted file reference by ID.
    pub fn get_file(&self, file_id: FileId) -> NexusResult<Option<FileRef>> {
        let row = self
            .conn
            .query_row(
                "SELECT id, root_id, rel_path, display_name, ext, mime, size_bytes, mtime_ms, availability
                 FROM files WHERE id = ?1 AND is_deleted = 0",
                params![file_id.0 as i64],
                |r| {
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
                },
            )
            .optional()
            .map_err(map_sqlite_err)?;
        Ok(row)
    }

    /// Soft-delete a file record and atomically enqueue a `search_outbox` `delete` entry.
    pub fn mark_file_deleted(&mut self, file_id: FileId, now_ms: i64) -> NexusResult<bool> {
        let tx = self.conn.transaction().map_err(map_sqlite_err)?;
        let updated = tx
            .execute(
                "UPDATE files SET is_deleted = 1, generation = generation + 1
                 WHERE id = ?1 AND is_deleted = 0",
                params![file_id.0 as i64],
            )
            .map_err(map_sqlite_err)?;
        if updated == 0 {
            return Ok(false);
        }
        let generation: i64 = tx
            .query_row(
                "SELECT generation FROM files WHERE id = ?1",
                params![file_id.0 as i64],
                |r| r.get(0),
            )
            .map_err(map_sqlite_err)?;
        tx.execute(
            "INSERT INTO search_outbox (file_id, op, generation, enqueued_at_ms)
             VALUES (?1, 'delete', ?2, ?3)",
            params![file_id.0 as i64, generation, now_ms],
        )
        .map_err(map_sqlite_err)?;
        tx.commit().map_err(map_sqlite_err)?;
        Ok(true)
    }

    /// Fetch pending unprocessed `search_outbox` entries in sequence order.
    pub fn pending_outbox(&self, limit: usize) -> NexusResult<Vec<OutboxEntry>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT seq, file_id, op, generation, enqueued_at_ms
                 FROM search_outbox WHERE processed_at_ms IS NULL
                 ORDER BY seq ASC LIMIT ?1",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(OutboxEntry {
                    seq: r.get(0)?,
                    file_id: FileId(r.get::<_, i64>(1)? as u64),
                    op: r.get(2)?,
                    generation: r.get::<_, i64>(3)? as u64,
                    enqueued_at_ms: r.get(4)?,
                })
            })
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Mark the specified outbox sequence IDs as processed.
    pub fn mark_outbox_processed(&mut self, seqs: &[i64], now_ms: i64) -> NexusResult<usize> {
        if seqs.is_empty() {
            return Ok(0);
        }
        let tx = self.conn.transaction().map_err(map_sqlite_err)?;
        let mut total = 0usize;
        {
            let mut stmt = tx
                .prepare_cached(
                    "UPDATE search_outbox SET processed_at_ms = ?1
                     WHERE seq = ?2 AND processed_at_ms IS NULL",
                )
                .map_err(map_sqlite_err)?;
            for seq in seqs {
                total += stmt.execute(params![now_ms, seq]).map_err(map_sqlite_err)?;
            }
        }
        tx.commit().map_err(map_sqlite_err)?;
        Ok(total)
    }

    /// Append an audit event record.
    pub fn append_audit(
        &mut self,
        actor: &str,
        action: &str,
        target: Option<&str>,
        outcome: &str,
        meta_json: Option<&str>,
        now_ms: i64,
    ) -> NexusResult<i64> {
        self.conn
            .execute(
                "INSERT INTO audit_log (actor, action, target, outcome, meta_json, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![actor, action, target, outcome, meta_json, now_ms],
            )
            .map_err(map_sqlite_err)?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Return the most recent audit entries (newest first).
    pub fn recent_audit(&self, limit: usize) -> NexusResult<Vec<AuditEntry>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, actor, action, target, outcome, meta_json, created_at_ms
                 FROM audit_log ORDER BY id DESC LIMIT ?1",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![limit as i64], |r| {
                Ok(AuditEntry {
                    id: r.get(0)?,
                    actor: r.get(1)?,
                    action: r.get(2)?,
                    target: r.get(3)?,
                    outcome: r.get(4)?,
                    meta_json: r.get(5)?,
                    created_at_ms: r.get(6)?,
                })
            })
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Return all canonical table names (excluding SQLite internal `sqlite_*` tables).
    pub fn table_names(&self) -> NexusResult<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT name FROM sqlite_master
                 WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
                 ORDER BY name ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt.query_map([], |r| r.get(0)).map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Return normalized NFC display name for a given file ID (used in `EC-01` checks).
    pub fn display_name_nfc(&self, file_id: FileId) -> NexusResult<Option<String>> {
        self.conn
            .query_row(
                "SELECT display_name_nfc FROM files WHERE id = ?1",
                params![file_id.0 as i64],
                |r| r.get(0),
            )
            .optional()
            .map_err(map_sqlite_err)
    }

    /// Update `availability` on all non-deleted files owned by `root_id` without purging metadata
    /// or enqueuing `search_outbox` deletes (cold-storage ghost index, `Subphase 4.3.1`).
    pub fn set_root_files_availability(
        &mut self,
        root_id: &RootId,
        availability: Availability,
    ) -> NexusResult<usize> {
        let count = self
            .conn
            .execute(
                "UPDATE files SET availability = ?1 WHERE root_id = ?2 AND is_deleted = 0",
                params![file_avail_to_db(availability)?, &root_id.0],
            )
            .map_err(map_sqlite_err)?;
        Ok(count)
    }

    /// List all non-deleted files for a storage root (used by `nexus-indexer` reconciliation).
    pub fn list_active_files_for_root(
        &self,
        root_id: &RootId,
    ) -> NexusResult<Vec<(FileId, String, u64, i64)>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, rel_path, size_bytes, mtime_ms FROM files
                 WHERE root_id = ?1 AND is_deleted = 0",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![&root_id.0], |r| {
                Ok((
                    FileId(r.get::<_, i64>(0)? as u64),
                    r.get::<_, String>(1)?,
                    r.get::<_, i64>(2)? as u64,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Fetch a stored content hash digest for `file_id` and `algo` (`blake3`, `sha256`, `phash`).
    pub fn get_file_hash(&self, file_id: FileId, algo: &str) -> NexusResult<Option<Vec<u8>>> {
        self.conn
            .query_row(
                "SELECT digest FROM file_hashes WHERE file_id = ?1 AND algo = ?2",
                params![file_id.0 as i64, algo],
                |r| r.get(0),
            )
            .optional()
            .map_err(map_sqlite_err)
    }

    /// Relocate an existing active file record in place to preserve `file_id`, tags, collections, and graph edges.
    ///
    /// Returns `Ok(Some(new_generation))` on success, or `Ok(None)` if `new_rel_path` is already
    /// occupied by another row in the same root (caller should fall back to upsert + delete).
    #[allow(clippy::too_many_arguments)]
    pub fn relocate_file(
        &mut self,
        file_id: FileId,
        new_rel_path: &str,
        new_display_name: &str,
        new_ext: &str,
        new_mime: &str,
        new_size_bytes: u64,
        new_mtime_ms: i64,
        now_ms: i64,
    ) -> NexusResult<Option<u64>> {
        let size_i64 = i64::try_from(new_size_bytes).map_err(|_| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "size_bytes exceeds SQLite signed 64-bit range",
                false,
            )
        })?;
        let nfc_name = normalize_nfc(new_display_name);

        let tx = self.conn.transaction().map_err(map_sqlite_err)?;
        let root_id: Option<String> = tx
            .query_row(
                "SELECT root_id FROM files WHERE id = ?1 AND is_deleted = 0",
                params![file_id.0 as i64],
                |r| r.get(0),
            )
            .optional()
            .map_err(map_sqlite_err)?;
        let Some(root_id) = root_id else {
            return Ok(None);
        };

        let conflict: Option<i64> = tx
            .query_row(
                "SELECT id FROM files WHERE root_id = ?1 AND rel_path = ?2 AND id != ?3",
                params![&root_id, new_rel_path, file_id.0 as i64],
                |r| r.get(0),
            )
            .optional()
            .map_err(map_sqlite_err)?;
        if conflict.is_some() {
            return Ok(None);
        }

        tx.execute(
            "UPDATE files SET
                rel_path = ?1,
                display_name = ?2,
                display_name_nfc = ?3,
                ext = ?4,
                mime = ?5,
                size_bytes = ?6,
                mtime_ms = ?7,
                availability = 'online',
                generation = generation + 1
             WHERE id = ?8 AND is_deleted = 0",
            params![
                new_rel_path,
                new_display_name,
                &nfc_name,
                new_ext,
                new_mime,
                size_i64,
                new_mtime_ms,
                file_id.0 as i64,
            ],
        )
        .map_err(map_sqlite_err)?;

        let generation: i64 = tx
            .query_row(
                "SELECT generation FROM files WHERE id = ?1",
                params![file_id.0 as i64],
                |r| r.get(0),
            )
            .map_err(map_sqlite_err)?;
        tx.execute(
            "INSERT INTO search_outbox (file_id, op, generation, enqueued_at_ms)
             VALUES (?1, 'upsert', ?2, ?3)",
            params![file_id.0 as i64, generation, now_ms],
        )
        .map_err(map_sqlite_err)?;
        tx.commit().map_err(map_sqlite_err)?;
        Ok(Some(generation as u64))
    }

    /// Store or update a content hash digest (`blake3`, `sha256`, or `phash`).
    pub fn upsert_file_hash(
        &mut self,
        file_id: FileId,
        algo: &str,
        digest: &[u8],
        now_ms: i64,
    ) -> NexusResult<()> {
        self.conn
            .execute(
                "INSERT INTO file_hashes (file_id, algo, digest, computed_at_ms)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(file_id, algo) DO UPDATE SET
                    digest = excluded.digest,
                    computed_at_ms = excluded.computed_at_ms",
                params![file_id.0 as i64, algo, digest, now_ms],
            )
            .map_err(map_sqlite_err)?;
        Ok(())
    }

    /// Persist an explicit active consent grant for `(provider, scope)` (`DEBT-018`).
    pub fn grant_consent(
        &mut self,
        id: &str,
        provider: &str,
        scope: &str,
        granted_at_ms: i64,
    ) -> NexusResult<ConsentGrantRecord> {
        let norm_provider = provider.trim().to_ascii_lowercase();
        let norm_scope = scope.trim().to_ascii_lowercase();
        if id.trim().is_empty() || norm_provider.is_empty() || norm_scope.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "consent id, provider, and scope must be non-empty",
                false,
            ));
        }
        self.conn
            .execute(
                "INSERT INTO consent_grants (id, provider, scope, granted_at_ms, revoked_at_ms)
                 VALUES (?1, ?2, ?3, ?4, NULL)
                 ON CONFLICT(id) DO UPDATE SET
                    provider = excluded.provider,
                    scope = excluded.scope,
                    granted_at_ms = excluded.granted_at_ms,
                    revoked_at_ms = NULL",
                params![id.trim(), &norm_provider, &norm_scope, granted_at_ms],
            )
            .map_err(map_sqlite_err)?;
        Ok(ConsentGrantRecord {
            id: id.trim().to_owned(),
            provider: norm_provider,
            scope: norm_scope,
            granted_at_ms,
            revoked_at_ms: None,
        })
    }

    /// Revoke all active consent grants matching `(provider, scope)` (`DEBT-018`).
    pub fn revoke_consent(
        &mut self,
        provider: &str,
        scope: &str,
        revoked_at_ms: i64,
    ) -> NexusResult<usize> {
        let norm_provider = provider.trim().to_ascii_lowercase();
        let norm_scope = scope.trim().to_ascii_lowercase();
        let updated = self
            .conn
            .execute(
                "UPDATE consent_grants SET revoked_at_ms = ?1
                 WHERE provider = ?2 AND scope = ?3 AND revoked_at_ms IS NULL",
                params![revoked_at_ms, &norm_provider, &norm_scope],
            )
            .map_err(map_sqlite_err)?;
        Ok(updated)
    }

    /// Return `true` only when a non-revoked grant exists in SQLite for `(provider, scope)`.
    pub fn is_consent_granted(&self, provider: &str, scope: &str) -> NexusResult<bool> {
        let norm_provider = provider.trim().to_ascii_lowercase();
        let norm_scope = scope.trim().to_ascii_lowercase();
        let found: Option<i64> = self
            .conn
            .query_row(
                "SELECT 1 FROM consent_grants
                 WHERE provider = ?1 AND scope = ?2 AND revoked_at_ms IS NULL
                 LIMIT 1",
                params![&norm_provider, &norm_scope],
                |r| r.get(0),
            )
            .optional()
            .map_err(map_sqlite_err)?;
        Ok(found.is_some())
    }

    /// List persisted consent grants ordered newest first.
    pub fn list_consent_grants(&self) -> NexusResult<Vec<ConsentGrantRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, provider, scope, granted_at_ms, revoked_at_ms
                 FROM consent_grants ORDER BY granted_at_ms DESC, id ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(ConsentGrantRecord {
                    id: r.get(0)?,
                    provider: r.get(1)?,
                    scope: r.get(2)?,
                    granted_at_ms: r.get(3)?,
                    revoked_at_ms: r.get(4)?,
                })
            })
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Return groups of active `file_id`s sharing an identical content hash (`FR-FM-05`).
    pub fn find_duplicate_hashes(&self, algo: &str) -> NexusResult<Vec<Vec<FileId>>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT h.digest, h.file_id
                 FROM file_hashes h
                 JOIN files f ON f.id = h.file_id
                 WHERE h.algo = ?1 AND f.is_deleted = 0
                 ORDER BY h.digest ASC, h.file_id ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![algo], |r| {
                Ok((r.get::<_, Vec<u8>>(0)?, FileId(r.get::<_, i64>(1)? as u64)))
            })
            .map_err(map_sqlite_err)?;
        let mut groups: Vec<Vec<FileId>> = Vec::new();
        let mut current_hash: Option<Vec<u8>> = None;
        let mut bucket: Vec<FileId> = Vec::new();
        for item in rows {
            let (digest, fid) = item.map_err(map_sqlite_err)?;
            if current_hash.as_deref() == Some(digest.as_slice()) {
                bucket.push(fid);
            } else {
                if bucket.len() > 1 {
                    groups.push(std::mem::take(&mut bucket));
                } else {
                    bucket.clear();
                }
                current_hash = Some(digest);
                bucket.push(fid);
            }
        }
        if bucket.len() > 1 {
            groups.push(bucket);
        }
        Ok(groups)
    }

    /// Ensure additive `expiry_findings` table exists (keeps baseline 18-table migration intact).
    fn ensure_expiry_table(&self) -> NexusResult<()> {
        self.conn
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS expiry_findings (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
                    category TEXT NOT NULL,
                    date_iso TEXT NOT NULL,
                    excerpt TEXT NOT NULL,
                    detected_at_ms INTEGER NOT NULL,
                    UNIQUE(file_id, category, date_iso)
                );",
            )
            .map_err(map_sqlite_err)
    }

    /// Replace persisted expiry/action findings for a single `file_id` atomically (`Subphase 6.2.2`).
    pub fn replace_expiry_findings_for_file(
        &mut self,
        file_id: FileId,
        items: &[(String, String, String)],
        detected_at_ms: i64,
    ) -> NexusResult<usize> {
        self.ensure_expiry_table()?;
        let tx = self.conn.transaction().map_err(map_sqlite_err)?;
        tx.execute(
            "DELETE FROM expiry_findings WHERE file_id = ?1",
            params![file_id.0 as i64],
        )
        .map_err(map_sqlite_err)?;
        let mut count = 0usize;
        {
            let mut stmt = tx
                .prepare(
                    "INSERT OR IGNORE INTO expiry_findings (file_id, category, date_iso, excerpt, detected_at_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                )
                .map_err(map_sqlite_err)?;
            for (category, date_iso, excerpt) in items {
                count += stmt
                    .execute(params![
                        file_id.0 as i64,
                        category,
                        date_iso,
                        excerpt,
                        detected_at_ms
                    ])
                    .map_err(map_sqlite_err)?;
            }
        }
        tx.commit().map_err(map_sqlite_err)?;
        Ok(count)
    }

    /// List upcoming persisted expiry/action findings joined with active files (`Subphase 6.2.2`).
    pub fn list_expiry_findings(&self, limit: usize) -> NexusResult<Vec<StoredExpiryRow>> {
        self.ensure_expiry_table()?;
        let cap = limit.clamp(1, 200) as i64;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT f.id, f.root_id, f.rel_path, f.display_name, f.ext, f.mime,
                        f.size_bytes, f.mtime_ms, f.availability,
                        e.category, e.date_iso, e.excerpt, e.detected_at_ms
                 FROM expiry_findings e
                 JOIN files f ON f.id = e.file_id
                 WHERE f.is_deleted = 0
                 ORDER BY e.date_iso ASC, f.id ASC
                 LIMIT ?1",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![cap], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, i64>(6)?,
                    r.get::<_, i64>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, String>(9)?,
                    r.get::<_, String>(10)?,
                    r.get::<_, String>(11)?,
                    r.get::<_, i64>(12)?,
                ))
            })
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        for item in rows {
            let (
                id,
                root_id,
                rel_path,
                display_name,
                ext,
                mime,
                size_bytes,
                mtime_ms,
                avail_s,
                category,
                date_iso,
                excerpt,
                detected_at_ms,
            ) = item.map_err(map_sqlite_err)?;
            let availability = db_to_avail(&avail_s);
            out.push(StoredExpiryRow {
                file: FileRef {
                    id: FileId(id as u64),
                    root_id: RootId(root_id),
                    rel_path,
                    display_name,
                    ext,
                    mime,
                    size_bytes: size_bytes.max(0) as u64,
                    mtime_ms,
                    availability,
                    content_hash: None,
                    tags: Vec::new(),
                },
                category,
                date_iso,
                excerpt,
                detected_at_ms,
            });
        }
        Ok(out)
    }
}

/// Persisted expiry/action radar finding joined with its canonical [`FileRef`] (`Subphase 6.2.2`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredExpiryRow {
    /// Canonical active source file.
    pub file: FileRef,
    /// Category (`expiry`, `renewal`, `due_date`, `warranty`, `policy`, `invoice`).
    pub category: String,
    /// Normalized ISO date (`YYYY-MM-DD`).
    pub date_iso: String,
    /// Bounded untrusted line excerpt.
    pub excerpt: String,
    /// Detection timestamp (Unix ms).
    pub detected_at_ms: i64,
}
