//! Tags, manual & deterministic smart collections, browse filters, and duplicate reports.

use crate::{NexusStore, map_sqlite_err};
use nexus_domain::{Availability, CollectionKind, FileRef};
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use rusqlite::types::Value;
use rusqlite::{OptionalExtension, params, params_from_iter};
use serde::{Deserialize, Serialize};

/// Sort order for paginated file browsing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BrowseSort {
    /// Ascending by Unicode-normalized display name.
    NameAsc,
    /// Newest modification time first.
    ModifiedDesc,
    /// Largest files first.
    SizeDesc,
}

/// Deterministic filter criteria for [`NexusStore::browse_files`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrowseFilter {
    /// Optional storage root constraint.
    pub root_id: Option<RootId>,
    /// Optional lowercase file extension constraint (no leading dot).
    pub ext: Option<String>,
    /// Optional exact tag name constraint.
    pub tag: Option<String>,
    /// Optional literal substring filter on normalized filename (parameterized `LIKE`).
    pub name_contains: Option<String>,
    /// Optional minimum size in bytes.
    pub min_size_bytes: Option<u64>,
    /// Sort order (`None` defaults to `ModifiedDesc`).
    pub sort: Option<BrowseSort>,
    /// Maximum rows to return (clamped to `[1, 500]`).
    pub limit: usize,
    /// Row offset for pagination.
    pub offset: usize,
}

/// Serializable rule payload for smart collections (`collections.rule_json`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SmartCollectionRule {
    /// Optional root ID filter.
    pub root_id: Option<String>,
    /// Optional lowercase extension filter.
    pub ext: Option<String>,
    /// Optional tag filter.
    pub tag: Option<String>,
    /// Optional minimum size in bytes.
    pub min_size_bytes: Option<u64>,
    /// Optional literal filename substring.
    pub name_contains: Option<String>,
}

/// Stored collection metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CollectionRecord {
    /// Unique collection identifier.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Manual or smart collection kind.
    pub kind: CollectionKind,
    /// Optional JSON rule payload for smart collections.
    pub rule_json: Option<String>,
    /// Creation timestamp (Unix ms).
    pub created_at_ms: i64,
}

/// Exact duplicate group reported by [`NexusStore::duplicate_report`] (never auto-deleted!).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplicateGroup {
    /// Shared cryptographic hash digest bytes.
    pub digest: Vec<u8>,
    /// Active files sharing this digest.
    pub files: Vec<FileRef>,
    /// Estimated bytes reclaimable if keeping one copy.
    pub reclaimable_bytes: u64,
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

fn escape_like(literal: &str) -> String {
    let mut out = String::with_capacity(literal.len() + 2);
    out.push('%');
    for ch in literal.chars() {
        if matches!(ch, '%' | '_' | '\\') {
            out.push('\\');
        }
        out.push(ch);
    }
    out.push('%');
    out
}

