//! Zero-knowledge relay transport trait, in-memory test relay & resumable selective-sync push.

use crate::devices::DeviceRegistry;
use crate::protocol::{
    EncryptedChunk, ManifestMetadata, SignedEncryptedManifest, encrypt_file_chunks,
    seal_signed_manifest,
};
use nexus_crypto::{DeviceKeypair, KeyBytes, sha256_bytes};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::collections::HashMap;

/// Abstract transport talking to a zero-knowledge self-hosted sync relay.
pub trait SyncTransport: Send + Sync {
    /// Return `true` if encrypted chunk `chunk_id` is already stored remotely (resumable upload).
    fn has_chunk(&self, chunk_id: &[u8; 32]) -> bool;

    /// Upload an encrypted chunk (never plaintext).
    fn put_chunk(&mut self, chunk: EncryptedChunk) -> NexusResult<()>;

    /// Fetch an encrypted chunk by its opaque ID.
    fn get_chunk(&self, chunk_id: &[u8; 32]) -> Option<EncryptedChunk>;

    /// Upload a signed, encrypted manifest.
    fn put_manifest(&mut self, manifest: SignedEncryptedManifest) -> NexusResult<()>;

    /// List all stored manifests for `root_id`.
    fn list_manifests(&self, root_id: &str) -> Vec<SignedEncryptedManifest>;
}

/// Pure-Rust zero-knowledge in-memory relay for offline verification & integration testing.
#[derive(Clone, Debug, Default)]
pub struct InMemoryRelay {
    chunks: HashMap<[u8; 32], EncryptedChunk>,
    manifests: HashMap<(String, String), SignedEncryptedManifest>,
}

impl InMemoryRelay {
    /// Create an empty relay.
    pub fn new() -> Self {
        Self::default()
    }

    /// Total number of encrypted chunks currently stored on the relay.
    pub fn chunk_count(&self) -> usize {
        self.chunks.len()
    }

    /// Total number of manifests currently stored on the relay.
    pub fn manifest_count(&self) -> usize {
        self.manifests.len()
    }

    /// Inspect raw server-visible bytes (used by tests to prove zero plaintext leakage).
    pub fn dump_server_visible_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        for c in self.chunks.values() {
            out.extend_from_slice(&c.envelope.ciphertext);
        }
        for m in self.manifests.values() {
            out.extend_from_slice(m.opaque_file_id.as_bytes());
            out.extend_from_slice(m.root_id.as_bytes());
            out.extend_from_slice(m.device_id.as_bytes());
            out.extend_from_slice(&m.encrypted_meta.ciphertext);
        }
        out
    }
}

impl SyncTransport for InMemoryRelay {
    fn has_chunk(&self, chunk_id: &[u8; 32]) -> bool {
        self.chunks.contains_key(chunk_id)
    }

    fn put_chunk(&mut self, chunk: EncryptedChunk) -> NexusResult<()> {
        self.chunks.insert(chunk.chunk_id, chunk);
        Ok(())
    }

    fn get_chunk(&self, chunk_id: &[u8; 32]) -> Option<EncryptedChunk> {
        self.chunks.get(chunk_id).cloned()
    }

    fn put_manifest(&mut self, manifest: SignedEncryptedManifest) -> NexusResult<()> {
        self.manifests.insert(
            (manifest.root_id.clone(), manifest.opaque_file_id.clone()),
            manifest,
        );
        Ok(())
    }

    fn list_manifests(&self, root_id: &str) -> Vec<SignedEncryptedManifest> {
        self.manifests
            .values()
            .filter(|m| m.root_id == root_id)
            .cloned()
            .collect()
    }
}

/// Parameters for [`push_file_if_enabled`].
pub struct PushFileRequest<'a> {
    /// Selective-sync opt-in flag from `storage_roots.sync_enabled`.
    pub sync_enabled: bool,
    /// Storage root ID.
    pub root_id: &'a str,
    /// Opaque server file key (must not embed plaintext path).
    pub opaque_file_id: &'a str,
    /// Plaintext root-relative path (stored strictly inside AEAD manifest).
    pub rel_path: &'a str,
    /// File modification timestamp in Unix milliseconds.
    pub mtime_ms: i64,
    /// File tags (encrypted inside manifest).
    pub tags: Vec<String>,
    /// Monotonic version counter.
    pub version: u64,
    /// Raw plaintext file bytes.
    pub plaintext: &'a [u8],
    /// Maximum chunk size in bytes.
    pub chunk_size: usize,
    /// Signing device ID.
    pub device_id: &'a str,
}

/// Summary returned by [`push_file_if_enabled`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PushSummary {
    /// Number of encrypted chunks uploaded during this call.
    pub chunks_uploaded: usize,
    /// Number of chunks skipped because they already existed remotely (resumable transfer).
    pub chunks_skipped: usize,
    /// Full plaintext SHA-256 content hash.
    pub content_hash: [u8; 32],
}

/// Encrypt, sign, and resumable-upload a file only when selective sync is enabled and device is active.
pub fn push_file_if_enabled<T: SyncTransport>(
    transport: &mut T,
    registry: &DeviceRegistry,
    root_key: &KeyBytes,
    keypair: &DeviceKeypair,
    req: &PushFileRequest<'_>,
) -> NexusResult<PushSummary> {
    if !req.sync_enabled {
        return Err(NexusError::new(
            NexusErrorCode::PermissionDenied,
            format!("selective sync is disabled for root '{}'", req.root_id),
            false,
        ));
    }
    // Verify pushing device is active and matches keypair before encrypting/uploading anything.
    let probe = b"nexus:sync-device-check";
    let probe_sig = keypair.sign(probe);
    registry.verify_active_signature(req.device_id, probe, &probe_sig)?;

    let chunks = encrypt_file_chunks(
        root_key,
        req.root_id,
        req.plaintext,
        req.chunk_size,
        req.version,
    )?;
    let mut chunk_ids = Vec::with_capacity(chunks.len());
    let mut uploaded = 0usize;
    let mut skipped = 0usize;

    for chunk in chunks {
        chunk_ids.push(chunk.chunk_id);
        if transport.has_chunk(&chunk.chunk_id) {
            skipped += 1;
        } else {
            transport.put_chunk(chunk)?;
            uploaded += 1;
        }
    }

    let content_hash = sha256_bytes(req.plaintext);
    let meta = ManifestMetadata {
        rel_path: req.rel_path.to_owned(),
        size_bytes: req.plaintext.len() as u64,
        mtime_ms: req.mtime_ms,
        content_hash,
        chunk_ids,
        tags: req.tags.clone(),
        version: req.version,
    };
    let manifest = seal_signed_manifest(
        root_key,
        keypair,
        req.device_id,
        req.opaque_file_id,
        req.root_id,
        &meta,
    )?;
    transport.put_manifest(manifest)?;

    Ok(PushSummary {
        chunks_uploaded: uploaded,
        chunks_skipped: skipped,
        content_hash,
    })
}
