# NEXUS — Stage 0 Phase P0.2 Summary & P0.3 Entry Gate

**Document ID**: `NEXUS-SUM-P02`  
**Status**: `validated` (Phase P0.2 closed with user approval; ready for P0.3)

## 1. Evidence Links
- **P0.2/S1** (`validated`): [P0_2_SEARCH_BENCHMARK_REPORT.md](./P0_2_SEARCH_BENCHMARK_REPORT.md) — SQLite FTS5 vs Tantivy + vector scan (10k/100k/500k)
- **P0.2/S2** (`validated`): [P0_2_BRIDGE_REPORT.md](./P0_2_BRIDGE_REPORT.md) — Dart `dart:ffi` ↔ Rust `cdylib` prototype, 10k stress bench, `wasm32` check
- **P0.2/S3** (`implemented`): [P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md](./P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md) — WS-3/4/5/6 audits + real 209-crate transitive license scan

## 2. Open Questions Resolution Table (`OQ-01`–`OQ-09`)

| ID | Topic | Status After P0.2 | Recommendation / Next Owner |
|---|---|---|---|
| `OQ-01` | FTS5 vs Tantivy | Draft ADR ready | Hybrid: **canonical SQLite + rebuildable Tantivy** (0.42 ms fn, 3.79 ms meta, 18.7 ms BM25, 3.3 ms fuzzy @ 500k); SQLite-only fallback option for constrained mobile/Web → finalize in **P0.3** |
| `OQ-02` | Vector backend | Draft ADR ready | Pure-Rust **permission-aware `i8` quantized scan** (46.5 ms p95, 0.983 recall, 183 MB @ 500k); reject `instant-distance` HNSW → finalize in **P0.3** |
| `OQ-03` | Flutter–Rust bridge | Draft ADR ready | **`flutter_rust_bridge` stable `2.x`** behind thin `nexus_api` facade (avoid manual `unsafe` out-param bugs caught in S2) → finalize in **P0.3**, validate cross-OS in **P1.1/P1.3 CI** |
| `OQ-04` | Editing / media / OCR deps & licenses | Draft matrix ready | Avoid AGPL MuPDF, GPL FFmpeg (`libx264`/`libx265`), and `nonfree` (`libfdk_aac`); flag PDFium/OOXML/HEVC/AAC patents & round-trip limits honestly → finalize in **P0.3** |
| `OQ-05` | Disk space (`I:` 15.9 GB free) | Partially mitigated | Scratch/target isolated to `C:\nexus-bench` (`I:\nexus` = 0.2 MB); dedicated storage still needed before 10 GB / 100 GB media benchmarks |
| `OQ-06` | Missing local SDKs/tools | Documented | `ENV-02` (VS C++), `ENV-03` (Android `cmdline-tools`), `ENV-04` (`gh`), `ENV-05` (`ffmpeg`/`tesseract`/`cmake`) tracked; CI runners cover cross-OS builds |
| `OQ-07` | **NEXUS monorepo license** | **OPEN — User decision required** | Required before creating `LICENSE` and `cargo-deny` allowlist in **P0.3 / P1.1** |
| `OQ-08` | Local AI runtime | Draft matrix ready | Provider-neutral traits: **`ort` (ONNX Runtime)** + optional **`llama.cpp`** / **`whisper.cpp`** + OS-native OCR/accelerators; zero giant models bundled in core installer → finalize in **P0.3** |
| `OQ-09` | Antigravity config schema | Deferred (as planned) | Verify installed IDE customization schema in **P1.2** |

## 3. Readiness for Phase P0.3 (Architecture & Final Budgets)
All technical research, prototype benchmarks, and lockfile license audits required for **P0.3** are complete. P0.3 will formalize:
1. Final ADRs (`ADR-001`–`ADR-005`) locking architecture, 20-module boundaries, bridge contract, search/vector engines, and AI/media policy.
2. Canonical SQLite DDL, migration strategy, Tantivy outbox sync, and security/E2E sync protocol specs.
3. Adaptive UI wireframes/token spec (16 views) + evidence-backed benchmark budgets (replacing provisional labels where measured, keeping unmeasured targets honestly marked *pending*).
