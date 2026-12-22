//! Client-side chunked AEAD encryption & signed encrypted metadata manifests (`FR-SYNC-01/02`).

use crate::devices::DeviceRegistry;
use nexus_crypto::{
    DeviceKeypair, DeviceSignature, EncryptedEnvelope, KeyBytes, open_aead, seal_aead, sha256_bytes,
};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use serde::{Deserialize, Serialize};

/// Default maximum chunk size (4 MiB per `SECURITY_PRIVACY_SYNC_SPEC.md`).
pub const DEFAULT_SYNC_CHUNK_BYTES: usize = 4 * 1024 * 1024;

/// Single AEAD-encrypted file chunk transmitted to the zero-knowledge relay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncryptedChunk {
    /// SHA-256 digest of the **plaintext** chunk (used inside AAD and local verification).
    /// Note: relay indexes by `chunk_id` (opaque hash of ciphertext/keyed id) to avoid leakage.
    pub chunk_id: [u8; 32],
    /// 0-based position inside the file.
    pub chunk_index: u32,
    /// Authenticated `XChaCha20-Poly1305` envelope.
    pub envelope: EncryptedEnvelope,
}

/// Sensitive file metadata kept **strictly inside** the AEAD-encrypted manifest envelope.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestMetadata {
    /// Root-relative path (never exposed in plaintext to sync server).
    pub rel_path: String,
    /// Total plaintext byte length.
    pub size_bytes: u64,
    /// File modification timestamp in Unix milliseconds.
    pub mtime_ms: i64,
    /// SHA-256 digest of the full plaintext file.
    pub content_hash: [u8; 32],
    /// Ordered list of chunk IDs referencing encrypted chunks on the relay.
    pub chunk_ids: Vec<[u8; 32]>,
    /// User/rule tags (encrypted; never visible to server).
    pub tags: Vec<String>,
    /// Monotonic manifest version number.
    pub version: u64,
}

/// Wire manifest stored on the zero-knowledge relay (no plaintext filenames, paths, or tags).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedEncryptedManifest {
    /// Opaque server-side file key (not derived from plaintext path!).
    pub opaque_file_id: String,
    /// Synced storage root ID.
    pub root_id: String,
    /// Device ID that signed this manifest.
    pub device_id: String,
    /// Monotonic version counter.
    pub version: u64,
    /// AEAD-encrypted [`ManifestMetadata`] JSON bytes.
    pub encrypted_meta: EncryptedEnvelope,
    /// Ed25519 signature over canonical header + encrypted envelope bytes.
    pub signature: DeviceSignature,
}

fn chunk_aad(root_id: &str, chunk_index: u32, version: u64) -> Vec<u8> {
    format!("nexus:sync-chunk:v1:{root_id}:{chunk_index}:{version}").into_bytes()
}

fn manifest_aad(opaque_file_id: &str, root_id: &str, version: u64) -> Vec<u8> {
    format!("nexus:sync-manifest:v1:{root_id}:{opaque_file_id}:{version}").into_bytes()
}

fn manifest_signing_bytes(
    opaque_file_id: &str,
    root_id: &str,
    device_id: &str,
    version: u64,
    encrypted_meta: &EncryptedEnvelope,
) -> Vec<u8> {
    let mut buf = Vec::with_capacity(128 + encrypted_meta.ciphertext.len());
    buf.extend_from_slice(b"NXSM1");
    for s in [opaque_file_id, root_id, device_id] {
        buf.extend_from_slice(&(s.len() as u32).to_le_bytes());
        buf.extend_from_slice(s.as_bytes());
    }
    buf.extend_from_slice(&version.to_le_bytes());
    let wire = encrypted_meta.to_bytes();
    buf.extend_from_slice(&(wire.len() as u64).to_le_bytes());
    buf.extend_from_slice(&wire);
    buf
}

