# NEXUS — Stage 0 P0.2/S1 Search & Vector Benchmark Report

**Document ID**: `NEXUS-BENCH-P02-S1`  
**Status**: `validated` (measured locally; approved by user)  
**Resolves (Draft ADRs)**: `OQ-01` (FTS5 vs Tantivy), `OQ-02` (Vector backend)  
**Traces To**: `FR-ARCH-04`, `FR-SRCH-01`, `FR-CI-06`, `NFR-PERF-02`, `NFR-PERF-04`, `NFR-PERF-05`, `EC-01`  
**Reproducible Harness**: [main.rs](../../prototypes/p02_search_bench/src/main.rs) · [Cargo.toml](../../prototypes/p02_search_bench/Cargo.toml)  
**Raw JSON Output**: `C:\nexus-bench\results.json` (kept outside `I:\nexus` per `ENV-01`)

## 1. Test Environment & Locked Versions
- **OS / CPU / RAM**: Windows 11 Pro 26H2 (`10.0.26300`) · Intel Core i7-9750H (6C/12T) · 15.8 GB RAM
- **Toolchain**: `rustc 1.99.1`, `cargo 1.99.1`, target `x86_64-pc-windows-gnullvm`, `--release` (`opt-level=3`, `lto="thin"`, `codegen-units=1`), `clang` (LLVM-MinGW UCRT)
- **Disk Footprint**: `I:\nexus` = **0.14 MB** · `C:\nexus-bench` = **794.5 MB** (target cache + JSON; ephemeral DB/index dirs deleted after each run)
- **Locked Direct Crates** (`Cargo.lock`): `rusqlite 0.44.0` (`bundled` SQLite via `libsqlite3-sys 0.41.0`), `tantivy 0.27.0`, `instant-distance 0.6.1`, `unicode-normalization 0.1.26`, `sysinfo 0.40.5`, `clap 4.6.10`, `serde 1.0.230`, `serde_json 1.0.157` (all compiled cleanly on `gnullvm` with zero C/linker errors; **license audit for transitive deps still scheduled in P0.2/S3**).
- **Corpus**: Seeded deterministic synthetic records (`seed = 2026_12_22`), 10% Unicode/multilingual (`café`/NFD `café`, CJK `年度报告`, Arabic RTL `تقرير_المشروع`, Cyrillic, Hindi, emoji `🚀`), 24–48 word bodies, 1 planted needle (`zephyr_needle_42`), 60 iterations per query class.
- **Vector Data Caveat**: 384-dim unit-normalized synthetic clustered vectors (32 clusters, 40 queries). Measures **latency, RAM, footprint, and ANN recall@10 vs exact `f32`** — NOT real embedding-model semantic quality (deferred to P4.3).

## 2. Full-Text & Metadata Search Results (`sqlite_fts5` vs `tantivy`)

### 2.1 Throughput, Footprint, Memory & Integrity
| Scale | Engine | Ingest (ms) | Throughput (files/s) | Incr. 1k* (ms) | Rebuild (ms) | Disk Size (MB) | RSS After Ingest (MB) | Integrity | Needle Hits |
|---:|---|---:|---:|---:|---:|---:|---:|---|---:|
| **10k** | `sqlite_fts5` | 185.2 | 53,998 | **80.4** | **41.7** | 13.39 | 26.3 | `ok` | 1 |
| **10k** | `tantivy` | **173.3** | **57,709** | 145.1 | 176.0 | **1.38** | **21.0** | `ok` | 1 |
| **100k** | `sqlite_fts5` | 2,445.8 | 40,886 | **47.1** | **765.3** | 141.59 | 147.6 | `ok` | 1 |
| **100k** | `tantivy` | **897.4** | **111,431** | 200.0 | 1,116.5 | **13.56** | **91.1** | `ok` | 1 |
| **500k** | `sqlite_fts5` | 14,526.3 | 34,420 | **62.4** | 5,641.0 | 682.61 | 394.9 | `ok` | 1 |
| **500k** | `tantivy` | **3,980.9** | **125,600** | 301.2 | **4,562.6** | **64.98** | **355.0** | `ok` | 1 |

