# S0-P0.2-06 — Functional Audit: AI, Embeddings, RAG, Citations & Knowledge Graph

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.2 (`Functional Audit`) → `S0-P0.2-06`
- **Owner:** AI (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Crates Audited:** `crates/nexus-semantic/` (`1,139` src LOC, `411` `tests/` LOC), `crates/nexus-ai/` (`1,260` src LOC, `837` `tests/` LOC), `crates/nexus-knowledge/` (`205` src LOC, `317` `tests/` LOC)
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: source-level public API & provider audit *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Real Implementation vs Missing Runtimes

| Capability | Crate / File | Real Today? | Actual State |
|---|---|---|---|
| `NXV1` `i8` quantized vector store + SHA-256 + compaction | `nexus-semantic/src/{index,quantize}.rs` | **YES** | Persistent binary shard format, root/modality pre-filtering, `dot_and_norm_i8` |
| Hybrid lexical + semantic fusion (RRF) | `nexus-semantic/src/hybrid.rs` | **YES** | `rrf_fuse` combining `SearchHit` & `VectorHit` |
| Embedding model generation | `nexus-semantic/src/providers.rs` | **NO** | `UnavailableEmbeddingProvider` only (`BUG-003`, `OQ-08`) |
| Model registry & SPDX/SHA-256 metadata gate | `nexus-ai/src/registry.rs` | **YES** | No actual model download/loader/hardware GPU/NPU probe yet |
| Resource-aware task router | `nexus-ai/src/router.rs` | **YES** | `route_ai_task` & `required_cloud_scope` |
| Cloud consent gate (`ConsentGatedLlmRunner`) | `nexus-ai/src/consent.rs` | **PARTIAL** | Default-OFF gate real, **but only `InMemoryConsentGate` exists** (no SQLite persistence!) |
| Local LLM & reranker inference | `nexus-ai/src/providers.rs` | **NO** | `UnavailableLlmRunner` / `UnavailableReranker` only (`BUG-003`, `OQ-08`) |
| Opt-in cloud AI HTTP/TLS adapter | `nexus-ai` | **NO** | Zero network/HTTP dependencies (`ext=[]`) |
| Prompt-injection firewall & `[S#]` citation verifier | `nexus-ai/src/rag.rs` | **YES** | `detect_injection_signals`, `escape_untrusted_xml`, `verify_grounded_response` *(untested against real LLMs!)* |
| Deterministic file classification | `nexus-ai/src/classify.rs` | **YES** | Rule-based `classify_file` -> `TagSuggestion` |
| Relational-projection knowledge graph | `nexus-knowledge/src/lib.rs` | **YES** | SQLite `kg_entities`/`kg_edges` queries & rebuild; **no automatic NLP entity extractor** |
| Cross-document recommendations | `nexus-knowledge/src/recommend.rs` | **YES** | `recommend_related_files` with `RecommendationReason` |
| AI Workspace & Knowledge Graph UI | `apps/nexus_app/` + `nexus-api` | **NO** | Static `NexusEmptyState(planned)` cards (`BUG-002`, `BUG-005`) |

---

## 2. Findings Logged
- **`DEBT-018` (Medium — Non-Persistent Consent & Unwired Extraction):** `nexus-ai/src/consent.rs` ships only `InMemoryConsentGate` (no SQLite-backed `ConsentChecker` reading/writing `consent_grants` across restarts); `nexus-ai` has no real local/cloud runner (`OQ-08` open), so RAG/injection evals have never run against a live LLM; `nexus-knowledge` has no automatic entity/relation extraction pipeline feeding `kg_entities`/`kg_edges`.
- Refines existing IDs `BUG-002`, `BUG-003`, `BUG-005`, `OQ-08`.

## 3. Acceptance Criteria Verification & Next Step
- [x] Audited public surface of `nexus-semantic`, `nexus-ai`, and `nexus-knowledge`.
- [x] Separated real deterministic/vector/firewall/graph code from `Unavailable*` runtime traits and in-memory consent gate.
- [x] Read-only audit: zero source modifications.
- **Next Proposed Subphase (NOT Started):** **`S0-P0.2-07` — Functional Audit: Format-Specific Editors, Undo/Redo & Crash Recovery** (`READY`, awaiting explicit approval).
