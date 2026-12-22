# NEXUS — Performance, Resource & Benchmark Budgets

**Document ID**: `NEXUS-PERF-001`  
**Status**: `validated` (Stage 0 closed; approved by user)  
**Traces To**: `NFR-PERF-01..05`, `NFR-RES-01`, `NFR-REL-01`, [P0_2_SEARCH_BENCHMARK_REPORT.md](../stage0/P0_2_SEARCH_BENCHMARK_REPORT.md), [P0_2_BRIDGE_REPORT.md](../stage0/P0_2_BRIDGE_REPORT.md)

> **Honesty Rule**: Budgets are marked **`Evidence-Backed`** only where measured in P0.2 on real hardware (`i7-9750H`, 15.8 GB RAM, `x86_64-pc-windows-gnullvm` `--release`). Targets without an app build yet remain explicitly **`Provisional (Pending Measurement)`**.

## 1. Performance Budget Ledger

| Metric | Target Budget | P0.2 Measured Baseline | Status | Next Validation Gate |
|---|---:|---:|---|---|
| **Warm startup** | `< 1.0 s` | Not yet measured (no Flutter app) | `Provisional` | P2.1 / P2.2 AOT |
| **Cold startup** | `< 2.0 s` | Not yet measured (no Flutter app) | `Provisional` | P2.1 / P2.2 AOT |
| **UI frame rate** | `60 FPS` (16.6 ms/frame) | Not yet measured | `Provisional` | P2.1 / P9.1 |
| **Sustained idle CPU** | `< 1%` | Not yet measured | `Provisional` | P2.3 / P9.1 |
| **Idle RAM — Desktop** *(excl. models/editors/media)* | `< 150 MB` | *Peak ingest 355 MB @ 500k; idle AOT unmeasured* | `Provisional` | P2.2 / P3.3 |
| **Idle RAM — Mobile** *(excl. models/editors/media)* | `< 100 MB` | Not yet measured | `Provisional` | P2.2 / P9.1 |
| **Filename search p95 (500k files)** | `< 100 ms` | **0.42 ms** (Tantivy) / 29.23 ms (SQLite) | `Evidence-Backed` *(synthetic)* | P3.3 (real corpus) |
| **Metadata filter+sort p95 (500k files)** | `< 150 ms` | **3.79 ms** (Tantivy) / *339.57 ms SQLite w/o covering idx* | `Evidence-Backed` *(synthetic)* | P3.3 (real corpus + covering idx) |
| **Full-text BM25 p95 (500k files)** | `< 100 ms` | **18.72 ms** (Tantivy) / 141.14 ms (SQLite FTS5) | `Evidence-Backed` *(synthetic)* | P3.3 (real docs) |
| **Fuzzy typo-1 p95 (500k files)** | `< 50 ms` | **3.30 ms** (Tantivy) | `Evidence-Backed` *(synthetic)* | P3.3 |
| **Vector top-10 p95 (500k × 384-dim `i8`)** | `< 100 ms` | **46.55 ms** (`recall@10 = 0.983`, 183 MB) | `Evidence-Backed` *(synthetic)* | P4.3 (real embeddings) |
| **Bridge round-trip p95 (20 items / 64 KB)** | `< 1.0 ms` | **0.067 ms** (67 µs, `dart:ffi` spike) | `Evidence-Backed` *(spike)* | P1.1 (`flutter_rust_bridge`) |
| **Bulk ingest throughput (500k synth.)** | `> 25k files/s` | **125,600/s** (Tantivy) / 34,420/s (SQLite) | `Evidence-Backed` *(synthetic)* | P3.1 (real disk IO) |
| **Crash-free sessions** | `> 99.9%` | Not yet measured | `Provisional` | P9.1 |
| **Scale: 1M files** | Report latency/RAM/disk | Not yet run | `Pending` | P9.1 (adequate disk/RAM) |
| **Media libraries: 10 GB / 100 GB** | Report throughput/cache/energy | Not yet run (`ENV-01` disk limit) | `Pending` | P4.2 / P9.1 |

## 2. Adaptive Resource-Management Policy (`NFR-RES-01`)
| Signal | Normal Mode | Constrained / Throttled Mode | Pause / Defer Threshold |
|---|---|---|---|
| **Battery (laptop/mobile)** | AC power: full bounded pool | On battery `< 50%`: half workers, skip heavy video/AI | `< 20%` or Low Power Mode: pause background index/OCR/AI |
| **Thermal state** | Nominal: full bounded pool | Fair/Elevated: reduce concurrency 50%, add yield | Serious/Critical: pause media/AI jobs, notify Activity view |
| **Available RAM** | `> 30%` free | `< 20%` free: drop Tantivy writer heap, cap batch sizes | `< 10%` free: unload optional AI models & pause indexing |
| **Network** | Unmetered Wi-Fi/Ethernet | Metered: defer large sync chunks (opt-in override) | Offline: queue opt-in cloud/sync jobs cleanly |
| **Cache / Index Disk Cap** | User-configurable (default e.g. 2 GB thumbs/cache) | `> 85%` cap: LRU evict regenerable thumbs first | Disk free `< 1 GB`: stop cache/index growth; never corrupt canonical DB (`EC-07`) |

## 3. CI Regression Gate Policy (Activated in P1.3 / P3.3+)
- Warn on **> 15%** latency/size/memory regression vs rolling baseline; fail release gate on **> 25%** regression without documented justification & ADR update.
- Always separate **machine benchmark time** from model-token budgets, and never compare debug builds against release budgets.
