---
name: nexus-wf-benchmarking
description: >-
  Use when running reproducible performance or memory benchmarks and checking regression gates.
---

# nexus wf benchmarking

## Procedure

1. Use release builds (`--release` / AOT) and isolate temp data to `C:\nexus-bench\`.
2. Record OS, CPU, RAM, compiler, seed, corpus scale, and raw JSON output.
3. Compare p50/p95/p99, throughput, RSS, and disk footprint against `docs/architecture/BENCHMARK_BUDGETS.md`.
4. Flag `>15%` regressions as warnings and `>25%` as release-gate failures.
5. Distinguish synthetic vs real-corpus measurements honestly.
