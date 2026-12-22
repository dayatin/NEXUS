//! NEXUS Layer 4 module `sync` — zero-knowledge E2E encrypted sync, revocation & conflict copies.

pub mod conflict;
pub mod devices;
pub mod disk_relay;
pub mod protocol;
pub mod transport;

pub use conflict::{SyncAction, format_sync_conflict_path, resolve_sync_state};
pub use devices::{DeviceRegistry, DeviceStatus, RegisteredDevice};
pub use disk_relay::DiskRelay;
pub use protocol::{
    DEFAULT_SYNC_CHUNK_BYTES, EncryptedChunk, ManifestMetadata, SignedEncryptedManifest,
    decrypt_file_chunks, encrypt_file_chunks, open_signed_manifest, seal_signed_manifest,
};
pub use transport::{
    InMemoryRelay, PushFileRequest, PushSummary, SyncTransport, push_file_if_enabled,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "sync";

/// Architectural DAG layer (4 = intelligence/editing/sync/workflows/plugins).
pub const MODULE_LAYER: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "sync");
        assert_eq!(MODULE_LAYER, 4);
    }
}
