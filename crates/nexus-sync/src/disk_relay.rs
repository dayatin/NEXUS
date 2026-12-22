//! Persistent zero-knowledge disk-backed relay adapter (`S8-P8.2-01`).
//!
//! Security invariants:
//! - Zero external crates, zero `unsafe`, zero cloud uploads.
//! - Stores strictly opaque `NXE1`-encrypted chunk envelopes and signed encrypted manifests.
//! - Enforces strict ASCII identifier validation on `root_id` / `opaque_file_id` (no traversal).
//! - Writes atomically (`tmp` → `sync_all` → `rename`) so crashes never corrupt stored blobs.
//! - Note: network TLS/QUIC relay server deployment remains honestly tracked under `DEBT-020`.

use crate::protocol::{EncryptedChunk, SignedEncryptedManifest};
use crate::transport::SyncTransport;
use nexus_crypto::{DeviceSignature, ENVELOPE_VERSION, EncryptedEnvelope};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Persistent zero-knowledge relay storing encrypted chunks and signed manifests on local disk.
#[derive(Clone, Debug)]
pub struct DiskRelay {
    base_dir: PathBuf,
}

impl DiskRelay {
    /// Open or initialize a disk relay directory (`chunks/` and `manifests/`).
    pub fn open(base_dir: impl Into<PathBuf>) -> NexusResult<Self> {
        let base_dir = base_dir.into();
        fs::create_dir_all(base_dir.join("chunks")).map_err(io_err)?;
        fs::create_dir_all(base_dir.join("manifests")).map_err(io_err)?;
        Ok(Self { base_dir })
    }

    /// Root directory backing this relay.
    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    fn chunk_path(&self, chunk_id: &[u8; 32]) -> PathBuf {
        self.base_dir
            .join("chunks")
            .join(format!("{}.nxe1", to_hex(chunk_id)))
    }

    fn manifest_path(&self, root_id: &str, opaque_file_id: &str) -> NexusResult<PathBuf> {
        validate_relay_id(root_id, "root_id")?;
        validate_relay_id(opaque_file_id, "opaque_file_id")?;
        Ok(self
            .base_dir
            .join("manifests")
            .join(root_id)
            .join(format!("{opaque_file_id}.nxm1")))
    }

    /// Total number of encrypted chunk files stored on disk.
    pub fn chunk_count(&self) -> usize {
        fs::read_dir(self.base_dir.join("chunks"))
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("nxe1"))
                    .count()
            })
            .unwrap_or(0)
    }
}

impl SyncTransport for DiskRelay {
    fn has_chunk(&self, chunk_id: &[u8; 32]) -> bool {
        self.chunk_path(chunk_id).is_file()
    }

    fn put_chunk(&mut self, chunk: EncryptedChunk) -> NexusResult<()> {
        if chunk.envelope.version != ENVELOPE_VERSION || chunk.envelope.ciphertext.len() < 16 {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "relay refuses non-NXE1 or unauthenticated chunk payload",
                false,
            ));
        }
        let env_wire = chunk.envelope.to_bytes();
        let mut buf = Vec::with_capacity(4 + env_wire.len());
        buf.extend_from_slice(&chunk.chunk_index.to_le_bytes());
        buf.extend_from_slice(&env_wire);
        atomic_write_file(&self.chunk_path(&chunk.chunk_id), &buf)
    }

    fn get_chunk(&self, chunk_id: &[u8; 32]) -> Option<EncryptedChunk> {
        let raw = fs::read(self.chunk_path(chunk_id)).ok()?;
        if raw.len() < 4 {
            return None;
        }
        let chunk_index = u32::from_le_bytes([raw[0], raw[1], raw[2], raw[3]]);
        let envelope = EncryptedEnvelope::from_bytes(&raw[4..]).ok()?;
        Some(EncryptedChunk {
            chunk_id: *chunk_id,
            chunk_index,
            envelope,
        })
    }

    fn put_manifest(&mut self, manifest: SignedEncryptedManifest) -> NexusResult<()> {
        if manifest.encrypted_meta.version != ENVELOPE_VERSION
            || manifest.encrypted_meta.ciphertext.len() < 16
        {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "relay refuses non-NXE1 or unauthenticated manifest metadata",
                false,
            ));
        }
        let path = self.manifest_path(&manifest.root_id, &manifest.opaque_file_id)?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(io_err)?;
        }
        let wire = encode_manifest_wire(&manifest);
        atomic_write_file(&path, &wire)
    }

    fn list_manifests(&self, root_id: &str) -> Vec<SignedEncryptedManifest> {
        if validate_relay_id(root_id, "root_id").is_err() {
            return Vec::new();
        }
        let dir = self.base_dir.join("manifests").join(root_id);
        let Ok(entries) = fs::read_dir(dir) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for entry in entries.flatten() {
            let p = entry.path();
            if p.extension().and_then(|s| s.to_str()) != Some("nxm1") {
                continue;
            }
            if let Ok(bytes) = fs::read(&p)
                && let Ok(m) = decode_manifest_wire(&bytes)
            {
                out.push(m);
            }
        }
        out.sort_by(|a, b| a.opaque_file_id.cmp(&b.opaque_file_id));
        out
    }
}

