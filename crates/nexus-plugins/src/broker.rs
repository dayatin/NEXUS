//! Deny-by-default capability permission broker for sandboxed plugins (`FR-PLG-01`).

use crate::manifest::{
    PluginCapability, PluginManifest, SignedPluginPackage, validate_and_verify_plugin,
};
use nexus_crypto::DevicePublicKey;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::collections::{HashMap, HashSet};

struct PluginEntry {
    manifest: PluginManifest,
    declared: HashSet<PluginCapability>,
    granted: HashSet<PluginCapability>,
}

/// Runtime permission gate ensuring plugins hold **zero** capabilities until explicitly granted.
#[derive(Default)]
pub struct CapabilityBroker {
    trusted_publishers: Vec<DevicePublicKey>,
    plugins: HashMap<String, PluginEntry>,
}

impl CapabilityBroker {
    /// Create a broker trusting only the supplied Ed25519 publisher keys.
    pub fn new(trusted_publishers: Vec<DevicePublicKey>) -> Self {
        Self {
            trusted_publishers,
            plugins: HashMap::new(),
        }
    }

    /// Verify and register a signed plugin with **zero** capabilities granted initially.
    pub fn register_verified(&mut self, pkg: SignedPluginPackage) -> NexusResult<()> {
        validate_and_verify_plugin(&pkg, &self.trusted_publishers)?;
        if self.plugins.contains_key(&pkg.manifest.id) {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                format!("plugin '{}' is already registered", pkg.manifest.id),
                false,
            ));
        }
        let id = pkg.manifest.id.clone();
        let declared: HashSet<PluginCapability> =
            pkg.manifest.declared_capabilities.iter().copied().collect();
        self.plugins.insert(
            id,
            PluginEntry {
                manifest: pkg.manifest,
                declared,
                granted: HashSet::new(), // Deny-by-default!
            },
        );
        Ok(())
    }

    /// Explicitly grant a capability **only** if it was declared in the signed manifest.
    pub fn grant_capability(&mut self, plugin_id: &str, cap: PluginCapability) -> NexusResult<()> {
        let entry = self.plugins.get_mut(plugin_id).ok_or_else(|| {
            NexusError::new(NexusErrorCode::NotFound, "plugin not registered", false)
        })?;
        if !entry.declared.contains(&cap) {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("capability {cap:?} was not declared in plugin manifest"),
                false,
            ));
        }
        entry.granted.insert(cap);
        Ok(())
    }

    /// Immediately revoke a single granted capability.
    pub fn revoke_capability(&mut self, plugin_id: &str, cap: PluginCapability) -> bool {
        self.plugins
            .get_mut(plugin_id)
            .is_some_and(|e| e.granted.remove(&cap))
    }

    /// Immediately revoke all granted capabilities for a plugin.
    pub fn revoke_all(&mut self, plugin_id: &str) -> bool {
        if let Some(entry) = self.plugins.get_mut(plugin_id) {
            entry.granted.clear();
            true
        } else {
            false
        }
    }

    /// Check whether `plugin_id` currently holds an active explicit grant for `cap`.
    pub fn check_access(&self, plugin_id: &str, cap: PluginCapability) -> NexusResult<()> {
        let entry = self.plugins.get(plugin_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("unregistered plugin '{plugin_id}' denied"),
                false,
            )
        })?;
        if entry.granted.contains(&cap) {
            Ok(())
        } else {
            Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("plugin '{plugin_id}' lacks explicit grant for {cap:?}"),
                false,
            ))
        }
    }

    /// Inspect a registered plugin's manifest metadata.
    pub fn manifest(&self, plugin_id: &str) -> Option<&PluginManifest> {
        self.plugins.get(plugin_id).map(|e| &e.manifest)
    }
}
