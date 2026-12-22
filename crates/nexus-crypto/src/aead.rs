//! `XChaCha20-Poly1305` AEAD envelope encryption and AAD-bound root-key wrapping.

use crate::keys::{KeyBytes, generate_nonce_24};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

/// Magic prefix identifying NEXUS `XChaCha20-Poly1305` encrypted envelopes.
pub const ENVELOPE_MAGIC: &[u8; 4] = b"NXE1";

/// Current encrypted envelope format version.
pub const ENVELOPE_VERSION: u8 = 1;

/// Minimum serialized envelope header size (`magic` + `version` + `nonce`).
const ENVELOPE_HEADER_LEN: usize = 4 + 1 + 24;

/// Authenticated encrypted envelope carrying a unique 192-bit nonce and AEAD ciphertext + tag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncryptedEnvelope {
    /// Format version (`ENVELOPE_VERSION`).
    pub version: u8,
    /// Unique 24-byte CSPRNG nonce.
    pub nonce: [u8; 24],
    /// Ciphertext including 16-byte Poly1305 authentication tag.
    pub ciphertext: Vec<u8>,
}

impl EncryptedEnvelope {
    /// Serialize into canonical `NXE1` binary wire format.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(ENVELOPE_HEADER_LEN + self.ciphertext.len());
        out.extend_from_slice(ENVELOPE_MAGIC);
        out.push(self.version);
        out.extend_from_slice(&self.nonce);
        out.extend_from_slice(&self.ciphertext);
        out
    }

    /// Parse an `NXE1` binary envelope (authentication is verified by [`open_aead`]).
    pub fn from_bytes(bytes: &[u8]) -> NexusResult<Self> {
        if bytes.len() < ENVELOPE_HEADER_LEN + 16 {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "encrypted envelope truncated",
                false,
            ));
        }
        if &bytes[..4] != ENVELOPE_MAGIC {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "invalid encrypted envelope magic",
                false,
            ));
        }
        if bytes[4] != ENVELOPE_VERSION {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                format!("unsupported encrypted envelope version: {}", bytes[4]),
                false,
            ));
        }
        let mut nonce = [0u8; 24];
        nonce.copy_from_slice(&bytes[5..ENVELOPE_HEADER_LEN]);
        Ok(Self {
            version: bytes[4],
            nonce,
            ciphertext: bytes[ENVELOPE_HEADER_LEN..].to_vec(),
        })
    }
}

/// Encrypt `plaintext` with `key` and mandatory associated data `aad` (`XChaCha20-Poly1305`).
pub fn seal_aead(key: &KeyBytes, plaintext: &[u8], aad: &[u8]) -> NexusResult<EncryptedEnvelope> {
    let nonce_bytes = generate_nonce_24()?;
    let cipher = XChaCha20Poly1305::new(key.as_bytes().into());
    let nonce = XNonce::from(nonce_bytes);
    let ciphertext = cipher
        .encrypt(
            &nonce,
            Payload {
                msg: plaintext,
                aad,
            },
        )
        .map_err(|_| NexusError::new(NexusErrorCode::Internal, "AEAD encryption failed", false))?;
    Ok(EncryptedEnvelope {
        version: ENVELOPE_VERSION,
        nonce: nonce_bytes,
        ciphertext,
    })
}

/// Decrypt and authenticate `envelope` with `key` and exact matching `aad`.
pub fn open_aead(key: &KeyBytes, envelope: &EncryptedEnvelope, aad: &[u8]) -> NexusResult<Vec<u8>> {
    if envelope.version != ENVELOPE_VERSION {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            format!("unsupported envelope version: {}", envelope.version),
            false,
        ));
    }
    let cipher = XChaCha20Poly1305::new(key.as_bytes().into());
    let nonce = XNonce::from(envelope.nonce);
    cipher
        .decrypt(
            &nonce,
            Payload {
                msg: &envelope.ciphertext,
                aad,
            },
        )
        .map_err(|_| {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                "AEAD authentication failed (wrong key, tampered data, or mismatched AAD)",
                false,
            )
        })
}

/// Wrap a per-root 256-bit `root_key` under `wrapping_key`, binding `root_id` in AAD.
pub fn wrap_root_key(
    wrapping_key: &KeyBytes,
    root_key: &KeyBytes,
    root_id: &str,
) -> NexusResult<EncryptedEnvelope> {
    let aad = format!("nexus:root-key-wrap:v1:{root_id}");
    seal_aead(wrapping_key, root_key.as_bytes(), aad.as_bytes())
}

/// Unwrap a per-root 256-bit `root_key`, verifying the exact `root_id` AAD binding.
pub fn unwrap_root_key(
    wrapping_key: &KeyBytes,
    wrapped: &EncryptedEnvelope,
    root_id: &str,
) -> NexusResult<KeyBytes> {
    let aad = format!("nexus:root-key-wrap:v1:{root_id}");
    let raw = open_aead(wrapping_key, wrapped, aad.as_bytes())?;
    let bytes: [u8; 32] = raw.try_into().map_err(|_| {
        NexusError::new(
            NexusErrorCode::CorruptData,
            "unwrapped root key has unexpected length",
            false,
        )
    })?;
    Ok(KeyBytes::from_bytes(bytes))
}