const MANIFEST_WIRE_MAGIC: &[u8; 4] = b"NXM1";

fn encode_manifest_wire(m: &SignedEncryptedManifest) -> Vec<u8> {
    let env_wire = m.encrypted_meta.to_bytes();
    let mut out = Vec::with_capacity(128 + env_wire.len());
    out.extend_from_slice(MANIFEST_WIRE_MAGIC);
    for s in [&m.opaque_file_id, &m.root_id, &m.device_id] {
        out.extend_from_slice(&(s.len() as u32).to_le_bytes());
        out.extend_from_slice(s.as_bytes());
    }
    out.extend_from_slice(&m.version.to_le_bytes());
    out.extend_from_slice(&(env_wire.len() as u32).to_le_bytes());
    out.extend_from_slice(&env_wire);
    out.extend_from_slice(&m.signature.0);
    out
}

fn decode_manifest_wire(bytes: &[u8]) -> NexusResult<SignedEncryptedManifest> {
    if bytes.len() < 4 || &bytes[0..4] != MANIFEST_WIRE_MAGIC {
        return Err(corrupt("invalid NXM1 manifest magic"));
    }
    let mut pos = 4usize;
    let read_str = |pos: &mut usize| -> NexusResult<String> {
        let end_len = pos.checked_add(4).ok_or_else(|| corrupt("len overflow"))?;
        if end_len > bytes.len() {
            return Err(corrupt("truncated string len"));
        }
        let len = u32::from_le_bytes([
            bytes[*pos],
            bytes[*pos + 1],
            bytes[*pos + 2],
            bytes[*pos + 3],
        ]) as usize;
        *pos = end_len;
        let end = pos
            .checked_add(len)
            .ok_or_else(|| corrupt("str overflow"))?;
        if end > bytes.len() {
            return Err(corrupt("truncated string"));
        }
        let s = std::str::from_utf8(&bytes[*pos..end])
            .map_err(|_| corrupt("invalid utf-8 in manifest header"))?
            .to_owned();
        *pos = end;
        Ok(s)
    };

    let opaque_file_id = read_str(&mut pos)?;
    let root_id = read_str(&mut pos)?;
    let device_id = read_str(&mut pos)?;
    if pos + 12 > bytes.len() {
        return Err(corrupt("truncated manifest version/env len"));
    }
    let version = u64::from_le_bytes([
        bytes[pos],
        bytes[pos + 1],
        bytes[pos + 2],
        bytes[pos + 3],
        bytes[pos + 4],
        bytes[pos + 5],
        bytes[pos + 6],
        bytes[pos + 7],
    ]);
    pos += 8;
    let env_len =
        u32::from_le_bytes([bytes[pos], bytes[pos + 1], bytes[pos + 2], bytes[pos + 3]]) as usize;
    pos += 4;
    let env_end = pos
        .checked_add(env_len)
        .ok_or_else(|| corrupt("env overflow"))?;
    if env_end + 64 != bytes.len() {
        return Err(corrupt("unexpected manifest trailing length"));
    }
    let encrypted_meta = EncryptedEnvelope::from_bytes(&bytes[pos..env_end])?;
    let mut sig_bytes = [0u8; 64];
    sig_bytes.copy_from_slice(&bytes[env_end..env_end + 64]);

    Ok(SignedEncryptedManifest {
        opaque_file_id,
        root_id,
        device_id,
        version,
        encrypted_meta,
        signature: DeviceSignature(sig_bytes),
    })
}

fn validate_relay_id(id: &str, field: &str) -> NexusResult<()> {
    if id.is_empty()
        || id.len() > 128
        || id == "."
        || id == ".."
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("unsafe or empty relay {field}: '{id}'"),
            false,
        ));
    }
    Ok(())
}

fn atomic_write_file(target: &Path, bytes: &[u8]) -> NexusResult<()> {
    let parent = target
        .parent()
        .ok_or_else(|| corrupt("missing parent dir"))?;
    let name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("blob");
    let tmp = parent.join(format!(".{name}.tmp.{}", std::process::id()));
    let write_res = (|| -> std::io::Result<()> {
        let mut f = File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        Ok(())
    })();
    if let Err(e) = write_res {
        let _ = fs::remove_file(&tmp);
        return Err(io_err(e));
    }
    fs::rename(&tmp, target).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        io_err(e)
    })
}

fn to_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0F) as usize] as char);
    }
    out
}

fn corrupt(msg: &str) -> NexusError {
    NexusError::new(NexusErrorCode::CorruptData, msg, false)
}

fn io_err(e: std::io::Error) -> NexusError {
    NexusError::new(
        NexusErrorCode::Internal,
        format!("disk relay I/O: {e}"),
        false,
    )
}
