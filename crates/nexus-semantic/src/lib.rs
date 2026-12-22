//! NEXUS Layer 3 module `semantic` — permission-aware `i8` vector store & hybrid RRF fusion.
//!
//! Note: `NXV1` shard checksums reuse workspace `sha2` (SHA-256) to avoid adding new
//! external dependencies during Stage 4 (`blake3` can be evaluated in Stage 7 `nexus-crypto`).

pub mod hybrid;
pub mod index;
pub mod loopback;
pub mod providers;
pub mod quantize;

pub use hybrid::{HybridHit, RrfConfig, rrf_fuse};
pub use index::{
    CHECKSUM_ALGO_SHA256, COMPACTION_TOMBSTONE_THRESHOLD, ChunkModality, QuantizedVectorStore,
    SHARD_MAGIC, VectorHit, VectorIndex, VectorRecord, VectorSearchFilter,
};
pub use loopback::{
    DEFAULT_EMBED_TIMEOUT, LoopbackEmbeddingProvider, LoopbackEndpoint, MAX_EMBED_RESPONSE_BYTES,
};
pub use providers::{EmbeddingProvider, UnavailableEmbeddingProvider};
pub use quantize::{
    cosine_f32, dot_and_norm_i8, dot_i8_i32, quantize_symmetric_i8, validate_and_normalize,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "semantic";

/// Architectural DAG layer (3 = search/extractors/semantic).
pub const MODULE_LAYER: u8 = 3;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "semantic");
        assert_eq!(MODULE_LAYER, 3);
    }
}
