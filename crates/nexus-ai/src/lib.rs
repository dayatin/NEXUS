//! NEXUS Layer 4 module `ai` — model registry, provider-neutral traits, consent gate & router.

pub mod classify;
pub mod consent;
pub mod loopback_llm;
pub mod model_packs;
pub mod nl_view;
pub mod providers;
pub mod rag;
pub mod registry;
pub mod router;

pub use classify::{ClassificationCandidate, TagSuggestion, classify_file, smart_lenses_for_file};
pub use loopback_llm::{
    LoopbackLlmRunner, MAX_LLM_RESPONSE_BYTES, parse_ollama_tags_body, probe_ollama_models,
};
pub use model_packs::{
    ModelPackId, ModelPackSpec, PackVerificationReport, PackVerificationStatus,
    compute_file_sha256_hex, import_verified_pack_file, list_model_packs, parse_sha256sum_manifest,
    resolve_default_models_dir, verify_pack_checksums,
};
pub use nl_view::{ParsedVirtualView, parse_nl_virtual_view};

pub use consent::{
    ConsentChecker, ConsentGatedLlmRunner, ConsentGrant, ConsentScope, InMemoryConsentGate,
};
pub use providers::{
    EmbeddingProvider, LlmRequest, LlmResponse, LlmRunner, OcrEngine, RerankCandidate,
    RerankResult, Reranker, Transcriber, UnavailableLlmRunner, UnavailableReranker,
};
pub use rag::{
    GroundedSourceRef, InjectionWarning, RagSourceChunk, VerifiedRagAnswer, answer_with_rag,
    build_grounded_request, detect_injection_signals, escape_untrusted_xml,
    extract_citation_markers, verify_grounded_response,
};
pub use registry::{ModelCapability, ModelLocality, ModelRegistry, ModelSpec, ModelStatus};
pub use router::{RouteDecision, RouteRequest, required_cloud_scope, route_ai_task};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "ai";

/// Architectural DAG layer (4 = intelligence/editing/sync/workflows/plugins).
pub const MODULE_LAYER: u8 = 4;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "ai");
        assert_eq!(MODULE_LAYER, 4);
    }
}
