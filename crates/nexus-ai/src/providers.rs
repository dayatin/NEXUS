//! Provider-neutral AI inference traits and honest unavailable fallbacks (`ADR-005`).

use crate::registry::ModelLocality;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};

// Unify all 5 ADR-005 provider traits through `nexus-ai`.
pub use nexus_documents::OcrEngine;
pub use nexus_media::Transcriber;
pub use nexus_semantic::EmbeddingProvider;

/// Candidate chunk passed to a [`Reranker`].
#[derive(Clone, Debug, PartialEq)]
pub struct RerankCandidate {
    /// Stable chunk identifier.
    pub chunk_id: u64,
    /// Untrusted chunk text content (`FR-AI-07`).
    pub text: String,
    /// Initial retrieval score (e.g. RRF or BM25).
    pub prior_score: f32,
}

/// Reranked candidate returned by a [`Reranker`].
#[derive(Clone, Debug, PartialEq)]
pub struct RerankResult {
    /// Stable chunk identifier.
    pub chunk_id: u64,
    /// Reranker relevance score.
    pub score: f32,
}

/// Provider-neutral candidate reranking interface.
pub trait Reranker: Send + Sync {
    /// Model identifier for diagnostics and provenance.
    fn model_id(&self) -> &str;

    /// Execution locality (`Local` vs `CloudOptIn`).
    fn locality(&self) -> ModelLocality;

    /// Score and sort `candidates` for `query`, honoring cooperative cancellation.
    fn rerank(
        &self,
        query: &str,
        candidates: &[RerankCandidate],
        cancel: &CancelToken,
    ) -> NexusResult<Vec<RerankResult>>;
}

/// Structured prompt sent to an [`LlmRunner`].
///
/// Untrusted file excerpts are carried separately from trusted system instructions
/// to support prompt-injection defenses implemented in P5.2 (`FR-AI-07`).
#[derive(Clone, Debug, PartialEq)]
pub struct LlmRequest {
    /// Trusted application instruction (never sourced from user files).
    pub system_instruction: String,
    /// Untrusted retrieved context strings (filenames, OCR, excerpts, transcripts).
    pub untrusted_context: Vec<String>,
    /// User prompt text.
    pub user_prompt: String,
    /// Maximum tokens to generate.
    pub max_tokens: u32,
    /// Sampling temperature in `[0.0, 2.0]`.
    pub temperature: f32,
}

/// Structured completion returned by an [`LlmRunner`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LlmResponse {
    /// Generated assistant response text.
    pub text: String,
    /// Identifier of the model that produced this response.
    pub model_id: String,
    /// Whether execution occurred locally or via an opt-in cloud provider.
    pub locality: ModelLocality,
    /// Explicit honesty flag indicating outbound network transmission (`FR-AI-03`).
    pub outbound_network_used: bool,
}

/// Provider-neutral language model inference interface.
pub trait LlmRunner: Send + Sync {
    /// Model identifier for diagnostics and provenance.
    fn model_id(&self) -> &str;

    /// Provider identifier used for consent checks (`"local"` for on-device).
    fn provider(&self) -> &str;

    /// Execution locality (`Local` vs `CloudOptIn`).
    fn locality(&self) -> ModelLocality;

    /// Generate a completion for `request`, honoring cooperative cancellation.
    fn generate(&self, request: &LlmRequest, cancel: &CancelToken) -> NexusResult<LlmResponse>;
}

/// Honest fallback reranker when no local reranking pack is installed (`EC-19`).
#[derive(Clone, Debug)]
pub struct UnavailableReranker {
    reason: String,
}

impl UnavailableReranker {
    /// Construct an unavailable reranker with an explicit diagnostic reason.
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl Reranker for UnavailableReranker {
    fn model_id(&self) -> &str {
        "unavailable"
    }

    fn locality(&self) -> ModelLocality {
        ModelLocality::Local
    }

    fn rerank(
        &self,
        _query: &str,
        _candidates: &[RerankCandidate],
        cancel: &CancelToken,
    ) -> NexusResult<Vec<RerankResult>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "rerank cancelled",
                false,
            ));
        }
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!("reranker unavailable: {}", self.reason),
            false,
        ))
    }
}

/// Honest fallback LLM runner when no local LLM pack is installed (`EC-19`).
#[derive(Clone, Debug)]
pub struct UnavailableLlmRunner {
    reason: String,
}

impl UnavailableLlmRunner {
    /// Construct an unavailable LLM runner with an explicit diagnostic reason.
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl LlmRunner for UnavailableLlmRunner {
    fn model_id(&self) -> &str {
        "unavailable"
    }

    fn provider(&self) -> &str {
        "local"
    }

    fn locality(&self) -> ModelLocality {
        ModelLocality::Local
    }

    fn generate(&self, _request: &LlmRequest, cancel: &CancelToken) -> NexusResult<LlmResponse> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "generation cancelled",
                false,
            ));
        }
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!("local LLM unavailable: {}", self.reason),
            false,
        ))
    }
}
