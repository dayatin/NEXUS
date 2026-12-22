# NEXUS — Phase P0.2 Research & Benchmark Brief

**Document ID**: `NEXUS-RES-P02`  
**Status**: `validated` (brief approved; **no P0.2 experiments have been executed yet**)  
**Purpose**: Define exact prototypes, benchmarks, comparison criteria, and audits required before P0.3 locks in architecture, dependencies, and final performance budgets.

## 1. Entry Gate (Prerequisites Before Starting P0.2)
1. **User Approval**: P0.1/S2 closed as `validated` + explicit P0.2 subphase plan approved.
2. **Disk Space Resolution (`ENV-01`)**: `I:` currently has **15.9 GB free**. Before building Rust caches, downloading models, or creating 10 GB / 100 GB media fixtures, decide one of:
   - Put Cargo `CARGO_TARGET_DIR` and benchmark fixtures on a larger drive / external SSD (note `C:` has **61.6 GB free** — sufficient for prototypes + 10k/100k synthetic metadata & 10 GB media, tight for 100 GB).
   - Use sparse/procedural fixture generation for metadata scales (500k/1M) and document if 100 GB media benchmark runs on alternate hardware or CI/external storage.
3. **Optional Local Tooling (`ENV-02/03/05`)**:
   - Required only if running Windows/Android native prototypes locally: VS C++ Build Tools (`ENV-02`) and Android `cmdline-tools` (`ENV-03`).
   - Web/PWA (`wasm32-unknown-unknown` + Chrome) and Rust `x86_64-pc-windows-gnullvm` CLI benchmarks can run immediately without VS C++.

## 2. Workstreams & Decision Criteria

### WS-1: Flutter–Rust Bridge Prototype (`OQ-03`, `FR-ARCH-02`)
- **Spike**: Minimal Flutter UI + Rust crate exchanging typed structs, streams (progress/search results), errors, cancellation tokens, and binary buffers (thumbnail bytes).
- **Evaluate**: `flutter_rust_bridge` (latest stable) vs manual `dart:ffi` / C ABI; check `wasm32` / Web support, async runtime integration (`tokio`), build complexity across Win/Linux/macOS/Android/iOS/Web, and debug/release binary size.
- **Pass Criteria**: Round-trip call overhead measured (target < 1 ms for metadata batch), zero memory leaks in stress loop (10k calls), clean error marshalling, viable codegen workflow.

### WS-2: Database, Full-Text & Vector Search Benchmarks (`OQ-01`, `OQ-02`, `FR-ARCH-04`, `NFR-PERF-02/04/05`)
- **Synthetic + Real Corpus**:
  - File/metadata scales: **10k**, **100k**, **500k** (optional **1M**) records including Unicode/NFC/NFD/CJK/RTL/emoji filenames (`EC-01`).
  - Realistic text corpus (mixed docs/code/markdown) for FTS recall & snippet highlighting.
  - Embedding vectors (e.g., 384-dim & 768-dim float32 / quantized int8) for vector search memory & recall@10.
- **Head-to-Head Candidates**:
  - **SQLite FTS5** (single-file simplicity, ACID with canonical metadata, zero dual-write drift) vs **Tantivy** (BM25 ranking, typo/fuzzy, faceting, throughput, larger index/RAM/dual-write sync complexity).
  - **Vector**: Exact/quantized brute-force scan vs `sqlite-vec` vs HNSW crate (e.g., `usearch`/pure-Rust) across 10k–500k chunks.
- **Required Measurements**: Indexing throughput (files/s), incremental update/delete latency, query p50/p95/p99 (filename, metadata, FTS, hybrid), recall@10, peak/idle RAM, index disk size vs source size, rebuild time, crash/WAL recovery behavior, mobile footprint estimate.
- **Decision Gate**: Produce ADR selecting primary FTS + vector architecture and update `NFR-PERF-01..05` budgets from *provisional* to *evidence-backed*.

