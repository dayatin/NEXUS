//! Resource-aware, privacy-first AI routing engine (`ADR-005`, `BENCHMARK_BUDGETS.md`).

use crate::consent::{ConsentChecker, ConsentScope};
use crate::registry::{ModelCapability, ModelLocality, ModelRegistry};
use nexus_jobs::{ResourceSnapshot, ThrottleDecision, evaluate_policy};

/// Routing request describing desired capability, privacy preference, and live system state.
#[derive(Clone, Debug)]
pub struct RouteRequest {
    /// Capability required (embedding, rerank, OCR, STT, LLM).
    pub capability: ModelCapability,
    /// When `true`, prefer an explicitly consented cloud provider over local execution.
    pub prefer_cloud: bool,
    /// When `true`, allow cloud fallback only if local execution is unavailable/deferred
    /// **and** active consent exists for the chosen provider & scope.
    pub allow_cloud_fallback: bool,
    /// Allow cloud calls over metered connections (default `false`).
    pub allow_metered_network: bool,
    /// Optional preferred cloud provider identifier.
    pub provider_hint: Option<String>,
    /// Optional RAM cap (bytes) for selecting a local model pack.
    pub local_ram_budget_bytes: Option<u64>,
    /// Baseline worker count for adaptive throttling.
    pub base_workers: usize,
    /// Point-in-time system resource snapshot.
    pub snapshot: ResourceSnapshot,
}

/// Deterministic decision explaining which model to execute or why the task was deferred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RouteDecision {
    /// Run on-device with zero outbound network access.
    UseLocal {
        /// Selected local model ID.
        model_id: String,
        /// Capped worker count from `evaluate_policy`.
        max_workers: usize,
        /// Optional throttle notice (`ram_pressure`, `thermal_elevated`, etc.).
        throttle_reason: Option<&'static str>,
    },
    /// Run on an explicitly consented opt-in cloud provider (`FR-AI-03`).
    UseCloudOptIn {
        /// Selected cloud model ID.
        model_id: String,
        /// Cloud provider ID.
        provider: String,
        /// Matching active consent scope.
        scope: ConsentScope,
    },
    /// Defer heavy execution until system resources recover.
    Deferred {
        /// Reason reported to Activity view (`thermal_critical`, `battery_low`, etc.).
        reason: &'static str,
    },
    /// No eligible local or consented cloud model is available (`EC-19`).
    Unavailable {
        /// Honest human-readable reason.
        reason: &'static str,
    },
}

/// Map a [`ModelCapability`] to its required cloud [`ConsentScope`].
pub fn required_cloud_scope(cap: ModelCapability) -> ConsentScope {
    match cap {
        ModelCapability::Embedding | ModelCapability::Rerank => ConsentScope::CloudEmbedding,
        ModelCapability::Ocr => ConsentScope::CloudOcr,
        ModelCapability::Transcription => ConsentScope::CloudTranscription,
        ModelCapability::Llm => ConsentScope::CloudInference,
    }
}

/// Deterministically select local vs explicitly consented cloud execution or defer safely.
pub fn route_ai_task(
    registry: &ModelRegistry,
    consent: &dyn ConsentChecker,
    req: &RouteRequest,
) -> RouteDecision {
    let policy = evaluate_policy(&req.snapshot, req.base_workers);

    let try_cloud = |allow: bool| -> Option<RouteDecision> {
        if !allow || req.snapshot.offline {
            return None;
        }
        if req.snapshot.metered_network && !req.allow_metered_network {
            return None;
        }
        let scope = required_cloud_scope(req.capability);
        let candidate = registry
            .available_for(req.capability, ModelLocality::CloudOptIn, None)
            .into_iter()
            .find(|m| {
                req.provider_hint
                    .as_deref()
                    .is_none_or(|p| m.provider.eq_ignore_ascii_case(p))
                    && consent.is_granted(&m.provider, scope)
            });
        candidate.map(|m| RouteDecision::UseCloudOptIn {
            model_id: m.id.clone(),
            provider: m.provider.clone(),
            scope,
        })
    };

    if req.prefer_cloud
        && let Some(cloud) = try_cloud(true)
    {
        return cloud;
    }

    match policy {
        ThrottleDecision::Paused { reason, .. } => {
            if let Some(cloud) = try_cloud(req.allow_cloud_fallback) {
                return cloud;
            }
            RouteDecision::Deferred { reason }
        }
        ThrottleDecision::Normal { max_workers } => {
            if let Some(local) = registry
                .available_for(
                    req.capability,
                    ModelLocality::Local,
                    req.local_ram_budget_bytes,
                )
                .into_iter()
                .next()
            {
                return RouteDecision::UseLocal {
                    model_id: local.id.clone(),
                    max_workers,
                    throttle_reason: None,
                };
            }
            if let Some(cloud) = try_cloud(req.allow_cloud_fallback) {
                return cloud;
            }
            RouteDecision::Unavailable {
                reason: "no compatible local model installed and no consented cloud fallback",
            }
        }
        ThrottleDecision::Throttled {
            max_workers,
            reason,
            ..
        } => {
            // Under resource pressure prefer the lightest fitting local model (`NFR-RES-01`).
            if let Some(local) = registry.smallest_available_for(
                req.capability,
                ModelLocality::Local,
                req.local_ram_budget_bytes,
            ) {
                return RouteDecision::UseLocal {
                    model_id: local.id.clone(),
                    max_workers,
                    throttle_reason: Some(reason),
                };
            }
            if let Some(cloud) = try_cloud(req.allow_cloud_fallback) {
                return cloud;
            }
            RouteDecision::Unavailable {
                reason: "no compatible local model installed and no consented cloud fallback",
            }
        }
    }
}