*\*Incremental 1k batch = 500 updates + 250 inserts + 250 deletes in one transaction/commit.*  
*Fair-comparison note: SQLite stores full `body` text inside the canonical `files` table (`content='files'`), whereas Tantivy indexed `body` as `TEXT` (non-`STORED`). So SQLite's 682.6 MB includes canonical text + B-trees + FTS5, while Tantivy's 65.0 MB is pure secondary search index.*

### 2.2 Query Latencies — p50 / p95 / p99 (ms, 60 iterations)
| Scale | Engine | Filename (p50/p95/p99) | Metadata Filter+Sort (p50/p95/p99) | FTS BM25 (p50/p95/p99) | Prefix / Fuzzy* (p50/p95/p99) |
|---:|---|---:|---:|---:|---:|
| **10k** | `sqlite_fts5` | 0.09 / 0.34 / 0.40 | 0.33 / 0.38 / 0.52 | 2.15 / 2.68 / 4.82 | 0.21 / 0.74 / 0.95 |
| **10k** | `tantivy` | **0.01 / 0.03 / 0.13** | **0.04 / 0.06 / 0.23** | **0.22 / 0.27 / 0.35** | **0.06 / 0.06 / 0.16** |
| **100k** | `sqlite_fts5` | 0.75 / 3.33 / 4.18 | 5.34 / 8.32 / 17.65 | 22.32 / 23.67 / 24.60 | 1.75 / 6.99 / 7.68 |
| **100k** | `tantivy` | **0.08 / 0.13 / 0.27** | **0.43 / 0.51 / 1.14** | **2.17 / 3.73 / 4.42** | **0.52 / 0.56 / 0.65** |
| **500k** | `sqlite_fts5` | 5.58 / 29.23 / 42.52 | 276.20 / **339.57** / 350.09 | 121.00 / **141.14** / 149.04 | 9.04 / 34.63 / 36.26 |
| **500k** | `tantivy` | **0.29 / 0.42 / 1.18** | **3.31 / 3.79 / 5.71** | **10.42 / 18.72 / 23.46** | **2.04 / 3.30 / 3.64** |

*\*SQLite FTS5 `unicode61` supports prefix (`arch*`) only — no built-in Levenshtein fuzzy search. Tantivy column reports native edit-distance-1 `FuzzyTermQuery`.*

## 3. Vector Search Results (384-dim Synthetic Clustered)

| Scale | Backend | Build (ms) | Est. Size (MB) | RSS After Build (MB) | Top-10 p50 / p95 / p99 (ms) | Recall@10 | Status |
|---:|---|---:|---:|---:|---:|---:|---|
| **10k** | `exact_f32_scan` | 0.0 | 14.65 | 28.7 | 5.23 / 5.89 / 5.92 | **1.000** | Measured |
| **10k** | `quantized_i8_scan` | **18.0** | **3.66** | 32.3 | **0.94 / 1.09 / 1.53** | **0.990** | Measured |
| **10k** | `hnsw_instant_distance` | 54,741.0 | 15.26 | 48.1 | 3.10 / 3.59 / 3.68 | 0.883 | Measured |
| **100k** | `exact_f32_scan` | 0.0 | 146.48 | 173.5 | 40.06 / 50.51 / 56.22 | **1.000** | Measured |
| **100k** | `quantized_i8_scan` | **168.2** | **36.62** | 201.5 | **8.37 / 8.82 / 8.94** | **0.980** | Measured |
| **100k** | `hnsw_instant_distance` | — | — | — | — | — | Skipped (>10k cap; initial run stalled >3.5 min) |
| **500k** | `exact_f32_scan` | 0.0 | 732.42 | 815.2 | 198.72 / 251.26 / 263.99 | **1.000** | Measured |
| **500k** | `quantized_i8_scan` | **741.7** | **183.11** | 937.5 | **44.06 / 46.55 / 51.25** | **0.983** | Measured |
| **500k** | `hnsw_instant_distance` | — | — | — | — | — | Skipped (>10k cap) |

