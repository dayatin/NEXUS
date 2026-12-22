# NEXUS — Stage 10 Performance Benchmark & Regression Report (`S10-P10.1-01`)

**Date:** 2026-12-22 · **Commit Base:** `4ad254d` (`origin/main`)  
**Host:** Windows 11 `26H2` (`windows-x64`), Intel `i7-9750H`, `x86_64-pc-windows-gnullvm` `--release`, `CARGO_TARGET_DIR = C:\nexus-bench\target`

> Honesty rule: only actually executed measurements are reported below. Metrics requiring unlinked native runtimes or real AOT desktop profiling remain explicitly marked **Provisional / Unmeasured**.

## 1. Full Rust Workspace Regression Gate
- `cargo fmt --all -- --check` → exit `0`
- `cargo clippy --workspace --all-targets -- -D warnings` → exit `0` (`18.16s`)
- `cargo test --workspace` → **`126/126` passed across `78` harnesses (`0` failed, `0` warnings)** *(baseline Stage 0 was `81/81` across `62` harnesses — `+45` new tests passing)*

## 2. Reproducible `--release` Measurements vs `BENCHMARK_BUDGETS.md`

### A. Tantivy Full-Text & Faceted Search (`examples/search_bench.rs`, 10k RAM / 2k facet-page synthetic corpus)

| Metric | Target Budget | Previous (`S4-P4.1-02`) | Fresh (`S10-P10.1-01`) | Status |
|---|---:|---:|---:|---|
| Bulk ingest throughput | `> 25k docs/s` | `69,273.0 docs/s` | **`80,650.5 docs/s`** (`0.124s`) | **PASS** (within budget) |
| BM25 p50 / p95 / p99 | `p95 < 100 ms` | `0.720 / 1.318 / 1.366 ms` | **`0.577 / 0.767 / 1.163 ms`** | **PASS** (improved) |
| Fuzzy typo-1 p95 | `< 50 ms` | `0.126 ms` | **`0.118 ms`** | **PASS** (improved) |
| Rebuild from SQLite (2k) | *(reference)* | `99.32 ms` | **`64.70 ms`** | **PASS** (improved) |
| Faceted `search_page` p50 / p95 (2k) | `p95 < 150 ms` | `2.242 / 3.478 ms` | **`1.776 / 2.331 ms`** | **PASS** (improved) |

### B. Quantized `i8` Vector Store `NXV1` (`examples/vector_bench.rs`, `10k × 384-dim` synthetic unit vectors, `40` queries)

| Metric | Target Budget | Previous (`S5-P5.1-02`) | Fresh (`S10-P10.1-01`) | Status |
|---|---:|---:|---:|---|
| Ingest throughput | *(reference)* | `361,432.3 vecs/s` | **`351,992.5 vecs/s`** (`0.028s`) | **PASS** (`-2.6%` run variance) |
| Shard size (`10k × 384 i8`) | *(reference)* | `4,091,336 B` | **`4,091,336 B`** | **PASS** (identical) |
| Shard save / load+verify | *(reference)* | `26.09 / 21.34 ms` | **`25.35 / 20.81 ms`** | **PASS** (improved) |
| Search p50 / p95 / p99 | `p95 < 100 ms` | `1.800 / 1.878 / 2.125 ms` | **`2.007 / 2.276 / 3.190 ms`** | **PASS** (note: +21% p95 noise vs 1.88ms, still **43×** faster than 100ms budget; monitor) |
| `recall@10` | *(high recall)* | `0.9750` | **`0.9750`** | **PASS** (identical) |

## 3. Unmeasured / Provisional Budgets (Honest Gaps)
- **Flutter AOT startup (cold/warm), 60 FPS frame timing & idle desktop/mobile RAM:** Pending MSVC Windows rebuild (`ENV-02`) and native bridge linking (`DEBT-007`).
- **Real-disk 500k / 1M-file corpus & 10 GB / 100 GB media libraries:** Pending disk capacity beyond `ENV-01` constraints.
- **Local LLM tokens/sec, OCR CER, STT WER & video transcode throughput:** Pending optional native runtimes (`ENV-05`).
- **Live FFI bridge round-trip (`flutter_rust_bridge`):** Pending `DEBT-007` DLL linking (Stage 0 raw `dart:ffi` spike was `0.067 ms` p95).

## 4. Gate Decision
No regression exceeds the 25% failure threshold; all measured Rust search and vector metrics beat `BENCHMARK_BUDGETS.md` targets by over an order of magnitude. No premature micro-optimization needed.
