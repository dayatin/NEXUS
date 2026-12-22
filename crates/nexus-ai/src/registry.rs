//! Local and opt-in cloud AI model registry with integrity and SPDX metadata (`ADR-005`).

use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::collections::BTreeMap;

/// Capability family provided by a registered model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ModelCapability {
    /// Vector embedding generation.
    Embedding,
    /// Cross-encoder or semantic reranking.
    Rerank,
    /// Optical character recognition.
    Ocr,
    /// Audio/video speech transcription.
    Transcription,
    /// Generative language model reasoning.
    Llm,
}

/// Execution locality distinguishing offline-first local packs from opt-in cloud APIs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModelLocality {
    /// Runs completely on-device with zero outbound network access.
    Local,
    /// Calls an external provider; strictly requires explicit active consent (`FR-AI-03`).
    CloudOptIn,
}

/// Honest installation and compatibility status for a registered model (`EC-19`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModelStatus {
    /// Verified and ready to execute.
    Available,
    /// Known pack that is not currently downloaded or provisioned.
    NotInstalled,
    /// Incompatible with current hardware, OS, or runtime version.
    Incompatible,
    /// Explicitly disabled by the user.
    Disabled,
}

/// Declarative metadata for a local model pack or opt-in cloud endpoint.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelSpec {
    /// Unique stable model identifier (e.g. `bge-small-en-v1.5-int8`).
    pub id: String,
    /// Provider name (e.g. `local`, `openai`, `anthropic`, `self-hosted`).
    pub provider: String,
    /// Semantic or revision version string.
    pub version: String,
    /// Primary task capability.
    pub capability: ModelCapability,
    /// Local vs opt-in cloud execution.
    pub locality: ModelLocality,
    /// SPDX license identifier or provider terms tag (`NFR-LIC-01`).
    pub license_spdx: String,
    /// Estimated minimum RAM footprint in bytes (`0` for cloud endpoints).
    pub min_ram_bytes: u64,
    /// On-disk pack size in bytes (`0` for cloud endpoints).
    pub disk_bytes: u64,
    /// Required 64-char hex SHA-256 integrity digest for `Local` packs.
    pub sha256_hex: Option<String>,
    /// Optional context window size in tokens.
    pub context_window: Option<u32>,
    /// Current availability state.
    pub status: ModelStatus,
}

impl ModelSpec {
    /// Validate required fields, SHA-256 format for local packs, and SPDX license policy.
    pub fn validate(&self) -> NexusResult<()> {
        if self.id.trim().is_empty() {
            return Err(invalid("model id must not be empty"));
        }
        if self.provider.trim().is_empty() {
            return Err(invalid("model provider must not be empty"));
        }
        if self.version.trim().is_empty() {
            return Err(invalid("model version must not be empty"));
        }
        let spdx = self.license_spdx.trim();
        if spdx.is_empty() {
            return Err(invalid("model license_spdx must not be empty"));
        }
        if is_banned_spdx(spdx) {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("license '{spdx}' is prohibited by NFR-LIC-01 without explicit override"),
                false,
            ));
        }
        if self.locality == ModelLocality::Local {
            match &self.sha256_hex {
                Some(hex) if is_valid_sha256_hex(hex) => {}
                _ => {
                    return Err(invalid(
                        "local model packs must declare a valid 64-char hex sha256 digest",
                    ));
                }
            }
        }
        Ok(())
    }
}

/// Deterministic in-memory registry of known local and opt-in cloud AI models.
#[derive(Clone, Debug, Default)]
pub struct ModelRegistry {
    models: BTreeMap<String, ModelSpec>,
}

impl ModelRegistry {
    /// Create an empty model registry.
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a validated model specification, rejecting duplicate IDs.
    pub fn register(&mut self, spec: ModelSpec) -> NexusResult<()> {
        spec.validate()?;
        if self.models.contains_key(&spec.id) {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                format!("model '{}' is already registered", spec.id),
                false,
            ));
        }
        self.models.insert(spec.id.clone(), spec);
        Ok(())
    }

    /// Update the installation/runtime status of an existing model.
    pub fn set_status(&mut self, id: &str, status: ModelStatus) -> NexusResult<()> {
        let entry = self
            .models
            .get_mut(id)
            .ok_or_else(|| NexusError::new(NexusErrorCode::NotFound, "model not found", false))?;
        entry.status = status;
        Ok(())
    }

    /// Remove a model from the registry.
    pub fn unregister(&mut self, id: &str) -> Option<ModelSpec> {
        self.models.remove(id)
    }

    /// Retrieve a model spec by ID.
    pub fn get(&self, id: &str) -> Option<&ModelSpec> {
        self.models.get(id)
    }

    /// Total number of registered models.
    pub fn len(&self) -> usize {
        self.models.len()
    }

    /// Return `true` when no models are registered.
    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }

    /// List models matching `capability` and optional `locality` in deterministic ID order.
    pub fn list(
        &self,
        capability: ModelCapability,
        locality: Option<ModelLocality>,
    ) -> Vec<&ModelSpec> {
        self.models
            .values()
            .filter(|m| m.capability == capability)
            .filter(|m| locality.is_none_or(|loc| m.locality == loc))
            .collect()
    }

    /// Find available models matching `capability` and `locality` that fit within `ram_budget`.
    pub fn available_for(
        &self,
        capability: ModelCapability,
        locality: ModelLocality,
        ram_budget_bytes: Option<u64>,
    ) -> Vec<&ModelSpec> {
        self.list(capability, Some(locality))
            .into_iter()
            .filter(|m| m.status == ModelStatus::Available)
            .filter(|m| ram_budget_bytes.is_none_or(|cap| m.min_ram_bytes <= cap))
            .collect()
    }

    /// Return the lightest (lowest `min_ram_bytes`) available model fitting `ram_budget_bytes`.
    pub fn smallest_available_for(
        &self,
        capability: ModelCapability,
        locality: ModelLocality,
        ram_budget_bytes: Option<u64>,
    ) -> Option<&ModelSpec> {
        self.available_for(capability, locality, ram_budget_bytes)
            .into_iter()
            .min_by_key(|m| (m.min_ram_bytes, m.id.as_str()))
    }
}

fn is_valid_sha256_hex(hex: &str) -> bool {
    hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_banned_spdx(spdx: &str) -> bool {
    let upper = spdx.to_ascii_uppercase();
    upper.contains("AGPL") || upper.contains("NONFREE") || upper.starts_with("GPL")
}

fn invalid(msg: impl Into<String>) -> NexusError {
    NexusError::new(NexusErrorCode::InvalidArgument, msg, false)
}
