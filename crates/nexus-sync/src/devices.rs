//! Sync device registry, Ed25519 verification, and revocation enforcement (`EC-18`).

use nexus_crypto::{DevicePublicKey, DeviceSignature, verify_device_signature};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::collections::HashMap;

/// Lifecycle state mirroring SQLite `sync_devices.status`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceStatus {
    /// Authorized to push and sign encrypted sync updates.
    Active,
    /// Revoked; future manifests and signatures from this device are rejected.
    Revoked,
}

/// Registered sync device record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegisteredDevice {
    /// Stable device ID.
    pub device_id: String,
    /// User-friendly label (e.g. `Work Laptop`).
    pub label: String,
    /// Device Ed25519 verification public key.
    pub public_key: DevicePublicKey,
    /// Active vs revoked state.
    pub status: DeviceStatus,
    /// Registration Unix timestamp in milliseconds.
    pub added_at_ms: i64,
    /// Optional revocation timestamp in milliseconds.
    pub revoked_at_ms: Option<i64>,
}

/// Registry enforcing active-device signature verification and instant revocation.
#[derive(Clone, Debug, Default)]
pub struct DeviceRegistry {
    devices: HashMap<String, RegisteredDevice>,
}

impl DeviceRegistry {
    /// Create an empty device registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a new active device, rejecting duplicate IDs.
    pub fn register(
        &mut self,
        device_id: impl Into<String>,
        label: impl Into<String>,
        public_key: DevicePublicKey,
        added_at_ms: i64,
    ) -> NexusResult<()> {
        let id = device_id.into();
        if id.trim().is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "device_id must not be empty",
                false,
            ));
        }
        if self.devices.contains_key(&id) {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                format!("device '{id}' already registered"),
                false,
            ));
        }
        self.devices.insert(
            id.clone(),
            RegisteredDevice {
                device_id: id,
                label: label.into(),
                public_key,
                status: DeviceStatus::Active,
                added_at_ms,
                revoked_at_ms: None,
            },
        );
        Ok(())
    }

    /// Immediately revoke a registered device (`EC-18`).
    pub fn revoke(&mut self, device_id: &str, revoked_at_ms: i64) -> bool {
        if let Some(dev) = self.devices.get_mut(device_id)
            && dev.status == DeviceStatus::Active
        {
            dev.status = DeviceStatus::Revoked;
            dev.revoked_at_ms = Some(revoked_at_ms);
            return true;
        }
        false
    }

    /// Verify that `device_id` is registered, `Active`, and signed `message` validly.
    pub fn verify_active_signature(
        &self,
        device_id: &str,
        message: &[u8],
        signature: &DeviceSignature,
    ) -> NexusResult<()> {
        let dev = self.devices.get(device_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("unknown sync device '{device_id}'"),
                false,
            )
        })?;
        if dev.status != DeviceStatus::Active {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("sync device '{device_id}' is revoked"),
                false,
            ));
        }
        verify_device_signature(&dev.public_key, message, signature)
    }

    /// Look up a registered device by ID.
    pub fn get(&self, device_id: &str) -> Option<&RegisteredDevice> {
        self.devices.get(device_id)
    }
}
