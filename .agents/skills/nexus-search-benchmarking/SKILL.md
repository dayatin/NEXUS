---
name: nexus-search-benchmarking
description: >-
  Use when benchmarking or tuning SQLite FTS5, Tantivy, covering indexes, or i8 quantized vector retrieval performance and recall.
---

# nexus search benchmarking

## Procedure

1. Read `docs/stage0/P0_2_SEARCH_BENCHMARK_REPORT.md` and `docs/architecture/BENCHMARK_BUDGETS.md`.
2. Isolate `CARGO_TARGET_DIR` and temporary corpora to `C:\nexus-bench\` (keep `I:\nexus` lean).
3. Measure ingest rate, incremental 1k updates, p50/p95/p99 latency, RSS, disk size, rebuild time, and recall@10.
4. Route text queries through field analyzers and keep exact paths in `STRING` fields.
5. Record exact hardware, versions, and raw JSON outputs with zero fabricated figures.
