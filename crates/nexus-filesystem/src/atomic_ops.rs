//! Safe atomic file writes with external-edit conflict detection (`EC-11`).

use crate::path_guard::resolve_within_root;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Return file modification Unix timestamp in milliseconds, if readable.
pub fn file_mtime_ms(path: &Path) -> NexusResult<i64> {
    let meta = fs::metadata(path).map_err(map_io_err)?;
    let ms = meta
        .modified()
        .map_err(map_io_err)?
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    Ok(ms)
}

/// Atomically write `bytes` inside `root/rel_path` only if `mtime_ms` matches `expected_mtime_ms`.
///
/// Writes to a sibling temporary file, calls `sync_all()`, verifies no external edit occurred,
/// and atomically renames into place. Removes the temp file on any failure.
pub fn atomic_write_if_unchanged(
    root: &Path,
    rel_path: &str,
    expected_mtime_ms: Option<i64>,
    bytes: &[u8],
) -> NexusResult<i64> {
    let target = resolve_within_root(root, rel_path)?;
    let parent = target.parent().ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            "target path has no parent directory",
            false,
        )
    })?;
    if !parent.exists() {
        return Err(NexusError::new(
            NexusErrorCode::NotFound,
            "parent directory does not exist",
            false,
        ));
    }

    if let Some(expected) = expected_mtime_ms {
        let actual = file_mtime_ms(&target)?;
        if actual != expected {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                "external edit detected: file modified since session opened",
                false,
            ));
        }
    }

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_name = format!(".nexus-tmp-{}-{nanos}", std::process::id());
    let tmp_path = parent.join(tmp_name);

    let write_res = (|| -> io::Result<()> {
        let mut f = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(map_io_err(e));
    }

    // Re-check external modification immediately before atomic rename.
    if let Some(expected) = expected_mtime_ms {
        match file_mtime_ms(&target) {
            Ok(actual) if actual == expected => {}
            _ => {
                let _ = fs::remove_file(&tmp_path);
                return Err(NexusError::new(
                    NexusErrorCode::Conflict,
                    "external edit detected prior to atomic commit",
                    false,
                ));
            }
        }
    }

    if let Err(e) = fs::rename(&tmp_path, &target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(map_io_err(e));
    }

    file_mtime_ms(&target)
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
