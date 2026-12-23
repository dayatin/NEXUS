//! Zero-move user-hidden folders and `.nomedia` exclusion helpers (`Subphase 11.2.1`).

use crate::{NexusStore, map_sqlite_err};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Persisted hidden-folder record stored inside SQLite `hidden_folders`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HiddenFolderRecord {
    /// Owning storage root ID.
    pub root_id: String,
    /// Normalized forward-slash relative path inside the root (`""` = root itself).
    pub rel_path: String,
    /// Reason string (`"user_hidden"` or `"nomedia"`).
    pub reason: String,
    /// Unix epoch milliseconds when hidden.
    pub created_at_ms: i64,
}

/// Normalize a relative folder path to forward slashes without leading/trailing slashes.
/// Rejects `..` traversal components cleanly.
pub fn normalize_folder_rel_path(raw: &str) -> NexusResult<String> {
    let mut parts: Vec<&str> = Vec::new();
    let normalized = raw.replace('\\', "/");
    for seg in normalized.split('/') {
        let trimmed = seg.trim();
        if trimmed.is_empty() || trimmed == "." {
            continue;
        }
        if trimmed == ".." {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "hidden folder path must not contain '..'",
                false,
            ));
        }
        parts.push(trimmed);
    }
    Ok(parts.join("/"))
}

/// Extract normalized parent directory relative path from a file's `rel_path`.
pub fn parent_folder_rel(file_rel_path: &str) -> String {
    let normalized = file_rel_path.replace('\\', "/");
    match normalized.rsplit_once('/') {
        Some((parent, _)) => parent.trim_matches('/').to_owned(),
        None => String::new(),
    }
}

/// Return `true` if `(root_id, folder_rel)` matches an entry in `hidden` or sits inside
/// a hidden ancestor directory (case-sensitive on Unix; caller supplies normalized paths).
pub fn is_folder_or_ancestor_hidden(
    root_id: &str,
    folder_rel: &str,
    hidden: &HashSet<(String, String)>,
) -> bool {
    if hidden.is_empty() {
        return false;
    }
    let norm = folder_rel.replace('\\', "/");
    let clean = norm.trim_matches('/');
    // Root itself hidden suppresses everything inside the root.
    if hidden.contains(&(root_id.to_owned(), String::new())) {
        return true;
    }
    if clean.is_empty() {
        return false;
    }
    let mut cursor = clean;
    loop {
        if hidden.contains(&(root_id.to_owned(), cursor.to_owned())) {
            return true;
        }
        match cursor.rsplit_once('/') {
            Some((parent, _)) => cursor = parent,
            None => break,
        }
    }
    false
}

impl NexusStore {
    /// Hide a root-relative folder without moving or modifying any original files.
    pub fn hide_folder(
        &mut self,
        root_id: &str,
        rel_path: &str,
        reason: &str,
        now_ms: i64,
    ) -> NexusResult<HiddenFolderRecord> {
        let rid = root_id.trim();
        if rid.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "root_id must not be empty",
                false,
            ));
        }
        let clean_rel = normalize_folder_rel_path(rel_path)?;
        let clean_reason = if reason.trim().is_empty() {
            "user_hidden"
        } else {
            reason.trim()
        };
        self.conn
            .execute(
                "INSERT INTO hidden_folders (root_id, rel_path, reason, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(root_id, rel_path) DO UPDATE SET
                    reason = excluded.reason,
                    created_at_ms = excluded.created_at_ms",
                params![rid, clean_rel, clean_reason, now_ms],
            )
            .map_err(map_sqlite_err)?;
        Ok(HiddenFolderRecord {
            root_id: rid.to_owned(),
            rel_path: clean_rel,
            reason: clean_reason.to_owned(),
            created_at_ms: now_ms,
        })
    }

    /// Unhide a previously hidden folder. Returns `true` if a row was removed.
    pub fn unhide_folder(&mut self, root_id: &str, rel_path: &str) -> NexusResult<bool> {
        let clean_rel = normalize_folder_rel_path(rel_path)?;
        let affected = self
            .conn
            .execute(
                "DELETE FROM hidden_folders WHERE root_id = ?1 AND rel_path = ?2",
                params![root_id.trim(), clean_rel],
            )
            .map_err(map_sqlite_err)?;
        Ok(affected > 0)
    }

    /// List all persisted hidden folders ordered by creation time descending.
    pub fn list_hidden_folders(&self) -> NexusResult<Vec<HiddenFolderRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT root_id, rel_path, reason, created_at_ms
                 FROM hidden_folders
                 ORDER BY created_at_ms DESC, root_id ASC, rel_path ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map([], |r| {
                Ok(HiddenFolderRecord {
                    root_id: r.get(0)?,
                    rel_path: r.get(1)?,
                    reason: r.get(2)?,
                    created_at_ms: r.get(3)?,
                })
            })
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(map_sqlite_err)?);
        }
        Ok(out)
    }

    /// List `(root_id, folder_rel_path)` pairs for every indexed `.nomedia` marker file.
    pub fn list_nomedia_folders(&self) -> NexusResult<Vec<(String, String)>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT root_id, rel_path
                 FROM files
                 WHERE is_deleted = 0 AND lower(display_name) = '.nomedia'",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map([], |r| {
                let root_id: String = r.get(0)?;
                let rel_path: String = r.get(1)?;
                Ok((root_id, parent_folder_rel(&rel_path)))
            })
            .map_err(map_sqlite_err)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row.map_err(map_sqlite_err)?);
        }
        Ok(out)
    }
}
