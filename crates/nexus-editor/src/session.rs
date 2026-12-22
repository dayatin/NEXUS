//! Format-agnostic edit session with bounded undo/redo and external-edit conflict guards (`EC-11`).

use nexus_filesystem::{atomic_write_if_unchanged, file_mtime_ms, resolve_within_root};
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use nexus_metadata::sha256_file;
use std::collections::VecDeque;
use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

/// Default maximum file size loaded into an in-memory edit session (32 MiB).
pub const DEFAULT_MAX_SESSION_BYTES: u64 = 32 * 1024 * 1024;

/// Default maximum undo history snapshots retained per session.
pub const DEFAULT_MAX_UNDO_HISTORY: usize = 64;

/// Lifecycle state mirroring canonical SQLite `edit_sessions.state`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditSessionState {
    /// Open and editable (clean or dirty).
    Active,
    /// Latest working bytes safely committed to disk.
    Saved,
    /// Disk file changed externally since open; working bytes preserved safely.
    Conflict,
    /// Restored from an autosave crash-recovery snapshot.
    Recovered,
    /// Explicitly discarded by the user.
    Discarded,
}

/// Safe in-memory edit session anchored to an immutable baseline `(sha256, mtime_ms)`.
#[derive(Clone, Debug)]
pub struct EditSession {
    session_id: String,
    rel_path: String,
    base_hash: [u8; 32],
    base_mtime_ms: i64,
    buffer: Vec<u8>,
    saved_revision: usize,
    revision: usize,
    undo_stack: VecDeque<Vec<u8>>,
    redo_stack: Vec<Vec<u8>>,
    max_history: usize,
    state: EditSessionState,
}

