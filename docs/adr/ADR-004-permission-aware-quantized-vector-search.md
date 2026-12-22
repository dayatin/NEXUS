# ADR-004: Permission-Aware `i8` Quantized Vector Search

- **Status**: Accepted (Stage 0 → P0.3/S1)
- **Date**: 2026-12-22
- **Traces To**: `FR-CI-06`, `FR-AI-04`, `NFR-PERF-04`, `NFR-PERF-05`, `OQ-02`
- **Evidence**: [P0_2_SEARCH_BENCHMARK_REPORT.md](../stage0/P0_2_SEARCH_BENCHMARK_REPORT.md) (384-dim synthetic clustered benchmarks at 10k / 100k / 500k)

## Context
Hybrid retrieval requires fast semantic similarity search over embedded text/image/audio/video chunks while **strictly enforcing root and permission filters** before ranking results.

Measured P0.2/S1 results (384-dim):
- `quantized_i8_scan`: **1.09 ms** p95 @ 10k (`0.990` recall), **8.82 ms** @ 100k (`0.980`), **46.55 ms** @ 500k (`0.983` recall, **183 MB**, **742 ms build**).
- `exact_f32_scan`: **251.26 ms** p95 @ 500k (`732 MB`, 5.4× slower, 4× larger).
- `instant-distance` HNSW: **54,741 ms build** @ 10k alone, **3.59 ms** p95, **0.883** recall (stalled >3.5 min at 100k).

## Decision
1. Implement the v1 vector store as a **pure-Rust, permission-aware `i8` scalar-quantized flat scan** (with optional exact `f32` reranking of top-K candidates fetched from canonical/shard storage).
2. Apply root/permission/collection bitset filtering **during scan** (zero post-filter recall collapse and zero unauthorized-content leakage).
3. Support incremental append/tombstone deletion with periodic compaction — zero expensive graph rebuilds.
4. Keep the backend behind a `VectorIndex` trait in the `semantic` module so future ANN backends remain drop-in replaceable.

## Consequences
- **Positive**: 4× smaller memory/disk than `f32`, 5.4× faster than exact `f32`, sub-50 ms p95 at 500k chunks, ~0.983 recall@10, zero C dependencies, WASM/mobile friendly, exact RBAC filtering.
- **Negative**: Linear `O(N)` scan eventually degrades beyond ~500k–1M chunks or 768+/1536-dim vectors.

## Alternatives Rejected
- **`instant-distance` pure-Rust HNSW**: Unacceptable single-threaded build time (54.7 s @ 10k) and strictly worse latency + recall than `i8` scan.
- **Mandatory external vector DB (Qdrant/Milvus/etc.)**: Breaks single-app local-first offline packaging, idle RAM budgets, and mobile targets.

## Revisit Triggers
- Re-evaluate real-embedding recall (P4.3) and consider SIMD-accelerated IVF/PQ or HNSW (`usearch`) only when real user chunk libraries exceed ~500k–1M on desktop.
