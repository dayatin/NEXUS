//! Explicit non-CRDT conflict-copy resolution for concurrent binary edits (`FR-SYNC-03`, `EC-17`).

use nexus_filesystem::validate_relative_path;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

/// Deterministic sync action comparing local, remote, and last-synced content digests.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SyncAction {
    /// Both sides match; nothing to transfer.
    NoOp,
    /// Only local side changed; upload local encrypted version.
    Upload,
    /// Only remote side changed; download remote encrypted version.
    Download,
    /// Concurrent edits detected: **never** CRDT-merge; preserve both via explicit conflict copy.
    ConflictCopy {
        /// Safe root-relative path for the preserved local conflict copy.
        conflict_rel_path: String,
    },
}

/// Resolve sync state deterministically using SHA-256 content hashes (`EC-17`).
pub fn resolve_sync_state(
    rel_path: &str,
    local_hash: &[u8; 32],
    remote_hash: Option<&[u8; 32]>,
    last_synced_hash: Option<&[u8; 32]>,
    device_id: &str,
    utc_stamp: &str,
) -> NexusResult<SyncAction> {
    let Some(remote) = remote_hash else {
        return Ok(SyncAction::Upload);
    };
    if local_hash == remote {
        return Ok(SyncAction::NoOp);
    }

    match last_synced_hash {
        Some(base) if local_hash == base && remote != base => Ok(SyncAction::Download),
        Some(base) if remote == base && local_hash != base => Ok(SyncAction::Upload),
        _ => {
            // Concurrent divergence (or unknown common base with differing bytes) -> conflict copy.
            let conflict_rel_path = format_sync_conflict_path(rel_path, device_id, utc_stamp)?;
            Ok(SyncAction::ConflictCopy { conflict_rel_path })
        }
    }
}

/// Build a safe `<dir>/<stem> (conflict <device> <UTC-ts>).<ext>` path inside a storage root.
pub fn format_sync_conflict_path(
    rel_path: &str,
    device_id: &str,
    utc_stamp: &str,
) -> NexusResult<String> {
    validate_relative_path(rel_path)?;
    if !is_safe_token(device_id) || !is_safe_token(utc_stamp) {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "conflict copy device_id or utc_stamp contains unsafe characters",
            false,
        ));
    }
    let (dir, file) = match rel_path.rsplit_once('/') {
        Some((d, f)) => (Some(d), f),
        None => (None, rel_path),
    };
    let name = match file.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => {
            format!("{stem} (conflict {device_id} {utc_stamp}).{ext}")
        }
        _ => format!("{file} (conflict {device_id} {utc_stamp})"),
    };
    let candidate = match dir {
        Some(d) => format!("{d}/{name}"),
        None => name,
    };
    validate_relative_path(&candidate)?;
    Ok(candidate)
}

fn is_safe_token(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 64
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}