impl EditSession {
    /// Open an existing file inside `root` read-only, enforcing size caps and path containment.
    pub fn open(
        session_id: impl Into<String>,
        root: &Path,
        rel_path: impl Into<String>,
        max_bytes: u64,
        max_history: usize,
    ) -> NexusResult<Self> {
        let session_id = session_id.into();
        let rel_path = rel_path.into();
        if session_id.trim().is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "session_id must not be empty",
                false,
            ));
        }
        let abs = resolve_within_root(root, &rel_path)?;
        let meta = fs::metadata(&abs).map_err(|e| {
            let code = if e.kind() == std::io::ErrorKind::NotFound {
                NexusErrorCode::NotFound
            } else if e.kind() == std::io::ErrorKind::PermissionDenied {
                NexusErrorCode::PermissionDenied
            } else {
                NexusErrorCode::Internal
            };
            NexusError::new(code, format!("cannot stat file: {e}"), false)
        })?;
        if !meta.is_file() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "edit session target must be a regular file",
                false,
            ));
        }
        if meta.len() > max_bytes {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                format!("file exceeds edit session byte cap ({max_bytes})"),
                false,
            ));
        }

        let base_mtime_ms = file_mtime_ms(&abs)?;
        let base_hash = sha256_file(&abs, &CancelToken::new())?;
        let mut buffer = Vec::with_capacity(meta.len() as usize);
        File::open(&abs)
            .and_then(|f| f.take(max_bytes).read_to_end(&mut buffer))
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("cannot read file into edit session: {e}"),
                    false,
                )
            })?;

        Ok(Self {
            session_id,
            rel_path,
            base_hash,
            base_mtime_ms,
            buffer,
            saved_revision: 0,
            revision: 0,
            undo_stack: VecDeque::new(),
            redo_stack: Vec::new(),
            max_history: max_history.max(1),
            state: EditSessionState::Active,
        })
    }

    /// Reconstruct a session from a verified crash-recovery snapshot.
    pub(crate) fn from_recovered(
        session_id: String,
        rel_path: String,
        base_hash: [u8; 32],
        base_mtime_ms: i64,
        buffer: Vec<u8>,
        max_history: usize,
    ) -> Self {
        Self {
            session_id,
            rel_path,
            base_hash,
            base_mtime_ms,
            buffer,
            saved_revision: 0,
            revision: 1,
            undo_stack: VecDeque::new(),
            redo_stack: Vec::new(),
            max_history: max_history.max(1),
            state: EditSessionState::Recovered,
        }
    }

    /// Unique session identifier.
    pub fn session_id(&self) -> &str {
        &self.session_id
    }

    /// Root-relative path of the edited file (original path preserved).
    pub fn rel_path(&self) -> &str {
        &self.rel_path
    }

    /// Baseline SHA-256 digest captured at open or last successful save.
    pub fn base_hash(&self) -> [u8; 32] {
        self.base_hash
    }

    /// Baseline modification timestamp in Unix milliseconds.
    pub fn base_mtime_ms(&self) -> i64 {
        self.base_mtime_ms
    }

    /// Current working buffer contents.
    pub fn buffer(&self) -> &[u8] {
        &self.buffer
    }

    /// Current lifecycle state.
    pub fn state(&self) -> EditSessionState {
        self.state
    }

    /// True when working buffer differs from the last opened/saved revision.
    pub fn is_dirty(&self) -> bool {
        self.revision != self.saved_revision
    }

    /// True when an undo step is available.
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// True when a redo step is available.
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Number of undo snapshots currently retained.
    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    /// Apply a new buffer state, pushing the previous state onto the bounded undo stack.
    pub fn apply_edit(&mut self, new_bytes: Vec<u8>) {
        if self.state == EditSessionState::Discarded {
            return;
        }
        if new_bytes == self.buffer {
            return;
        }
        let prev = std::mem::replace(&mut self.buffer, new_bytes);
        if self.undo_stack.len() >= self.max_history {
            self.undo_stack.pop_front();
        }
        self.undo_stack.push_back(prev);
        self.redo_stack.clear();
        self.revision += 1;
        if self.state == EditSessionState::Saved {
            self.state = EditSessionState::Active;
        }
    }

    /// Step backward one edit snapshot. Returns `true` if state changed.
    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.undo_stack.pop_back() {
            let cur = std::mem::replace(&mut self.buffer, prev);
            self.redo_stack.push(cur);
            self.revision = self.revision.saturating_sub(1);
            true
        } else {
            false
        }
    }

    /// Step forward one previously undone edit snapshot. Returns `true` if state changed.
    pub fn redo(&mut self) -> bool {
        if let Some(next) = self.redo_stack.pop() {
            let cur = std::mem::replace(&mut self.buffer, next);
            self.undo_stack.push_back(cur);
            self.revision += 1;
            true
        } else {
            false
        }
    }

    /// Mark session discarded without touching the user file on disk.
    pub fn discard(&mut self) {
        self.state = EditSessionState::Discarded;
    }

    /// Atomically check for external edits (`mtime_ms` AND `sha256`) before saving.
    ///
    /// On external change, transitions to [`EditSessionState::Conflict`] without
    /// modifying the file or discarding working bytes.
    pub fn save(&mut self, root: &Path) -> NexusResult<()> {
        if self.state == EditSessionState::Discarded {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "cannot save a discarded edit session",
                false,
            ));
        }
        let abs = resolve_within_root(root, &self.rel_path)?;
        let disk_mtime = file_mtime_ms(&abs)?;
        let disk_hash = sha256_file(&abs, &CancelToken::new())?;
        if disk_mtime != self.base_mtime_ms || disk_hash != self.base_hash {
            self.state = EditSessionState::Conflict;
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                "external edit detected: file changed on disk since session opened",
                false,
            ));
        }

        let new_mtime = atomic_write_if_unchanged(
            root,
            &self.rel_path,
            Some(self.base_mtime_ms),
            &self.buffer,
        )?;
        let new_hash = sha256_file(&abs, &CancelToken::new())?;
        self.base_mtime_ms = new_mtime;
        self.base_hash = new_hash;
        self.saved_revision = self.revision;
        self.state = EditSessionState::Saved;
        Ok(())
    }

    /// Write working buffer to a non-clobbering sibling conflict copy inside `root`.
    ///
    /// Preserves the externally edited original intact and returns the new relative path.
    pub fn save_conflict_copy(&self, root: &Path, stamp: &str) -> NexusResult<String> {
        if stamp.trim().is_empty()
            || !stamp
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'T' | b'Z'))
        {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "conflict copy stamp contains unsafe characters",
                false,
            ));
        }
        let conflict_rel = format_conflict_rel_path(&self.rel_path, stamp);
        let conflict_abs = resolve_within_root(root, &conflict_rel)?;
        if conflict_abs.exists() {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                format!("conflict copy target already exists: {conflict_rel}"),
                false,
            ));
        }
        atomic_write_if_unchanged(root, &conflict_rel, None, &self.buffer)?;
        Ok(conflict_rel)
    }
}

/// Build `<dir>/<stem> (conflict <stamp>).<ext>` preserving root-relative separators.
fn format_conflict_rel_path(rel_path: &str, stamp: &str) -> String {
    let (dir, file) = match rel_path.rsplit_once('/') {
        Some((d, f)) => (Some(d), f),
        None => (None, rel_path),
    };
    let conflict_name = match file.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => format!("{stem} (conflict {stamp}).{ext}"),
        _ => format!("{file} (conflict {stamp})"),
    };
    match dir {
        Some(d) => format!("{d}/{conflict_name}"),
        None => conflict_name,
    }
}
