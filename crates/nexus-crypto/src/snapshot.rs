//! Pure-Rust encrypted snapshot backup/restore envelope (`NXBK` v1, `GA-03`).
//!
//! Reuses audited `Argon2id` + `XChaCha20-Poly1305` (`NXE1`) + `ZeroizeOnDrop` [`KeyBytes`].
//! Header parameters (`version`, `Argon2Params`, `salt`) are bound directly into AEAD AAD so
//! KDF downgrade or metadata tampering fails authentication immediately.
//!
//! Honest scope: protects exported database/index backups and portable sync archives at rest.
//! Live on-disk SQLite page encryption (`DEBT-017`) remains tracked in `ADR-006`.

use crate::aead::{EncryptedEnvelope, open_aead, seal_aead};
use crate::keys::{Argon2Params, derive_key_argon2id, generate_salt_16};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

/// Magic prefix identifying NEXUS encrypted snapshot backup files.
pub const SNAPSHOT_MAGIC: &[u8; 4] = b"NXBK";

/// Current encrypted snapshot binary format version.
pub const SNAPSHOT_VERSION: u8 = 1;

/// Maximum plaintext or ciphertext snapshot payload accepted (`64 MiB`).
pub const MAX_SNAPSHOT_BYTES: usize = 64 * 1024 * 1024;

/// Fixed header byte length: `magic(4) + version(1) + mem(4) + iter(4) + par(4) + salt(16)`.
const SNAPSHOT_HEADER_LEN: usize = 4 + 1 + 4 + 4 + 4 + 16;

/// Domain-separation prefix bound into AEAD associated data alongside the raw header.
const SNAPSHOT_AAD_DOMAIN: &[u8] = b"nexus:db-snapshot:v1:";

fn build_aad(header: &[u8]) -> Vec<u8> {
    let mut aad = Vec::with_capacity(SNAPSHOT_AAD_DOMAIN.len() + header.len());
    aad.extend_from_slice(SNAPSHOT_AAD_DOMAIN);
    aad.extend_from_slice(header);
    aad
}

/// Encrypt `plaintext` into a self-contained `NXBK` v1 snapshot archive using `passphrase`.
pub fn seal_snapshot(
    plaintext: &[u8],
    passphrase: &[u8],
    kdf_params: Argon2Params,
) -> NexusResult<Vec<u8>> {
    if plaintext.len() > MAX_SNAPSHOT_BYTES {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!(
                "snapshot plaintext exceeds {MAX_SNAPSHOT_BYTES} byte limit ({} bytes)",
                plaintext.len()
            ),
            false,
        ));
    }
    if passphrase.is_empty() {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "snapshot passphrase must not be empty",
            false,
        ));
    }
    let salt = generate_salt_16()?;
    let key = derive_key_argon2id(passphrase, &salt, kdf_params)?;

    let mut header = [0u8; SNAPSHOT_HEADER_LEN];
    header[0..4].copy_from_slice(SNAPSHOT_MAGIC);
    header[4] = SNAPSHOT_VERSION;
    header[5..9].copy_from_slice(&kdf_params.memory_kib.to_le_bytes());
    header[9..13].copy_from_slice(&kdf_params.iterations.to_le_bytes());
    header[13..17].copy_from_slice(&kdf_params.parallelism.to_le_bytes());
    header[17..33].copy_from_slice(&salt);

    let aad = build_aad(&header);
    let envelope = seal_aead(&key, plaintext, &aad)?;
    let env_bytes = envelope.to_bytes();

    let mut out = Vec::with_capacity(SNAPSHOT_HEADER_LEN + env_bytes.len());
    out.extend_from_slice(&header);
    out.extend_from_slice(&env_bytes);
    Ok(out)
}

/// Authenticate and decrypt an `NXBK` v1 snapshot archive using `passphrase`.
pub fn open_snapshot(blob: &[u8], passphrase: &[u8]) -> NexusResult<Vec<u8>> {
    if blob.len() > MAX_SNAPSHOT_BYTES + 256 {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            "encrypted snapshot exceeds maximum allowed size",
            false,
        ));
    }
    if blob.len() < SNAPSHOT_HEADER_LEN + 4 + 1 + 24 + 16 {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "encrypted snapshot truncated",
            false,
        ));
    }
    if &blob[0..4] != SNAPSHOT_MAGIC {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "invalid encrypted snapshot magic",
            false,
        ));
    }
    if blob[4] != SNAPSHOT_VERSION {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            format!("unsupported encrypted snapshot version: {}", blob[4]),
            false,
        ));
    }
    if passphrase.is_empty() {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "snapshot passphrase must not be empty",
            false,
        ));
    }

    let header = &blob[..SNAPSHOT_HEADER_LEN];
    let memory_kib = u32::from_le_bytes([blob[5], blob[6], blob[7], blob[8]]);
    let iterations = u32::from_le_bytes([blob[9], blob[10], blob[11], blob[12]]);
    let parallelism = u32::from_le_bytes([blob[13], blob[14], blob[15], blob[16]]);
    let salt = &blob[17..33];

    let kdf_params = Argon2Params {
        memory_kib,
        iterations,
        parallelism,
    };
    let key = derive_key_argon2id(passphrase, salt, kdf_params)?;
    let envelope = EncryptedEnvelope::from_bytes(&blob[SNAPSHOT_HEADER_LEN..])?;
    let aad = build_aad(header);
    open_aead(&key, &envelope, &aad)
}