## 4. Key Findings & Gotchas Discovered
1. **Unit-test tokenizer catch**: Tantivy's `TermQuery` bypasses field tokenization. Querying `zephyr_needle_42` directly returned **0 hits** while SQLite returned **1** because the default tokenizer splits on `_`. Routing through `QueryParser` fixed parity (1 vs 1). **Design implication**: Store exact identifiers/paths in `STRING` fields and always pass user text through the analyzer.
2. **SQLite metadata sort bottleneck at 500k**: Without a covering `(ext, tag, mtime)` index, `sqlite_fts5` metadata filter+sort p95 hit **339.57 ms** — breaching the provisional 150 ms `NFR-PERF-02` budget! Tantivy columnar fast fields hit **3.79 ms** (**89× faster**).
3. **Incremental writes favor SQLite**: For 1k mixed updates/inserts/deletes, SQLite was **4.8× faster** at 500k (62.4 ms vs 301.2 ms) with native ACID durability.
4. **Pure-Rust `instant-distance` HNSW is dominated up to 10k+**: Single-threaded build took **54.7 s** for 10k 384-dim vectors and was **3.3× slower at query time** with lower recall (`0.883`) than `quantized_i8_scan` (`18 ms` build, `1.09 ms` p95, `0.990` recall).
5. **Bulk ingest RSS vs idle target (`NFR-PERF-04`)**: Peak RSS during 500k ingest reached 355–395 MB (and 938 MB during active 500k vector benchmarking holding both `f32` and `i8` arrays in RAM). Idle memory (`<150 MB` desktop / `<100 MB` mobile) MUST be measured **at rest** with mmap/bounded writer heap dropped after indexing!

## 5. Provisional Budget Comparison (`NFR-PERF-02`)
| Provisional Target | 10k | 100k | 500k (`tantivy`) | 500k (`sqlite_fts5`) |
|---|---|---|---|---|
| Filename p95 `< 100 ms` | Pass (0.03 / 0.34 ms) | Pass (0.13 / 3.33 ms) | **Pass (0.42 ms)** | Pass (29.23 ms) |
| Metadata p95 `< 150 ms` | Pass (0.06 / 0.38 ms) | Pass (0.51 / 8.32 ms) | **Pass (3.79 ms)** | **Fail (339.57 ms)** |
| FTS BM25 p95 (informational) | 0.27 / 2.68 ms | 3.73 / 23.67 ms | **18.72 ms** | 141.14 ms |

## 6. Draft Architectural Recommendations (For P0.3 ADRs)
- **`OQ-01` — Hybrid Canonical SQLite + Rebuildable Tantivy Index (Recommended)**:
  - Keep **SQLite** as the single source of truth for canonical metadata, tags, collections, audit logs, ACID updates, and knowledge-graph projections (add covering indexes for direct SQL fallback).
  - Run **Tantivy** as a rebuildable secondary search index (sync via transactional outbox/generation counter to prevent dual-write drift). Gives **0.42 ms filename, 3.79 ms metadata, 18.72 ms BM25, 3.30 ms fuzzy typo-tolerance, and 125k files/s ingest** at only **65 MB** index size for 500k files.
  - On severely RAM-constrained mobile/Web targets, allow SQLite-only FTS5 mode via trait abstraction if P0.2/S2 shows Tantivy WASM/mobile overhead is undesirable.
- **`OQ-02` — Permission-Aware `i8` Scalar-Quantized Scan + Optional `f32` Rerank (Recommended for v1)**:
  - Up to **500k chunks**, pure-Rust `i8` flat scan achieves **46.55 ms p95**, **0.983 recall@10**, **183 MB footprint** (4× smaller than `f32`), **742 ms build**, trivial incremental insert/delete, zero C dependencies, and **exact permission/root pre-filtering** (eliminating post-filter recall collapse).
  - Reject `instant-distance` HNSW at 384-dim. Revisit SIMD/IVF/HNSW only if real chunk libraries exceed ~500k–1M on desktop (evaluated with real embeddings in P4.3).

## 7. Remaining Limitations (Tracked)
- Synthetic corpus lacks real PDF/DOCX noise, long multi-page documents, and skewed term distributions (re-test on real corpus in P3.3).
- 1M file scale and 10 GB / 100 GB media benchmarks not yet executed (`ENV-01` disk constraint on `I:`).
- `energy`, cold/warm app startup, and steady-state idle RSS require the Flutter–Rust prototype (P0.2/S2).
- Full transitive crate license/CVE audit (`cargo-deny` / RustSec) scheduled for P0.2/S3.
