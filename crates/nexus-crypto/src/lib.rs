//! NEXUS Layer 1 module `crypto` — audited AEAD, Argon2id KDF, key wrapping & Ed25519 identity.

pub mod aead;
pub mod identity;
pub mod keys;
pub mod snapshot;
pub mod vault;

pub use aead::{
    ENVELOPE_MAGIC, ENVELOPE_VERSION, EncryptedEnvelope, open_aead, seal_aead, unwrap_root_key,
    wrap_root_key,
};
pub use identity::{
    DeviceKeypair, DevicePublicKey, DeviceSignature, RECOVERY_WARNING, verify_device_signature,
};
pub use keys::{
    Argon2Params, KeyBytes, derive_key_argon2id, generate_nonce_24, generate_random_key,
    generate_salt_16, sha256_bytes,
};
pub use snapshot::{
    MAX_SNAPSHOT_BYTES, SNAPSHOT_MAGIC, SNAPSHOT_VERSION, open_snapshot, seal_snapshot,
};
pub use vault::{
    KeyLifecycleState, OsKeystore, UnavailableKeystore, VaultEnvelope, best_effort_wipe_file,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "crypto";

/// Architectural DAG layer (1 = infrastructure/crypto/storage/jobs).
pub const MODULE_LAYER: u8 = 1;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "crypto");
        assert_eq!(MODULE_LAYER, 1);
    }
}
