//! Atomic autosave snapshots and crash recovery (`NXRS` format).
//!
//! Uses a deterministic 64-bit FNV-1a checksum to detect torn/corrupted local
//! recovery files without adding new external dependencies to `nexus-editor`.
//! For cryptographic content verification against external edits, [`EditSession`]
//! compares baseline SHA-256 digests via `nexus-metadata`.

use crate::session::EditSession;
use nexus_filesystem::{file_mtime_ms, resolve_within_root};
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use nexus_metadata::sha256_file;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Magic header identifying NEXUS crash-recovery snapshots.
pub const RECOVERY_MAGIC: &[u8; 4] = b"NXRS";

/// Current `NXRS` format version.
pub const RECOVERY_VERSION: u8 = 1;

/// Loaded recovery snapshot metadata and raw buffered contents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecoverySnapshot {
    /// Session identifier.
    pub session_id: String,
    /// Original root-relative file path.
    pub rel_path: String,
    /// Baseline SHA-256 captured when the session opened.
    pub base_hash: [u8; 32],
    /// Baseline mtime captured when the session opened.
    pub base_mtime_ms: i64,
    /// Buffered unsaved working bytes.
    pub working_bytes: Vec<u8>,
}

/// Outcome returned by [`recover_session`].
#[derive(Clone, Debug)]
pub struct RecoveryOutcome {
    /// Reconstructed edit session in `EditSessionState::Recovered`.
    pub session: EditSession,
    /// True when the underlying file on disk changed or vanished since autosave open.
    pub external_changed_since_open: bool,
}

fn validate_session_id(session_id: &str) -> NexusResult<()> {
    if session_id.trim().is_empty()
        || session_id.len() > 128
        || !session_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
    {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "session_id must be 1..=128 ASCII alphanumeric, '-', or '_' characters",
            false,
        ));
    }
    Ok(())
}

fn snapshot_path(recovery_dir: &Path, session_id: &str) -> NexusResult<PathBuf> {
    validate_session_id(session_id)?;
    Ok(recovery_dir.join(format!("{session_id}.nxrs")))
}

/// Atomically persist an autosave recovery snapshot for `session` under `recovery_dir`.
pub fn write_autosave(recovery_dir: &Path, session: &EditSession) -> NexusResult<PathBuf> {
    let target = snapshot_path(recovery_dir, session.session_id())?;
    fs::create_dir_all(recovery_dir).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot create recovery directory: {e}"),
            false,
        )
    })?;

    let sid = session.session_id().as_bytes();
    let rel = session.rel_path().as_bytes();
    let data = session.buffer();
    let sid_len = u16::try_from(sid.len()).map_err(|_| invalid("session_id too long"))?;
    let rel_len = u32::try_from(rel.len()).map_err(|_| invalid("rel_path too long"))?;
    let data_len = u64::try_from(data.len()).map_err(|_| invalid("buffer too large"))?;

    let mut payload = Vec::with_capacity(56 + sid.len() + rel.len() + data.len());
    payload.extend_from_slice(&sid_len.to_le_bytes());
    payload.extend_from_slice(sid);
    payload.extend_from_slice(&rel_len.to_le_bytes());
    payload.extend_from_slice(rel);
    payload.extend_from_slice(&session.base_hash());
    payload.extend_from_slice(&session.base_mtime_ms().to_le_bytes());
    payload.extend_from_slice(&data_len.to_le_bytes());
    payload.extend_from_slice(data);

    let checksum = fnv1a_64(&payload);
    let mut out = Vec::with_capacity(4 + 1 + 8 + payload.len());
    out.extend_from_slice(RECOVERY_MAGIC);
    out.push(RECOVERY_VERSION);
    out.extend_from_slice(&checksum.to_le_bytes());
    out.extend_from_slice(&payload);

    let tmp = recovery_dir.join(format!(
        ".{}.tmp.{}",
        session.session_id(),
        std::process::id()
    ));
    let write_res = (|| -> std::io::Result<()> {
        let mut f = File::create(&tmp)?;
        f.write_all(&out)?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(NexusError::new(
            NexusErrorCode::Internal,
            format!("failed writing autosave snapshot: {e}"),
            false,
        ));
    }
    fs::rename(&tmp, &target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        NexusError::new(
            NexusErrorCode::Internal,
            format!("failed committing autosave snapshot: {e}"),
            false,
        )
    })?;
    Ok(target)
}

