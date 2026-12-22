# ADR-003: Canonical SQLite + Rebuildable Tantivy Secondary Search Index

- **Status**: Accepted (Stage 0 → P0.3/S1)
- **Date**: 2026-12-22
- **Traces To**: `FR-ARCH-04`, `FR-SRCH-01`, `FR-SRCH-02`, `NFR-PERF-02`, `NFR-PERF-04`, `OQ-01`
- **Evidence**: [P0_2_SEARCH_BENCHMARK_REPORT.md](../stage0/P0_2_SEARCH_BENCHMARK_REPORT.md) (real 10k / 100k / 500k benchmarks on i7-9750H)

## Context
NEXUS needs ACID reliability for canonical metadata, tags, collections, audit logs, and knowledge-graph edges, **and** sub-100 ms filename / sub-150 ms metadata / fast multilingual BM25 + typo-tolerant full-text search up to 500k+ files.

Measured P0.2/S1 results at **500,000 files**:
- Bulk ingest: Tantivy **125,600/s (3.98 s)** vs SQLite FTS5 **34,420/s (14.53 s)** (3.65× faster).
- Incremental 1k tx: SQLite **62.4 ms** vs Tantivy **301.2 ms** (SQLite 4.8× faster).
- Filename p95: Tantivy **0.42 ms** vs SQLite **29.23 ms** (70× faster).
- Metadata filter+sort p95: Tantivy **3.79 ms** vs SQLite **339.57 ms** *(breached 150 ms provisional budget!)*.
- FTS BM25 p95: Tantivy **18.72 ms** vs SQLite **141.14 ms** (7.5× faster).
- Fuzzy typo-1 p95: Tantivy **3.30 ms** vs SQLite prefix-only **34.63 ms** (SQLite lacks Levenshtein fuzzy).
- Disk footprint: Tantivy **64.98 MB** secondary index (vs 682.61 MB SQLite canonical+FTS5).

## Decision
1. Use **SQLite (WAL mode)** as the **single canonical source of truth** for files, roots, identities, metadata, tags, collections, jobs, audit logs, sync state, and knowledge-graph relational projections.
2. Use **Tantivy** as the **rebuildable secondary search engine** on desktop (and capable mobile targets), kept consistent with SQLite via a **transactional `search_outbox` + monotonic generation counter** — preventing silent dual-write drift and allowing full rebuild at any time.
3. Store exact identifiers/paths in `STRING` fields and always route user text queries through the field analyzer (mitigating the `_`-splitting `TermQuery` pitfall discovered in P0.2/S1 unit tests).
4. Provide a **SQLite FTS5 fallback trait implementation** (with covering `(ext, tag, mtime)` B-tree indexes!) for Web/PWA or severely RAM-constrained targets where Tantivy mmap/threads are undesirable.
5. Bound/drop Tantivy writer heap after bulk indexing to stay within idle-memory budgets (`NFR-PERF-04`).

## Consequences
- **Positive**: Meets provisional search budgets with huge headroom at 500k files; native typo tolerance and multilingual analysis; ACID durability; crash-safe rebuildability.
- **Negative**: Adds outbox reconciliation logic and two storage artifacts (canonical DB + rebuildable index dir).

## Alternatives Rejected
- **SQLite FTS5 only (desktop)**: Metadata filter+sort hit 339.6 ms at 500k and lacks native Levenshtein fuzzy search.
- **Tantivy as canonical store**: Weak transactional updates (4.8× slower on 1k batches) and unsuitable for relational joins, audit logs, and knowledge-graph projections.

## Revisit Triggers
- Re-benchmark on real multi-page extracted PDF/DOCX text in P3.3 and verify Tantivy WASM/mobile RSS in P2.2.