/// Split `plaintext` into bounded chunks and encrypt each with `root_key` + positional AAD.
pub fn encrypt_file_chunks(
    root_key: &KeyBytes,
    root_id: &str,
    plaintext: &[u8],
    chunk_size: usize,
    version: u64,
) -> NexusResult<Vec<EncryptedChunk>> {
    if chunk_size == 0 {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "chunk_size must be > 0",
            false,
        ));
    }
    let mut out = Vec::new();
    let slices: Vec<&[u8]> = if plaintext.is_empty() {
        vec![&[]]
    } else {
        plaintext.chunks(chunk_size).collect()
    };
    for (idx, chunk) in slices.into_iter().enumerate() {
        let chunk_index = u32::try_from(idx).map_err(|_| {
            NexusError::new(
                NexusErrorCode::ResourceLimit,
                "chunk index overflows u32",
                false,
            )
        })?;
        let aad = chunk_aad(root_id, chunk_index, version);
        let envelope = seal_aead(root_key, chunk, &aad)?;
        // Opaque chunk ID hashes the ciphertext envelope so identical plaintext blocks don't leak equality.
        let chunk_id = sha256_bytes(&envelope.to_bytes());
        out.push(EncryptedChunk {
            chunk_id,
            chunk_index,
            envelope,
        });
    }
    Ok(out)
}

/// Decrypt and verify an ordered sequence of [`EncryptedChunk`]s back into plaintext bytes.
pub fn decrypt_file_chunks(
    root_key: &KeyBytes,
    root_id: &str,
    chunks: &[EncryptedChunk],
    expected_content_hash: &[u8; 32],
    version: u64,
) -> NexusResult<Vec<u8>> {
    let mut plain = Vec::new();
    for (expected_idx, chunk) in chunks.iter().enumerate() {
        if chunk.chunk_index as usize != expected_idx {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "encrypted chunk order mismatch",
                false,
            ));
        }
        let actual_id = sha256_bytes(&chunk.envelope.to_bytes());
        if actual_id != chunk.chunk_id {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "encrypted chunk digest mismatch",
                false,
            ));
        }
        let aad = chunk_aad(root_id, chunk.chunk_index, version);
        let bytes = open_aead(root_key, &chunk.envelope, &aad)?;
        plain.extend_from_slice(&bytes);
    }
    let full_hash = sha256_bytes(&plain);
    if &full_hash != expected_content_hash {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "reassembled plaintext SHA-256 mismatch",
            false,
        ));
    }
    Ok(plain)
}

/// Encrypt [`ManifestMetadata`] with `root_key` and sign the wire manifest with `keypair`.
pub fn seal_signed_manifest(
    root_key: &KeyBytes,
    keypair: &DeviceKeypair,
    device_id: impl Into<String>,
    opaque_file_id: impl Into<String>,
    root_id: impl Into<String>,
    meta: &ManifestMetadata,
) -> NexusResult<SignedEncryptedManifest> {
    let device_id = device_id.into();
    let opaque_file_id = opaque_file_id.into();
    let root_id = root_id.into();
    let json = serde_json::to_vec(meta).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot serialize manifest metadata: {e}"),
            false,
        )
    })?;
    let aad = manifest_aad(&opaque_file_id, &root_id, meta.version);
    let encrypted_meta = seal_aead(root_key, &json, &aad)?;
    let to_sign = manifest_signing_bytes(
        &opaque_file_id,
        &root_id,
        &device_id,
        meta.version,
        &encrypted_meta,
    );
    let signature = keypair.sign(&to_sign);
    Ok(SignedEncryptedManifest {
        opaque_file_id,
        root_id,
        device_id,
        version: meta.version,
        encrypted_meta,
        signature,
    })
}

/// Verify active device Ed25519 signature **before** decrypting [`ManifestMetadata`].
pub fn open_signed_manifest(
    registry: &DeviceRegistry,
    root_key: &KeyBytes,
    manifest: &SignedEncryptedManifest,
) -> NexusResult<ManifestMetadata> {
    let to_verify = manifest_signing_bytes(
        &manifest.opaque_file_id,
        &manifest.root_id,
        &manifest.device_id,
        manifest.version,
        &manifest.encrypted_meta,
    );
    registry.verify_active_signature(&manifest.device_id, &to_verify, &manifest.signature)?;
    let aad = manifest_aad(
        &manifest.opaque_file_id,
        &manifest.root_id,
        manifest.version,
    );
    let plain_json = open_aead(root_key, &manifest.encrypted_meta, &aad)?;
    let meta: ManifestMetadata = serde_json::from_slice(&plain_json).map_err(|e| {
        NexusError::new(
            NexusErrorCode::CorruptData,
            format!("corrupt decrypted manifest JSON: {e}"),
            false,
        )
    })?;
    if meta.version != manifest.version {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "manifest version mismatch between header and encrypted payload",
            false,
        ));
    }
    Ok(meta)
}
