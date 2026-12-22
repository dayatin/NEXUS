//! Streaming SHA-256 content hashing honoring `CancelToken` (`FR-FM-05`).

use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::Read;
use std::path::Path;

const HASH_BUF_SIZE: usize = 64 * 1024;

/// Stream-hash `path` using fixed 64 KB buffer and SHA-256, aborting cleanly if cancelled.
pub fn sha256_file(path: &Path, cancel: &CancelToken) -> NexusResult<[u8; 32]> {
    let mut file = File::open(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else if e.kind() == std::io::ErrorKind::NotFound {
            NexusErrorCode::NotFound
        } else {
            NexusErrorCode::Internal
        };
        NexusError::new(code, format!("cannot open file for hashing: {e}"), false)
    })?;

    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; HASH_BUF_SIZE];
    loop {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "hashing cancelled",
                false,
            ));
        }
        let read = file.read(&mut buf).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("read error while hashing: {e}"),
                false,
            )
        })?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    Ok(out)
}

/// Read up to `max_bytes` from the start of a file for safe magic-byte sniffing.
pub fn read_header(path: &Path, max_bytes: usize) -> NexusResult<Vec<u8>> {
    let mut file = File::open(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else {
            NexusErrorCode::NotFound
        };
        NexusError::new(code, format!("cannot open file header: {e}"), false)
    })?;
    let mut buf = vec![0u8; max_bytes];
    let n = file.read(&mut buf).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot read file header: {e}"),
            false,
        )
    })?;
    buf.truncate(n);
    Ok(buf)
}
