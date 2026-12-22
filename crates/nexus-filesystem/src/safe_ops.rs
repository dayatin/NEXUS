//! Safe, root-contained, non-clobbering file operations with undo metadata (`FR-FM-03`).

use crate::path_guard::resolve_within_root;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs;
use std::io;
use std::path::Path;

/// Kind of reversible filesystem operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileOpKind {
    /// Renamed within root.
    Rename,
    /// Copied to a new path within root.
    Copy,
    /// Moved to a new path within root.
    Move,
}

/// Undo/audit descriptor returned after a successful safe operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileOpRecord {
    /// Operation performed.
    pub kind: FileOpKind,
    /// Original relative path.
    pub from_rel: String,
    /// New relative path.
    pub to_rel: String,
    /// Verified byte size of destination file.
    pub size_bytes: u64,
}

fn ensure_safe_pair(
    root: &Path,
    from_rel: &str,
    to_rel: &str,
) -> NexusResult<(std::path::PathBuf, std::path::PathBuf)> {
    let src = resolve_within_root(root, from_rel)?;
    if !src.exists() {
        return Err(NexusError::new(
            NexusErrorCode::NotFound,
            format!("source does not exist: '{from_rel}'"),
            false,
        ));
    }
    let dst = resolve_within_root(root, to_rel)?;
    if dst.exists() {
        return Err(NexusError::new(
            NexusErrorCode::Conflict,
            format!("destination already exists (refusing to overwrite): '{to_rel}'"),
            false,
        ));
    }
    if let Some(parent) = dst.parent()
        && !parent.exists()
    {
        fs::create_dir_all(parent).map_err(map_io_err)?;
    }
    Ok((src, dst))
}

/// Rename a file inside `root` without overwriting an existing destination.
pub fn safe_rename(root: &Path, from_rel: &str, to_rel: &str) -> NexusResult<FileOpRecord> {
    let (src, dst) = ensure_safe_pair(root, from_rel, to_rel)?;
    fs::rename(&src, &dst).map_err(map_io_err)?;
    let size_bytes = fs::metadata(&dst).map_err(map_io_err)?.len();
    Ok(FileOpRecord {
        kind: FileOpKind::Rename,
        from_rel: from_rel.to_string(),
        to_rel: to_rel.to_string(),
        size_bytes,
    })
}

/// Copy a file inside `root` without overwriting an existing destination.
pub fn safe_copy(root: &Path, from_rel: &str, to_rel: &str) -> NexusResult<FileOpRecord> {
    let (src, dst) = ensure_safe_pair(root, from_rel, to_rel)?;
    let size_bytes = fs::copy(&src, &dst).map_err(map_io_err)?;
    Ok(FileOpRecord {
        kind: FileOpKind::Copy,
        from_rel: from_rel.to_string(),
        to_rel: to_rel.to_string(),
        size_bytes,
    })
}

/// Move a file inside `root` with verified copy+remove fallback on cross-device errors.
pub fn safe_move(root: &Path, from_rel: &str, to_rel: &str) -> NexusResult<FileOpRecord> {
    let (src, dst) = ensure_safe_pair(root, from_rel, to_rel)?;
    let size_bytes = match fs::rename(&src, &dst) {
        Ok(()) => fs::metadata(&dst).map_err(map_io_err)?.len(),
        Err(e) if e.kind() == io::ErrorKind::CrossesDevices => {
            let src_len = fs::metadata(&src).map_err(map_io_err)?.len();
            let copied = fs::copy(&src, &dst).map_err(map_io_err)?;
            if copied != src_len {
                let _ = fs::remove_file(&dst);
                return Err(NexusError::new(
                    NexusErrorCode::Internal,
                    "cross-device move size mismatch; aborted without deleting source",
                    false,
                ));
            }
            fs::remove_file(&src).map_err(map_io_err)?;
            copied
        }
        Err(e) => return Err(map_io_err(e)),
    };
    Ok(FileOpRecord {
        kind: FileOpKind::Move,
        from_rel: from_rel.to_string(),
        to_rel: to_rel.to_string(),
        size_bytes,
    })
}

fn map_io_err(err: io::Error) -> NexusError {
    match err.kind() {
        io::ErrorKind::PermissionDenied => {
            NexusError::new(NexusErrorCode::PermissionDenied, err.to_string(), false)
        }
        io::ErrorKind::NotFound => {
            NexusError::new(NexusErrorCode::NotFound, err.to_string(), false)
        }
        io::ErrorKind::StorageFull => {
            NexusError::new(NexusErrorCode::DiskFull, err.to_string(), false)
        }
        _ => NexusError::new(NexusErrorCode::Internal, err.to_string(), false),
    }
}
