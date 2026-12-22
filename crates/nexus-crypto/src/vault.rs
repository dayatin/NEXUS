//! Key lifecycle vault envelopes, honest `OsKeystore` adapter trait & best-effort secure wipe (`S8-P8.1-01`).
//!
//! Security invariants:
//! - Uses audited `Argon2id` + `XChaCha20-Poly1305` + `ZeroizeOnDrop` `KeyBytes`.
//! - Binds `key_id` and `version` into AEAD associated data (AAD) so envelopes cannot be swapped.
//! - Zero fake OS keystore claims: [`UnavailableKeystore`] honestly returns `ModelUnavailable`
//!   until platform-native keyring adapters (`keyring`/DPAPI/Keychain/SecretService) are linked.
//! - Zero plaintext key logging; all `Debug` formatting on keys stays redacted.

use crate::aead::{EncryptedEnvelope, open_aead, seal_aead};
use crate::keys::{Argon2Params, KeyBytes, derive_key_argon2id, generate_salt_16};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

/// Lifecycle state for a wrapped data-encryption key (DEK).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyLifecycleState {
    /// Active key eligible for wrap/unwrap operations.
    Active,
    /// Superseded by a newer envelope version (may still decrypt legacy data until retired).
    Rotated,
    /// Explicitly revoked — future unwraps are denied.
    Revoked,
}

/// Versioned, AAD-bound `Argon2id` + `XChaCha20-Poly1305` wrapped DEK envelope.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VaultEnvelope {
    /// Logical key identifier (e.g. `backup-vault-primary`).
    pub key_id: String,
    /// Monotonically increasing key version (`1`, `2`, ...).
    pub version: u32,
    /// Per-envelope 128-bit CSPRNG Argon2id salt.
    pub salt: [u8; 16],
    /// Argon2id cost parameters used to derive the KEK.
    pub kdf_params: Argon2Params,
    /// Lifecycle state governing unwrap eligibility.
    pub state: KeyLifecycleState,
    /// Wrapped 32-byte DEK bound to `key_id` + `version` AAD.
    pub wrapped_dek: EncryptedEnvelope,
}

impl VaultEnvelope {
    /// Seal `dek` under a passphrase-derived KEK, binding `key_id` and `version` in AAD.
    pub fn seal_dek(
        key_id: impl Into<String>,
        version: u32,
        passphrase: &[u8],
        dek: &KeyBytes,
        kdf_params: Argon2Params,
    ) -> NexusResult<Self> {
        let key_id = key_id.into();
        if key_id.trim().is_empty() || version == 0 {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "key_id must be non-empty and version must be >= 1",
                false,
            ));
        }
        let salt = generate_salt_16()?;
        let kek = derive_key_argon2id(passphrase, &salt, kdf_params)?;
        let aad = vault_aad(&key_id, version);
        let wrapped_dek = seal_aead(&kek, dek.as_bytes(), aad.as_bytes())?;
        Ok(Self {
            key_id,
            version,
            salt,
            kdf_params,
            state: KeyLifecycleState::Active,
            wrapped_dek,
        })
    }

    /// Unwrap the DEK, verifying lifecycle state, passphrase, and exact `(key_id, version)` AAD.
    pub fn unwrap_dek(&self, passphrase: &[u8]) -> NexusResult<KeyBytes> {
        if self.state == KeyLifecycleState::Revoked {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("key '{}' v{} has been revoked", self.key_id, self.version),
                false,
            ));
        }
        let kek = derive_key_argon2id(passphrase, &self.salt, self.kdf_params)?;
        let aad = vault_aad(&self.key_id, self.version);
        let raw = open_aead(&kek, &self.wrapped_dek, aad.as_bytes())?;
        let bytes: [u8; 32] = raw.try_into().map_err(|_| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "unwrapped vault DEK has unexpected length",
                false,
            )
        })?;
        Ok(KeyBytes::from_bytes(bytes))
    }

    /// Re-wrap the same underlying DEK under `new_passphrase` and `version + 1`, marking `self` rotated.
    pub fn rotate(
        &mut self,
        current_passphrase: &[u8],
        new_passphrase: &[u8],
        new_kdf_params: Argon2Params,
    ) -> NexusResult<Self> {
        let next_version = self.version.checked_add(1).ok_or_else(|| {
            NexusError::new(NexusErrorCode::ResourceLimit, "key version overflow", false)
        })?;
        let dek = self.unwrap_dek(current_passphrase)?;
        let next = Self::seal_dek(
            self.key_id.clone(),
            next_version,
            new_passphrase,
            &dek,
            new_kdf_params,
        )?;
        self.state = KeyLifecycleState::Rotated;
        Ok(next)
    }

    /// Immediately revoke this envelope so future unwrap calls are denied.
    pub fn revoke(&mut self) {
        self.state = KeyLifecycleState::Revoked;
    }
}

fn vault_aad(key_id: &str, version: u32) -> String {
    format!("nexus:vault-dek:v1:{key_id}:{version}")
}

/// Platform-neutral OS keystore boundary (DPAPI, macOS Keychain, Linux Secret Service, Android/iOS Keystore).
pub trait OsKeystore: Send + Sync {
    /// Store a secret under `service`/`account`.
    fn store_secret(&self, service: &str, account: &str, secret: &[u8]) -> NexusResult<()>;

    /// Load a stored secret for `service`/`account`.
    fn load_secret(&self, service: &str, account: &str) -> NexusResult<Vec<u8>>;

    /// Delete a stored secret for `service`/`account`.
    fn delete_secret(&self, service: &str, account: &str) -> NexusResult<()>;
}

/// Honest fallback used when no platform-native OS keystore crate is linked (`DEBT-017`).
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableKeystore;

impl UnavailableKeystore {
    fn err() -> NexusError {
        NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "OS keystore adapter not linked in this build (requires explicit platform keyring approval)",
            false,
        )
    }
}

impl OsKeystore for UnavailableKeystore {
    fn store_secret(&self, _service: &str, _account: &str, _secret: &[u8]) -> NexusResult<()> {
        Err(Self::err())
    }

    fn load_secret(&self, _service: &str, _account: &str) -> NexusResult<Vec<u8>> {
        Err(Self::err())
    }

    fn delete_secret(&self, _service: &str, _account: &str) -> NexusResult<()> {
        Err(Self::err())
    }
}

/// Best-effort secure file cleanup: overwrite contents with zeroes, `sync_all`, and unlink.
///
/// Note: on SSD/NVMe flash or copy-on-write filesystems, physical wear-leveling blocks may retain
/// prior copies — full-disk encryption or per-file AEAD encryption remains essential.
pub fn best_effort_wipe_file(path: &Path) -> NexusResult<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .open(path)
        .map_err(|e| NexusError::new(NexusErrorCode::NotFound, format!("wipe open: {e}"), false))?;
    let len = file
        .metadata()
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, format!("wipe stat: {e}"), false))?
        .len();
    file.seek(SeekFrom::Start(0))
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, format!("wipe seek: {e}"), false))?;
    const CHUNK: [u8; 4096] = [0u8; 4096];
    let mut remaining = len;
    while remaining > 0 {
        let to_write = remaining.min(CHUNK.len() as u64) as usize;
        file.write_all(&CHUNK[..to_write]).map_err(|e| {
            NexusError::new(NexusErrorCode::Internal, format!("wipe write: {e}"), false)
        })?;
        remaining -= to_write as u64;
    }
    file.sync_all()
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, format!("wipe sync: {e}"), false))?;
    drop(file);
    fs::remove_file(path)
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, format!("wipe unlink: {e}"), false))
}
