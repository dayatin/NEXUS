//! Versioned, Ed25519-signed plugin manifests with SPDX & API compatibility gates (`FR-PLG-01`).

use nexus_crypto::{DevicePublicKey, DeviceSignature, verify_device_signature};
use nexus_kernel::{API_VERSION, NexusError, NexusErrorCode, NexusResult};

/// Fine-grained capability a plugin may request (denied by default until user grants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum PluginCapability {
    /// Read metadata (names, sizes, tags) for user-approved roots.
    ReadRootMetadata = 1,
    /// Read extracted text/chunk content (untrusted surface).
    ReadChunkContent = 2,
    /// Emit non-destructive tag suggestions (`source = "ai_suggested"`).
    EmitTagSuggestion = 3,
    /// Make outbound network calls (strictly opt-in).
    NetworkOutbound = 4,
}

/// Declarative metadata and requested capabilities for a third-party NEXUS plugin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PluginManifest {
    /// Stable reverse-DNS plugin ID (e.g. `org.example.pdf-helper`).
    pub id: String,
    /// Semantic version string.
    pub version: String,
    /// Target NEXUS API contract version (must match [`nexus_kernel::API_VERSION`]).
    pub api_version: u32,
    /// SPDX license identifier (`NFR-LIC-01`).
    pub license_spdx: String,
    /// SHA-256 hex digest of the plugin artifact bytes.
    pub sha256_hex: String,
    /// Capabilities requested by the plugin (never auto-granted!).
    pub declared_capabilities: Vec<PluginCapability>,
    /// Publisher Ed25519 public verification key.
    pub publisher_pubkey: DevicePublicKey,
}

impl PluginManifest {
    /// Canonical length-prefixed bytes covered by the publisher Ed25519 signature.
    pub fn canonical_signing_bytes(&self) -> Vec<u8> {
        let mut buf = Vec::with_capacity(160);
        buf.extend_from_slice(b"NXPM1");
        for s in [
            self.id.as_str(),
            self.version.as_str(),
            self.license_spdx.as_str(),
            self.sha256_hex.as_str(),
        ] {
            buf.extend_from_slice(&(s.len() as u32).to_le_bytes());
            buf.extend_from_slice(s.as_bytes());
        }
        buf.extend_from_slice(&self.api_version.to_le_bytes());
        let mut caps = self.declared_capabilities.clone();
        caps.sort();
        caps.dedup();
        buf.extend_from_slice(&(caps.len() as u32).to_le_bytes());
        for c in caps {
            buf.push(c as u8);
        }
        buf.extend_from_slice(&self.publisher_pubkey.0);
        buf
    }

    /// Validate structural fields, API compatibility, SPDX policy, and SHA-256 format.
    pub fn validate(&self) -> NexusResult<()> {
        if self.id.trim().is_empty()
            || !self
                .id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
        {
            return Err(invalid("plugin id must be safe ASCII identifier"));
        }
        if self.version.trim().is_empty() {
            return Err(invalid("plugin version must not be empty"));
        }
        if self.api_version != API_VERSION {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!(
                    "plugin API mismatch: expected {API_VERSION}, got {}",
                    self.api_version
                ),
                false,
            ));
        }
        let spdx = self.license_spdx.trim();
        if spdx.is_empty() {
            return Err(invalid("plugin license_spdx must not be empty"));
        }
        let upper = spdx.to_ascii_uppercase();
        if upper.contains("AGPL") || upper.contains("NONFREE") || upper.starts_with("GPL") {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("plugin license '{spdx}' prohibited by NFR-LIC-01"),
                false,
            ));
        }
        if self.sha256_hex.len() != 64 || !self.sha256_hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(invalid("plugin sha256_hex must be a 64-char hex digest"));
        }
        Ok(())
    }
}

/// Signed plugin package submitted to [`crate::CapabilityBroker::register_verified`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedPluginPackage {
    /// Plugin manifest metadata.
    pub manifest: PluginManifest,
    /// Detached Ed25519 signature produced by `manifest.publisher_pubkey`.
    pub signature: DeviceSignature,
}

/// Validate manifest rules, publisher trust membership, and Ed25519 signature.
pub fn validate_and_verify_plugin(
    pkg: &SignedPluginPackage,
    trusted_publishers: &[DevicePublicKey],
) -> NexusResult<()> {
    pkg.manifest.validate()?;
    if !trusted_publishers.contains(&pkg.manifest.publisher_pubkey) {
        return Err(NexusError::new(
            NexusErrorCode::PermissionDenied,
            "plugin publisher public key is not trusted",
            false,
        ));
    }
    let bytes = pkg.manifest.canonical_signing_bytes();
    verify_device_signature(&pkg.manifest.publisher_pubkey, &bytes, &pkg.signature)
}

fn invalid(msg: impl Into<String>) -> NexusError {
    NexusError::new(NexusErrorCode::InvalidArgument, msg, false)
}