impl NexusStore {
    /// Ensure a tag exists by name and return its ID.
    pub fn add_tag(&mut self, name: &str, color_token: Option<&str>) -> NexusResult<i64> {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "tag name must not be empty",
                false,
            ));
        }
        self.conn
            .execute(
                "INSERT INTO tags (name, color_token) VALUES (?1, ?2)
                 ON CONFLICT(name) DO UPDATE SET color_token = COALESCE(excluded.color_token, tags.color_token)",
                params![trimmed, color_token],
            )
            .map_err(map_sqlite_err)?;
        self.conn
            .query_row(
                "SELECT id FROM tags WHERE name = ?1",
                params![trimmed],
                |r| r.get(0),
            )
            .map_err(map_sqlite_err)
    }

    /// Attach a tag to a file (`source`: `manual`, `rule`, or `ai_suggested`).
    pub fn attach_tag(
        &mut self,
        file_id: FileId,
        tag_name: &str,
        source: &str,
        confidence: f64,
    ) -> NexusResult<()> {
        let tag_id = self.add_tag(tag_name, None)?;
        self.conn
            .execute(
                "INSERT INTO file_tags (file_id, tag_id, source, confidence)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(file_id, tag_id) DO UPDATE SET
                    source = excluded.source,
                    confidence = excluded.confidence",
                params![file_id.0 as i64, tag_id, source, confidence],
            )
            .map_err(map_sqlite_err)?;
        Ok(())
    }

    /// Detach a named tag from a file.
    pub fn detach_tag(&mut self, file_id: FileId, tag_name: &str) -> NexusResult<bool> {
        let deleted = self
            .conn
            .execute(
                "DELETE FROM file_tags
                 WHERE file_id = ?1 AND tag_id = (SELECT id FROM tags WHERE name = ?2)",
                params![file_id.0 as i64, tag_name.trim()],
            )
            .map_err(map_sqlite_err)?;
        Ok(deleted > 0)
    }

    /// List sorted tag names attached to a file.
    pub fn list_tags_for_file(&self, file_id: FileId) -> NexusResult<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT t.name FROM tags t
                 JOIN file_tags ft ON ft.tag_id = t.id
                 WHERE ft.file_id = ?1
                 ORDER BY t.name ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![file_id.0 as i64], |r| r.get(0))
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Create or replace a manual or smart collection record.
    pub fn create_collection(&mut self, col: &CollectionRecord) -> NexusResult<()> {
        let kind_str = match col.kind {
            CollectionKind::Manual => "manual",
            CollectionKind::Smart => "smart",
        };
        if col.kind == CollectionKind::Smart {
            let raw = col.rule_json.as_deref().ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    "smart collection requires rule_json",
                    false,
                )
            })?;
            let _: SmartCollectionRule = serde_json::from_str(raw).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    format!("invalid smart collection rule JSON: {e}"),
                    false,
                )
            })?;
        }
        self.conn
            .execute(
                "INSERT INTO collections (id, name, kind, rule_json, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(id) DO UPDATE SET
                    name = excluded.name,
                    kind = excluded.kind,
                    rule_json = excluded.rule_json",
                params![
                    &col.id,
                    &col.name,
                    kind_str,
                    &col.rule_json,
                    col.created_at_ms
                ],
            )
            .map_err(map_sqlite_err)?;
        Ok(())
    }

    /// Fetch a stored collection by ID.
    pub fn get_collection(&self, id: &str) -> NexusResult<Option<CollectionRecord>> {
        self.conn
            .query_row(
                "SELECT id, name, kind, rule_json, created_at_ms FROM collections WHERE id = ?1",
                params![id],
                |r| {
                    let k: String = r.get(2)?;
                    Ok(CollectionRecord {
                        id: r.get(0)?,
                        name: r.get(1)?,
                        kind: if k == "smart" {
                            CollectionKind::Smart
                        } else {
                            CollectionKind::Manual
                        },
                        rule_json: r.get(3)?,
                        created_at_ms: r.get(4)?,
                    })
                },
            )
            .optional()
            .map_err(map_sqlite_err)
    }

    /// List all stored collections ordered newest-first (`S7-P7.1-01`).
    pub fn list_collections(&self) -> NexusResult<Vec<CollectionRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, name, kind, rule_json, created_at_ms
                 FROM collections
                 ORDER BY created_at_ms DESC, id ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map([], |r| {
                let k: String = r.get(2)?;
                Ok(CollectionRecord {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    kind: if k == "smart" {
                        CollectionKind::Smart
                    } else {
                        CollectionKind::Manual
                    },
                    rule_json: r.get(3)?,
                    created_at_ms: r.get(4)?,
                })
            })
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(map_sqlite_err)?);
        }
        Ok(out)
    }

    /// Delete a collection definition by ID without touching any user files (`S7-P7.1-01`).
    pub fn delete_collection(&mut self, id: &str) -> NexusResult<bool> {
        let deleted = self
            .conn
            .execute("DELETE FROM collections WHERE id = ?1", params![id])
            .map_err(map_sqlite_err)?;
        Ok(deleted > 0)
    }

    /// Evaluate a deterministic smart collection rule using strictly parameterized SQL.
    pub fn eval_smart_collection(
        &self,
        rule: &SmartCollectionRule,
        limit: usize,
    ) -> NexusResult<Vec<FileRef>> {
        self.browse_files(&BrowseFilter {
            root_id: rule.root_id.clone().map(RootId),
            ext: rule.ext.clone(),
            tag: rule.tag.clone(),
            name_contains: rule.name_contains.clone(),
            min_size_bytes: rule.min_size_bytes,
            sort: Some(BrowseSort::ModifiedDesc),
            limit,
            offset: 0,
        })
    }

    /// Paginated, parameterized browse query returning `FileRef`s populated with tags.
    pub fn browse_files(&self, filter: &BrowseFilter) -> NexusResult<Vec<FileRef>> {
        let mut sql = String::from(
            "SELECT f.id, f.root_id, f.rel_path, f.display_name, f.ext, f.mime,
                    f.size_bytes, f.mtime_ms, f.availability
             FROM files f
             WHERE f.is_deleted = 0",
        );
        let mut values: Vec<Value> = Vec::new();

        if let Some(root) = &filter.root_id {
            sql.push_str(" AND f.root_id = ?");
            values.push(Value::Text(root.0.clone()));
        }
        if let Some(ext) = &filter.ext {
            sql.push_str(" AND f.ext = ?");
            values.push(Value::Text(ext.to_ascii_lowercase()));
        }
        if let Some(tag) = &filter.tag {
            sql.push_str(
                " AND EXISTS (
                    SELECT 1 FROM file_tags ft
                    JOIN tags t ON t.id = ft.tag_id
                    WHERE ft.file_id = f.id AND t.name = ?
                 )",
            );
            values.push(Value::Text(tag.trim().to_string()));
        }
        if let Some(sub) = &filter.name_contains {
            sql.push_str(" AND f.display_name_nfc LIKE ? ESCAPE '\\'");
            values.push(Value::Text(escape_like(sub)));
        }
        if let Some(min_sz) = filter.min_size_bytes {
            sql.push_str(" AND f.size_bytes >= ?");
            values.push(Value::Integer(min_sz as i64));
        }

        let order = match filter.sort.unwrap_or(BrowseSort::ModifiedDesc) {
            BrowseSort::NameAsc => " ORDER BY f.display_name_nfc ASC, f.id ASC",
            BrowseSort::ModifiedDesc => " ORDER BY f.mtime_ms DESC, f.id ASC",
            BrowseSort::SizeDesc => " ORDER BY f.size_bytes DESC, f.id ASC",
        };
        sql.push_str(order);
        sql.push_str(" LIMIT ? OFFSET ?");
        let lim = filter.limit.clamp(1, 500) as i64;
        values.push(Value::Integer(lim));
        values.push(Value::Integer(filter.offset as i64));

        let mut stmt = self.conn.prepare(&sql).map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params_from_iter(values.iter()), |r| {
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
            })
            .map_err(map_sqlite_err)?;
        let mut files = rows
            .collect::<Result<Vec<_>, _>>()
            .map_err(map_sqlite_err)?;
        for f in &mut files {
            f.tags = self.list_tags_for_file(f.id)?;
        }
        Ok(files)
    }

    /// Build an exact-duplicate group report with reclaimable byte estimates (no auto-deletion).
    pub fn duplicate_report(&self, algo: &str) -> NexusResult<Vec<DuplicateGroup>> {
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

        let mut raw_groups: Vec<(Vec<u8>, Vec<FileId>)> = Vec::new();
        let mut current: Option<Vec<u8>> = None;
        let mut ids: Vec<FileId> = Vec::new();
        for item in rows {
            let (digest, fid) = item.map_err(map_sqlite_err)?;
            if current.as_deref() == Some(digest.as_slice()) {
                ids.push(fid);
            } else {
                if let Some(prev) = current.take()
                    && ids.len() > 1
                {
                    raw_groups.push((prev, std::mem::take(&mut ids)));
                } else {
                    ids.clear();
                }
                current = Some(digest);
                ids.push(fid);
            }
        }
        if let Some(prev) = current
            && ids.len() > 1
        {
            raw_groups.push((prev, ids));
        }

        let mut out = Vec::with_capacity(raw_groups.len());
        for (digest, fids) in raw_groups {
            let mut files = Vec::with_capacity(fids.len());
            for fid in fids {
                if let Some(mut f) = self.get_file(fid)? {
                    f.tags = self.list_tags_for_file(fid)?;
                    files.push(f);
                }
            }
            if files.len() > 1 {
                let single = files[0].size_bytes;
                let total: u64 = files.iter().map(|f| f.size_bytes).sum();
                out.push(DuplicateGroup {
                    digest,
                    reclaimable_bytes: total.saturating_sub(single),
                    files,
                });
            }
        }
        Ok(out)
    }
}
