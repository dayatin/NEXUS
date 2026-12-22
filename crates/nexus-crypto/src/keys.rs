//! Zeroize-on-drop key material, CSPRNG helpers, Argon2id KDF, and SHA-256 content digests.

use argon2::{Algorithm, Argon2, Params, Version};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use sha2::{Digest, Sha256};
use std::fmt;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// 256-bit secret key buffer wiped automatically on drop with redacted `Debug` output.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct KeyBytes([u8; 32]);

impl KeyBytes {
    /// Wrap raw 32-byte key material.
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Borrow raw key bytes (keep scoped to crypto operations; never log or persist plaintext).
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Debug for KeyBytes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("KeyBytes([REDACTED])")
    }
}

/// Argon2id cost parameters for deriving a wrapping key from a user passphrase/recovery key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Argon2Params {
    /// Memory cost in KiB (production default: 65,536 KiB = 64 MiB).
    pub memory_kib: u32,
    /// Iteration count (production default: 3).
    pub iterations: u32,
    /// Parallelism lanes (production default: 1).
    pub parallelism: u32,
}

impl Argon2Params {
    /// Strong production interactive default (`64 MiB`, `t=3`, `p=1`).
    pub const INTERACTIVE: Self = Self {
        memory_kib: 64 * 1024,
        iterations: 3,
        parallelism: 1,
    };

    /// Lightweight parameters intended strictly for fast unit/integration tests.
    pub const TEST_FAST: Self = Self {
        memory_kib: 8 * 1024,
        iterations: 1,
        parallelism: 1,
    };
}

/// Generate a fresh 256-bit key from the OS CSPRNG (`getrandom`).
pub fn generate_random_key() -> NexusResult<KeyBytes> {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("OS CSPRNG failure: {e}"),
            false,
        )
    })?;
    Ok(KeyBytes::from_bytes(buf))
}

/// Generate a fresh 192-bit (24-byte) nonce for `XChaCha20-Poly1305` from the OS CSPRNG.
pub fn generate_nonce_24() -> NexusResult<[u8; 24]> {
    let mut buf = [0u8; 24];
    getrandom::fill(&mut buf).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("OS CSPRNG failure: {e}"),
            false,
        )
    })?;
    Ok(buf)
}

/// Generate a fresh 128-bit (16-byte) salt for Argon2id key derivation.
pub fn generate_salt_16() -> NexusResult<[u8; 16]> {
    let mut buf = [0u8; 16];
    getrandom::fill(&mut buf).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("OS CSPRNG failure: {e}"),
            false,
        )
    })?;
    Ok(buf)
}

/// Derive a 256-bit wrapping key from `passphrase` and `salt` via Argon2id.
pub fn derive_key_argon2id(
    passphrase: &[u8],
    salt: &[u8],
    params: Argon2Params,
) -> NexusResult<KeyBytes> {
    if passphrase.is_empty() {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "passphrase must not be empty",
            false,
        ));
    }
    if salt.len() < 8 {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "argon2id salt must be at least 8 bytes",
            false,
        ));
    }
    let a2_params = Params::new(
        params.memory_kib,
        params.iterations,
        params.parallelism,
        Some(32),
    )
    .map_err(|e| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid argon2id params: {e}"),
            false,
        )
    })?;
    let a2 = Argon2::new(Algorithm::Argon2id, Version::V0x13, a2_params);
    let mut out = [0u8; 32];
    a2.hash_password_into(passphrase, salt, &mut out)
        .map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("argon2id derivation failed: {e}"),
                false,
            )
        })?;
    Ok(KeyBytes::from_bytes(out))
}

/// Compute SHA-256 digest of an in-memory byte slice.
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}
