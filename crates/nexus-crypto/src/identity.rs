//! Ed25519 device identity signing keys and honest key-loss warning (`EC-18`).

use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fmt;

/// Honest warning surfaced during E2E sync/encryption setup (`EC-18`).
pub const RECOVERY_WARNING: &str = "NEXUS uses client-controlled end-to-end encryption. If you lose both your device keys and your recovery passphrase/backup, encrypted sync data cannot be reset or recovered.";

/// Public Ed25519 device verification key (safe to store in `sync_devices.public_key`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DevicePublicKey(pub [u8; 32]);

/// Detached Ed25519 signature over sync manifests or pairing challenges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeviceSignature(pub [u8; 64]);

/// Secret Ed25519 device identity keypair (secret bytes zeroized on drop by `ed25519-dalek`).
pub struct DeviceKeypair {
    signing: SigningKey,
}

impl DeviceKeypair {
    /// Generate a fresh Ed25519 device keypair using the OS CSPRNG.
    pub fn generate() -> NexusResult<Self> {
        let mut seed = [0u8; 32];
        getrandom::fill(&mut seed).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("OS CSPRNG failure generating device keypair: {e}"),
                false,
            )
        })?;
        let signing = SigningKey::from_bytes(&seed);
        zeroize::Zeroize::zeroize(&mut seed);
        Ok(Self { signing })
    }

    /// Reconstruct a keypair from a 32-byte Ed25519 secret seed.
    pub fn from_secret_seed(seed: [u8; 32]) -> Self {
        Self {
            signing: SigningKey::from_bytes(&seed),
        }
    }

    /// Return the corresponding public verification key.
    pub fn public_key(&self) -> DevicePublicKey {
        DevicePublicKey(self.signing.verifying_key().to_bytes())
    }

    /// Sign `message` with this device's Ed25519 key.
    pub fn sign(&self, message: &[u8]) -> DeviceSignature {
        DeviceSignature(self.signing.sign(message).to_bytes())
    }
}

impl fmt::Debug for DeviceKeypair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DeviceKeypair")
            .field("public_key", &self.public_key())
            .field("secret", &"[REDACTED]")
            .finish()
    }
}

/// Verify an Ed25519 `signature` over `message` against `public_key`.
pub fn verify_device_signature(
    public_key: &DevicePublicKey,
    message: &[u8],
    signature: &DeviceSignature,
) -> NexusResult<()> {
    let vk = VerifyingKey::from_bytes(&public_key.0).map_err(|_| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            "invalid Ed25519 public key",
            false,
        )
    })?;
    let sig = Signature::from_bytes(&signature.0);
    vk.verify(message, &sig).map_err(|_| {
        NexusError::new(
            NexusErrorCode::PermissionDenied,
            "invalid Ed25519 device signature",
            false,
        )
    })
}