/// Load and checksum-verify a recovery snapshot from `recovery_dir`.
pub fn load_recovery(recovery_dir: &Path, session_id: &str) -> NexusResult<RecoverySnapshot> {
    let path = snapshot_path(recovery_dir, session_id)?;
    let bytes = fs::read(&path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::NotFound {
            NexusErrorCode::NotFound
        } else {
            NexusErrorCode::Internal
        };
        NexusError::new(code, format!("cannot read recovery snapshot: {e}"), false)
    })?;

    const HEADER_LEN: usize = 4 + 1 + 8;
    if bytes.len() < HEADER_LEN {
        return Err(corrupt("recovery snapshot truncated before header"));
    }
    if &bytes[..4] != RECOVERY_MAGIC {
        return Err(corrupt("invalid recovery snapshot magic"));
    }
    if bytes[4] != RECOVERY_VERSION {
        return Err(corrupt(format!(
            "unsupported recovery snapshot version: {}",
            bytes[4]
        )));
    }
    let expected = u64::from_le_bytes([
        bytes[5], bytes[6], bytes[7], bytes[8], bytes[9], bytes[10], bytes[11], bytes[12],
    ]);
    let payload = &bytes[HEADER_LEN..];
    if fnv1a_64(payload) != expected {
        return Err(corrupt("recovery snapshot checksum mismatch"));
    }

    let mut cur = Cursor::new(payload);
    let sid_len = cur.read_u16()? as usize;
    let sid = cur.read_utf8(sid_len)?;
    let rel_len = cur.read_u32()? as usize;
    let rel_path = cur.read_utf8(rel_len)?;
    let hash_slice = cur.read_slice(32)?;
    let mut base_hash = [0u8; 32];
    base_hash.copy_from_slice(hash_slice);
    let base_mtime_ms = cur.read_i64()?;
    let data_len = usize::try_from(cur.read_u64()?)
        .map_err(|_| corrupt("recovery buffer length overflows usize"))?;
    let working_bytes = cur.read_slice(data_len)?.to_vec();
    if !cur.is_eof() {
        return Err(corrupt("unexpected trailing bytes in recovery snapshot"));
    }

    Ok(RecoverySnapshot {
        session_id: sid,
        rel_path,
        base_hash,
        base_mtime_ms,
        working_bytes,
    })
}

/// Restore a crashed edit session and flag if the disk original diverged externally.
pub fn recover_session(
    root: &Path,
    recovery_dir: &Path,
    session_id: &str,
    max_history: usize,
) -> NexusResult<RecoveryOutcome> {
    let snap = load_recovery(recovery_dir, session_id)?;
    let abs = resolve_within_root(root, &snap.rel_path)?;
    let external_changed_since_open =
        match (file_mtime_ms(&abs), sha256_file(&abs, &CancelToken::new())) {
            (Ok(mt), Ok(h)) => mt != snap.base_mtime_ms || h != snap.base_hash,
            _ => true,
        };
    let session = EditSession::from_recovered(
        snap.session_id,
        snap.rel_path,
        snap.base_hash,
        snap.base_mtime_ms,
        snap.working_bytes,
        max_history,
    );
    Ok(RecoveryOutcome {
        session,
        external_changed_since_open,
    })
}

/// Delete a recovery snapshot once saved or discarded.
pub fn discard_recovery(recovery_dir: &Path, session_id: &str) -> NexusResult<bool> {
    let path = snapshot_path(recovery_dir, session_id)?;
    match fs::remove_file(&path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(NexusError::new(
            NexusErrorCode::Internal,
            format!("failed removing recovery snapshot: {e}"),
            false,
        )),
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}

fn corrupt(msg: impl Into<String>) -> NexusError {
    NexusError::new(NexusErrorCode::CorruptData, msg, false)
}

fn invalid(msg: impl Into<String>) -> NexusError {
    NexusError::new(NexusErrorCode::InvalidArgument, msg, false)
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos == self.buf.len()
    }

    fn read_slice(&mut self, len: usize) -> NexusResult<&'a [u8]> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or_else(|| corrupt("recovery cursor overflow"))?;
        if end > self.buf.len() {
            return Err(corrupt("recovery snapshot unexpectedly truncated"));
        }
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    fn read_u16(&mut self) -> NexusResult<u16> {
        let s = self.read_slice(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }

    fn read_u32(&mut self) -> NexusResult<u32> {
        let s = self.read_slice(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn read_u64(&mut self) -> NexusResult<u64> {
        let s = self.read_slice(8)?;
        Ok(u64::from_le_bytes([
            s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
        ]))
    }

    fn read_i64(&mut self) -> NexusResult<i64> {
        let s = self.read_slice(8)?;
        Ok(i64::from_le_bytes([
            s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
        ]))
    }

    fn read_utf8(&mut self, len: usize) -> NexusResult<String> {
        let s = self.read_slice(len)?;
        std::str::from_utf8(s)
            .map(str::to_owned)
            .map_err(|_| corrupt("invalid UTF-8 in recovery snapshot"))
    }
}