### WS-3: Filesystem Adapters & Media Fixture Feasibility (`FR-FM-01/02`, `NFR-PERF-05`)
- Evaluate cross-platform watcher crate (e.g., `notify`) vs thin platform adapters (`ReadDirectoryChangesW`, `inotify`, `FSEvents`), handling renames, symlink loops, revoked perms, and unmounts.
- Define reproducible media benchmark fixtures (**10 GB** and **100 GB** plans; skip checking binaries into Git).

### WS-4: Document, OCR, Media & Editing Dependencies (`OQ-04`, `FR-CI-01..05`, `FR-ED-02/03`)
- Compare candidate libraries for each row of `FORMAT_MATRIX.md` across:
  1. Pure-Rust vs C/C++ FFI vs OS-native APIs vs sidecar subprocess
  2. Mobile/iOS/WASM compatibility
  3. **Round-trip fidelity** (especially PDF, DOCX, ODT, XLSX)
  4. Memory safety & fuzz history (`EC-08/09`)
  5. **License & patent redistribution** (flag GPL/AGPL, H.264/HEVC/AAC patents, LGPL dynamic linking requirements)

### WS-5: Local AI Inference & Hardware Routing (`OQ-08`, `FR-AI-01/02`)
- Evaluate local LLM & embedding runtimes (e.g., `llama.cpp`/GGUF bindings, `ort`/ONNX Runtime, Candle, LiteRT, Core ML) across CPU/GPU/NPU portability, model quantization, cold load time, RAM footprint, thermal/battery behavior, and licensing.
- Document minimum supported hardware profiles and honest graceful degradation when no accelerator/model is available (`EC-19`).

### WS-6: Security, Vulnerability & License Audit (`NFR-SEC-01`, `NFR-LIC-01`)
- Run/design audit checklist for every candidate dependency:
  - License SPDX identifier & compatibility with NEXUS target license (`OQ-07`)
  - Known CVEs / RustSec advisories / maintenance health
  - Native C/C++ unsafe attack surface (parsers/decoders)
  - Patent/codec redistribution restrictions (especially commercial or app-store builds)

## 3. Open Questions Traceability (`OQ-01`–`OQ-09`)

| Open Question | Handled In | Resolution Output |
|---|---|---|
| `OQ-01` (FTS5 vs Tantivy) | **P0.2 / WS-2** | Benchmark report + ADR |
| `OQ-02` (Vector backend) | **P0.2 / WS-2** | Benchmark report + ADR |
| `OQ-03` (Flutter–Rust bridge) | **P0.2 / WS-1** | Working prototype + ADR |
| `OQ-04` (Editing/media libs & licenses) | **P0.2 / WS-4 & WS-6** | Candidate approval table + license audit |
| `OQ-05` (`I:` 15.9 GB disk constraint) | **Pre-P0.2 gate (`ENV-01`)** | Storage/cache path decision |
| `OQ-06` (Missing host SDKs/tools) | **P0.2 / P1.3 / P2.2** | Selective install vs CI-only decision |
| `OQ-07` (NEXUS monorepo license) | Deferred → **P0.3 / P1.1** | User decision + `LICENSE` file |
| `OQ-08` (Local AI runtime) | **P0.2 / WS-5** | Runtime comparison + ADR |
| `OQ-09` (Antigravity config schema) | Deferred → **P1.2** | Verified against installed IDE docs |

## 4. Proposed P0.2 Subphase Split (For Future Approval)
- **P0.2/S1**: Rust toolchain/storage setup + FTS5 vs Tantivy & vector search benchmark harness (`WS-2`).
- **P0.2/S2**: Flutter–Rust bridge prototype (`WS-1`) — Web/CLI first unless `ENV-02`/`ENV-03` installed.
- **P0.2/S3**: Dependency, OCR/media/editing, local AI runtime, licensing & security audit (`WS-3/4/5/6`).
