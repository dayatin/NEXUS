//! Default-OFF, scope-bound consent enforcement for opt-in cloud AI (`FR-AI-03`).

use crate::providers::{LlmRequest, LlmResponse, LlmRunner};
use crate::registry::ModelLocality;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

/// Explicit permission scope authorizing outbound data for a specific AI capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConsentScope {
    /// Outbound prompt/context snippets to a cloud LLM provider.
    CloudInference,
    /// Outbound chunks to a cloud embedding provider.
    CloudEmbedding,
    /// Outbound document pages/images to a cloud OCR provider.
    CloudOcr,
    /// Outbound audio to a cloud transcription provider.
    CloudTranscription,
}

impl ConsentScope {
    /// Canonical string identifier matching SQLite `consent_grants.scope`.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CloudInference => "cloud_inference",
            Self::CloudEmbedding => "cloud_embedding",
            Self::CloudOcr => "cloud_ocr",
            Self::CloudTranscription => "cloud_transcription",
        }
    }
}

/// Auditable grant record mirroring canonical SQLite `consent_grants`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsentGrant {
    /// Unique grant identifier.
    pub id: String,
    /// Exact provider identifier (case-insensitive normalized to lowercase).
    pub provider: String,
    /// Authorized outbound scope.
    pub scope: ConsentScope,
    /// Grant creation Unix timestamp in milliseconds.
    pub granted_at_ms: i64,
    /// Optional revocation timestamp (`None` means active).
    pub revoked_at_ms: Option<i64>,
}

/// Interface queried before any outbound cloud AI call.
pub trait ConsentChecker: Send + Sync {
    /// Return `true` only if an active, non-revoked grant exists for `(provider, scope)`.
    fn is_granted(&self, provider: &str, scope: ConsentScope) -> bool;
}

/// Thread-safe, default-OFF in-memory consent gate (zero grants enabled by default).
#[derive(Clone, Debug, Default)]
pub struct InMemoryConsentGate {
    grants: Arc<RwLock<HashMap<(String, ConsentScope), ConsentGrant>>>,
}

impl InMemoryConsentGate {
    /// Create an empty default-OFF consent gate.
    pub fn new() -> Self {
        Self::default()
    }

    /// Record an explicit active grant for `(provider, scope)`.
    pub fn grant(
        &self,
        id: impl Into<String>,
        provider: impl Into<String>,
        scope: ConsentScope,
        granted_at_ms: i64,
    ) -> NexusResult<ConsentGrant> {
        let norm_provider = provider.into().trim().to_ascii_lowercase();
        if norm_provider.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "consent provider must not be empty",
                false,
            ));
        }
        let rec = ConsentGrant {
            id: id.into(),
            provider: norm_provider.clone(),
            scope,
            granted_at_ms,
            revoked_at_ms: None,
        };
        let mut map = self.grants.write().map_err(|_| {
            NexusError::new(NexusErrorCode::Internal, "consent lock poisoned", false)
        })?;
        map.insert((norm_provider, scope), rec.clone());
        Ok(rec)
    }

    /// Immediately revoke any active grant for `(provider, scope)`.
    pub fn revoke(&self, provider: &str, scope: ConsentScope, revoked_at_ms: i64) -> bool {
        let norm_provider = provider.trim().to_ascii_lowercase();
        if let Ok(mut map) = self.grants.write()
            && let Some(entry) = map.get_mut(&(norm_provider, scope))
            && entry.revoked_at_ms.is_none()
        {
            entry.revoked_at_ms = Some(revoked_at_ms);
            return true;
        }
        false
    }

    /// Snapshot all grant records for audit/settings display.
    pub fn list(&self) -> Vec<ConsentGrant> {
        self.grants
            .read()
            .map(|m| m.values().cloned().collect())
            .unwrap_or_default()
    }
}

impl ConsentChecker for InMemoryConsentGate {
    fn is_granted(&self, provider: &str, scope: ConsentScope) -> bool {
        let norm_provider = provider.trim().to_ascii_lowercase();
        self.grants
            .read()
            .ok()
            .and_then(|m| {
                m.get(&(norm_provider, scope))
                    .map(|g| g.revoked_at_ms.is_none())
            })
            .unwrap_or(false)
    }
}

/// Wrapper enforcing offline checks and active consent before invoking any cloud [`LlmRunner`].
pub struct ConsentGatedLlmRunner<R, C> {
    inner: R,
    consent: C,
    offline: bool,
}

impl<R, C> ConsentGatedLlmRunner<R, C> {
    /// Wrap `inner` with `consent` enforcement and current `offline` flag.
    pub fn new(inner: R, consent: C, offline: bool) -> Self {
        Self {
            inner,
            consent,
            offline,
        }
    }
}

impl<R: LlmRunner, C: ConsentChecker> LlmRunner for ConsentGatedLlmRunner<R, C> {
    fn model_id(&self) -> &str {
        self.inner.model_id()
    }

    fn provider(&self) -> &str {
        self.inner.provider()
    }

    fn locality(&self) -> ModelLocality {
        self.inner.locality()
    }

    fn generate(&self, request: &LlmRequest, cancel: &CancelToken) -> NexusResult<LlmResponse> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "generation cancelled",
                false,
            ));
        }
        if self.inner.locality() == ModelLocality::CloudOptIn {
            if !self
                .consent
                .is_granted(self.inner.provider(), ConsentScope::CloudInference)
            {
                return Err(NexusError::new(
                    NexusErrorCode::PermissionDenied,
                    format!(
                        "cloud inference blocked: no active consent grant for provider '{}'",
                        self.inner.provider()
                    ),
                    false,
                ));
            }
            if self.offline {
                return Err(NexusError::new(
                    NexusErrorCode::NetworkUnavailable,
                    "cloud inference unavailable while offline",
                    true,
                ));
            }
        }

        let mut resp = self.inner.generate(request, cancel)?;
        resp.outbound_network_used = self.inner.locality() == ModelLocality::CloudOptIn;
        Ok(resp)
    }
}
