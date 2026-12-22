//! NEXUS Layer 4 module `plugins` — signed manifests & deny-by-default capability broker.

pub mod broker;
pub mod manifest;

pub use broker::CapabilityBroker;
pub use manifest::{
    PluginCapability, PluginManifest, SignedPluginPackage, validate_and_verify_plugin,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "plugins";

/// Architectural DAG layer (4 = intelligence/editing/sync/workflows/plugins).
pub const MODULE_LAYER: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "plugins");
        assert_eq!(MODULE_LAYER, 4);
    }
}
