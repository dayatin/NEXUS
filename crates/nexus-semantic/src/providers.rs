//! Provider-neutral embedding interface (`ADR-005`).

use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};

/// Provider-neutral batch embedding generator implemented in Stage 5 (`nexus-ai`).
pub trait EmbeddingProvider: Send + Sync {
    /// Stable model identifier used to namespace `NXV1` vector shards.
    fn model_id(&self) -> &str;

    /// Fixed output embedding dimensionality.
    fn dim(&self) -> usize;

    /// Generate embeddings for untrusted text chunks, honoring cooperative cancellation.
    fn embed_batch(&self, texts: &[&str], cancel: &CancelToken) -> NexusResult<Vec<Vec<f32>>>;
}

/// Honest fallback returned when no local embedding runtime/model is installed.
#[derive(Clone, Debug)]
pub struct UnavailableEmbeddingProvider {
    reason: String,
}

impl UnavailableEmbeddingProvider {
    /// Construct an unavailable embedding provider with an explicit diagnostic reason.
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            reason: reason.into(),
        }
    }
}

impl EmbeddingProvider for UnavailableEmbeddingProvider {
    fn model_id(&self) -> &str {
        "unavailable"
    }

    fn dim(&self) -> usize {
        0
    }

    fn embed_batch(&self, _texts: &[&str], cancel: &CancelToken) -> NexusResult<Vec<Vec<f32>>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "embedding request cancelled",
                false,
            ));
        }
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!("embedding model unavailable: {}", self.reason),
            false,
        ))
    }
}
