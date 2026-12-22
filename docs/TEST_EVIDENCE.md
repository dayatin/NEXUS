# NEXUS — Test Evidence Register

**Baseline Commit:** `6073bae` · **Last Updated:** 2026-12-22 (`S0-P0.3-03`)  
**Source Run:** [S0_P0_3_01_BASELINE_VERIFICATION.md](stage0_recovery/S0_P0_3_01_BASELINE_VERIFICATION.md) & [S0_P0_1_02](stage0_recovery/S0_P0_1_02_RUST_ARCH_AND_DEPS_AUDIT.md)

## 1. Executed Test & Audit Runs

| Test ID | Suite / Command | Result | Exit | Duration | Date | Scope / Caveat |
|---|---|---|---:|---:|---|---|
| `TEST-RS-FMT` | `cargo fmt --all -- --check` | Pass | `0` | `0.7s` | 2026-12-22 | Formatting only |
| `TEST-RS-CLIPPY` | `cargo clippy --workspace --all-targets -- -D warnings` | Pass | `0` | `1.1s` | 2026-12-22 | Static lint only |
| `TEST-RS-ALL` | `cargo test --workspace` | **`81/81` passed (`62` harnesses, `0` failed, `0` ignored)** | `0` | `24.2s` | 2026-12-22 | Unit/integration tests on current Rust crates; no native media/LLM/net backends |
| `TEST-RS-WASM` | `cargo check -p nexus-kernel -p nexus-domain -p nexus-events --target wasm32-unknown-unknown` | Pass | `0` | `0.9s` | 2026-12-22 | Layer 0 compile check only |
| `TEST-RS-DENY` | `cargo deny check` | Pass (`0` errors; `1` unused lic + `6` dup warnings) | `0` | *(unrecorded)* | 2026-12-22 | `S0-P0.1-02` |
| `TEST-RS-AUDIT` | `cargo audit` | **`0` CVEs** (`231` deps vs `1,673` advisories) | `0` | *(unrecorded)* | 2026-12-22 | `S0-P0.1-02` |
| `TEST-FL-ANALYZE` | `flutter analyze` | **`No issues found!`** | `0` | `16.7s` | 2026-12-22 | Flutter `3.38.4` |
| `TEST-FL-ALL` | `flutter test` | **`13/13` passed** | `0` | `12.2s` | 2026-12-22 | Shell/a11y/RTL/200%-scale/contracts against `UnlinkedEngineRepository` |
| `TEST-FL-WEB` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `37.2s` | 2026-12-22 | Web shell only (no Rust WASM linked) |
| `TEST-WIN-LAUNCH` | Local launch of repaired `C:\Users\daya\AppData\Local\Programs\NEXUS\nexus_app.exe` & portable copy | **`HasExited=False` after `4s`, title `NEXUS`** | `0` | `4s` each | 2026-12-22 | Verified fix for flattened `data/` dir (`6073bae`) |

## 2. Not Yet Executed (Honest Missing Evidence)
- `TEST-COV`: `cargo-llvm-cov` code-coverage percentage (deferred — Stage 10).
- `TEST-CI-MATRIX`: Live GitHub Actions re-run on `6073bae` (Windows `data/` fix) and full 6-platform matrix (`DEBT-005`).
- `TEST-FFI-LIVE`: Real Flutter ↔ Rust `flutter_rust_bridge` 2.13.0 round-trip (`BUG-004`).
- `TEST-EVAL-LIVE`: Real LLM RAG/citation/injection evals, real OCR CER, real STT WER, real PDF/Office round-trips (`BUG-003`).
- `TEST-FUZZ`: `cargo-fuzz` filesystem/archive/parser fuzzing (`S10-P10.2-01`).
- `TEST-E2E-APP`: Connected app E2E flows (`storage→browse`, `scan→search`, `edit→recover`, `sync`) (`S10-P10.3-01`).

## 3. Incremental Verification Log (Post-Stage 0)
| Test ID | Subphase | Command | Result | Exit | Duration | Date | Scope / Caveat |
|---|---|---|---|---:|---:|---|---|
| `TEST-FL-ANALYZE-S2P2301` | `S2-P2.3-01` | `flutter analyze` | **`No issues found!`** | `0` | `4.4s` | 2026-12-22 | Includes `rust_bridge_json_codec.dart`, `bridge_bootstrap*.dart`, `main.dart`, `bridge_codec_test.dart` |
| `TEST-FL-TEST-S2P2301` | `S2-P2.3-01` | `flutter test` | **`18/18` passed** | `0` | `12s` | 2026-12-22 | New `bridge_codec_test.dart` verifies JSON decode, `NexusError` unwrap, and honest unlinked fallback (`error code: 126` when `nexus_frb_glue.dll` absent) |
| `TEST-FL-WEB-S2P2301` | `S2-P2.3-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `57.8s` | 2026-12-22 | Confirms conditional import keeps Web build free of `dart:ffi`; Web stays honestly unlinked (`web: false`) |
| `TEST-FL-ANALYZE-S2P2302` | `S2-P2.3-02` | `flutter analyze` | **`No issues found!`** | `0` | `2.8s` | 2026-12-22 | Includes `connected_views.dart` and `connected_views_test.dart` |
| `TEST-FL-TEST-S2P2302` | `S2-P2.3-02` | `flutter test` | **`23/23` passed** | `0` | `~7s` | 2026-12-22 | Test-only `_FakeLinkedRepository` in `test/`; covers unlinked/empty/populated/pagination/index/error-retry |
| `TEST-FL-WEB-S2P2302` | `S2-P2.3-02` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `37.3s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S3P3101` | `S3-P3.1-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S3P3101` | `S3-P3.1-01` | `cargo clippy -p nexus-filesystem -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `2.24s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S3P3101` | `S3-P3.1-01` | `cargo test -p nexus-filesystem -p nexus-api` | **`14/14` passed** (`8` fs + `6` api) | `0` | `7.47s` build + `0.35s` run | 2026-12-22 | Live host volume detection, `/proc/self/mounts` parser, non-destructive probes, `refresh_root_availability` |
| `TEST-RS-FMT-S3P3102` | `S3-P3.1-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S3P3102` | `S3-P3.1-02` | `cargo clippy -p nexus-filesystem --all-targets -- -D warnings` | Pass | `0` | `2.02s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S3P3102` | `S3-P3.1-02` | `cargo test -p nexus-filesystem` | **`10/10` passed** | `0` | `3.09s` build + `0.02s` run | 2026-12-22 | Real junction/symlink escape, nested ancestor, NFC+NFD, ADS colon, exact `max_entries` truncation |
| `TEST-RS-FMT-S3P3201` | `S3-P3.2-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S3P3201` | `S3-P3.2-01` | `cargo clippy -p nexus-indexer --all-targets -- -D warnings` | Pass | `0` | `0.79s` | 2026-12-22 | After fixing `manual_ok_err` lint |
| `TEST-RS-TEST-S3P3201` | `S3-P3.2-01` | `cargo test -p nexus-indexer` | **`5/5` passed** | `0` | `1.69s` build + `0.35s` run | 2026-12-22 | Live create/rename/delete + overflow/`notify::Error`/`Flag::Rescan` fault injection |
| `TEST-RS-FMT-S3P3202` | `S3-P3.2-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S3P3202` | `S3-P3.2-02` | `cargo clippy -p nexus-storage -p nexus-indexer -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `0.94s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S3P3202` | `S3-P3.2-02` | `cargo test -p nexus-storage -p nexus-indexer -p nexus-api` | **`19/19` passed** (`6` storage + `7` indexer + `6` api) | `0` | `4.93s` build + `0.62s` run | 2026-12-22 | `file_id` & tag survival across rename/move + truncated scan recovery |
| `TEST-FL-ANALYZE-S3P3301` | `S3-P3.3-01` | `flutter analyze` | **`No issues found!`** | `0` | `39.5s` | 2026-12-22 | Includes upgraded `NexusBrowseView` & inspector tests |
| `TEST-FL-TEST-S3P3301` | `S3-P3.3-01` | `flutter test` | **`24/24` passed** | `0` | `~9s` | 2026-12-22 | Breadcrumbs, sort/filter, page-scoped badge, wide & compact metadata inspector |
| `TEST-FL-WEB-S3P3301` | `S3-P3.3-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `52.9s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-FL-ANALYZE-S3P3302` | `S3-P3.3-02` | `flutter analyze` | **`No issues found!`** | `0` | `3.0s` | 2026-12-22 | Includes `FileOpDto`, safe file ops, multi-select, undo, `_DestinationPromptDialog` |
| `TEST-FL-TEST-S3P3302` | `S3-P3.3-02` | `flutter test` | **`25/25` passed** | `0` | `~11s` | 2026-12-22 | Verified rename+undo, non-destructive copy, conflict error, multi-select batch move+undo & codec |
| `TEST-FL-WEB-S3P3302` | `S3-P3.3-02` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `40.6s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S4P4101` | `S4-P4.1-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S4P4101` | `S4-P4.1-01` | `cargo clippy -p nexus-search -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `7.38s` | 2026-12-22 | Zero warnings after `explicit_counter_loop` fix |
| `TEST-RS-TEST-S4P4101` | `S4-P4.1-01` | `cargo test -p nexus-search -p nexus-api` | **`12/12` passed** (`6` search + `6` api) | `0` | `13.90s` build + `1.15s` run | 2026-12-22 | Verified snippets, facets, offset pagination, outbox coalescing, bulk writer & cancel |
| `TEST-RS-FMT-S4P4102` | `S4-P4.1-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S4P4102` | `S4-P4.1-02` | `cargo clippy -p nexus-search --all-targets -- -D warnings` | Pass | `0` | `2.16s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S4P4102` | `S4-P4.1-02` | `cargo test -p nexus-search` | **`7/7` passed** | `0` | `9.60s` build + `0.22s` run | 2026-12-22 | Includes `3.0×` filename-boost ranking test |
| `TEST-RS-BENCH-S4P4102` | `S4-P4.1-02` | `cargo run --release -p nexus-search --example search_bench` | **Pass** (`10k` RAM / `2k` page) | `0` | `31.66s` build | 2026-12-22 | `ingest=69,273.0 docs/s`, `bm25 p50/p95/p99=0.720/1.318/1.366 ms`, `fuzzy p95=0.126 ms`, `rebuild(2k)=99.32 ms`, `search_page p50/p95=2.242/3.478 ms` (synthetic RAM; i7-9750H) |
| `TEST-FL-ANALYZE-S4P4102` | `S4-P4.1-02` | `flutter analyze` | **`No issues found!`** | `0` | `5.5s` | 2026-12-22 | Clean across upgraded `NexusSearchView` & DTOs |
| `TEST-FL-TEST-S4P4102` | `S4-P4.1-02` | `flutter test` | **`25/25` passed** | `0` | `~15s` | 2026-12-22 | Hydrated filenames, snippets, clickable facet chips, error retry |
| `TEST-FL-WEB-S4P4102` | `S4-P4.1-02` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `42.5s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S4P4201` | `S4-P4.2-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S4P4201` | `S4-P4.2-01` | `cargo clippy -p nexus-media -p nexus-documents -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `5.17s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S4P4201` | `S4-P4.2-01` | `cargo test -p nexus-media -p nexus-documents -p nexus-api` | **`17/17` passed** (`5` media + `6` docs + `6` api) | `0` | `12.81s` build + `0.65s` run | 2026-12-22 | PNG/GIF/BMP/JPEG/WebP headers, pixel-flood flag, PDF header/encrypt/page heuristic, unified `preview_file` |
| `TEST-RS-FMT-S4P4202` | `S4-P4.2-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting after `engine_slice2.rs` fmt |
| `TEST-RS-CLIPPY-S4P4202` | `S4-P4.2-02` | `cargo clippy -p nexus-media -p nexus-documents -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `1.07s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S4P4202` | `S4-P4.2-02` | `cargo test -p nexus-media -p nexus-documents -p nexus-api` | **`19/19` passed** (`6` media + `7` docs + `6` api) | `0` | — | 2026-12-22 | Removed duplicate `pub use av_header` caught by `rustdoc`; doctests clean |
| `TEST-RS-FMT-S4P4301` | `S4-P4.3-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S4P4301` | `S4-P4.3-01` | `cargo clippy -p nexus-documents --all-targets -- -D warnings` | Pass | `0` | `1.00s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S4P4301` | `S4-P4.3-01` | `cargo test -p nexus-documents` | **`10/10` passed** | `0` | `3.35s` build + `0.04s` run | 2026-12-22 | Flag-injection guard, missing-CLI `ModelUnavailable`, stored `.docx` XML, XXE check, DEFLATE honest refusal, zip-slip block |
| `TEST-RS-FMT-S4P4302` | `S4-P4.3-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S4P4302` | `S4-P4.3-02` | `cargo clippy -p nexus-media --all-targets -- -D warnings` | Pass | `0` | `0.72s` | 2026-12-22 | Zero warnings after dropping `Eq` on `SceneIndexEntry` |
| `TEST-RS-TEST-S4P4302` | `S4-P4.3-02` | `cargo test -p nexus-media` | **`9/9` passed** | `0` | `2.55s` build + `0.00s` run | 2026-12-22 | Similarity clustering + cap, scene timestamp provenance, SRT untrusted tagging, missing-STT `ModelUnavailable` |
| `TEST-RS-FMT-S5P5101` | `S5-P5.1-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S5P5101` | `S5-P5.1-01` | `cargo clippy -p nexus-semantic -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `4.32s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S5P5101` | `S5-P5.1-01` | `cargo test -p nexus-semantic -p nexus-api` | **`14/14` passed** (`8` semantic + `6` api) | `0` | `14.44s` build + `1.21s` run | 2026-12-22 | Loopback SSRF guard, real local HTTP `/api/embed`, `NXV1` shard reload, permission-isolated `hybrid_search` |
| `TEST-RS-FMT-S5P5102` | `S5-P5.1-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S5P5102` | `S5-P5.1-02` | `cargo clippy -p nexus-semantic -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `2.59s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S5P5102` | `S5-P5.1-02` | `cargo test -p nexus-semantic -p nexus-api` | **`14/14` passed** (`8` semantic + `6` api) | `0` | `6.75s` build + `1.15s` run | 2026-12-22 | Includes `hybrid_search_filtered` modality + root isolation |
| `TEST-RS-VBENCH-S5P5102` | `S5-P5.1-02` | `cargo run --release -p nexus-semantic --example vector_bench` | **Pass** (`10k × 384-dim`) | `0` | `14.00s` build | 2026-12-22 | `ingest=361,432.3 vecs/s` (`0.028s`), `shard=4,091,336 B`, `save=26.09 ms`, `load_verify=21.34 ms`, `search p50/p95/p99=1.800/1.878/2.125 ms`, `recall@10=0.9750` (synthetic RAM; i7-9750H) |
| `TEST-RS-FMT-S5P5201` | `S5-P5.2-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S5P5201` | `S5-P5.2-01` | `cargo clippy -p nexus-ai --all-targets -- -D warnings` | Pass | `0` | `0.73s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S5P5201` | `S5-P5.2-01` | `cargo test -p nexus-ai` | **`12/12` passed** | `0` | `2.17s` build + `0.22s` run | 2026-12-22 | Loopback LLM XML isolation, unreachable `ModelUnavailable`, throttled lightest-model routing + AI evals |
| `TEST-RS-FMT-S5P5202` | `S5-P5.2-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S5P5202` | `S5-P5.2-02` | `cargo clippy -p nexus-storage -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `5.08s` | 2026-12-22 | Zero warnings |
| `TEST-RS-TEST-S5P5202` | `S5-P5.2-02` | `cargo test -p nexus-storage -p nexus-api` | **`12/12` passed** (`6` storage + `6` api) | `0` | `15.28s` build + `0.89s` run | 2026-12-22 | Persistent SQLite `consent_grants` grant/reopen/revoke + audit trail |
| `TEST-FL-ANALYZE-S5P5202` | `S5-P5.2-02` | `flutter analyze` | **`No issues found!`** | `0` | `7.3s` | 2026-12-22 | Includes `NexusAiWorkspaceView` & RAG DTOs |
| `TEST-FL-TEST-S5P5202` | `S5-P5.2-02` | `flutter test` | **`26/26` passed** | `0` | `~22s` | 2026-12-22 | Verified AI Workspace unavailable fallback, citations, zero-egress badge & injection warning banner |
| `TEST-FL-WEB-S5P5202` | `S5-P5.2-02` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `47.4s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S5P5301` | `S5-P5.3-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting after removing duplicate `kg_ingest_file` in `slice3.rs` |
| `TEST-RS-CLIPPY-S5P5301` | `S5-P5.3-01` | `cargo clippy -p nexus-knowledge -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `1.69s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S5P5301` | `S5-P5.3-01` | `cargo test -p nexus-knowledge -p nexus-api` | **`10/10` passed** (`4` knowledge + `6` api) | `0` | `5.79s` build + `1.02s` run | 2026-12-22 | Includes `metadata_kg_ingestion_links_files_by_folder_format_and_tags` |
| `TEST-FL-ANALYZE-S5P5301` | `S5-P5.3-01` | `flutter analyze` | **`No issues found!`** | `0` | `2.3s` | 2026-12-22 | Includes `NexusKnowledgeGraphView`, `RelatedFileDto`, `getKgRelatedFiles` |
| `TEST-FL-TEST-S5P5301` | `S5-P5.3-01` | `flutter test` | **`27/27` passed** | `0` | `12s` | 2026-12-22 | Added KG exploration & empty-state test; updated `Ctrl+K` assertion |
| `TEST-FL-WEB-S5P5301` | `S5-P5.3-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `53.8s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S5P5302` | `S5-P5.3-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting after `format_reason` arm wrap |
| `TEST-RS-CLIPPY-S5P5302` | `S5-P5.3-02` | `cargo clippy -p nexus-knowledge -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `7.52s` | 2026-12-22 | Zero warnings after fixing `clippy::redundant_guards` |
| `TEST-RS-TEST-S5P5302` | `S5-P5.3-02` | `cargo test -p nexus-knowledge -p nexus-api` | **`10/10` passed** (`4` knowledge + `6` api) | `0` | `22.45s` build + `0.74s` run | 2026-12-22 | Recommendations reasons, dry-run zero-write tag plan, reject audit, approve `ai_suggested` + audit, validation errors |
| `TEST-FL-ANALYZE-S5P5302` | `S5-P5.3-02` | `flutter analyze` | **`No issues found!`** | `0` | `3.8s` | 2026-12-22 | Clean after `NexusStatusPill` signature fix |
| `TEST-FL-TEST-S5P5302` | `S5-P5.3-02` | `flutter test` | **`28/28` passed** | `0` | `12s` | 2026-12-22 | Added Recommendations & Approve/Reject Tag Plan widget test |
| `TEST-FL-WEB-S5P5302` | `S5-P5.3-02` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `41.1s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S6P6101` | `S6-P6.1-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S6P6101` | `S6-P6.1-01` | `cargo clippy -p nexus-editor -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `4.30s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S6P6101` | `S6-P6.1-01` | `cargo test -p nexus-editor -p nexus-api` | **`21/21` passed** (`15` editor + `6` api) | `0` | `11.01s` build + `0.98s` run | 2026-12-22 | Autosave, crash recovery, external drift detection, conflict block, conflict copy + audit |
| `TEST-FL-ANALYZE-S6P6101` | `S6-P6.1-01` | `flutter analyze` | **`No issues found!`** | `0` | `3.6s` | 2026-12-22 | Clean after deduplicating `FormatSupportDto`/`EditSessionDto` |
| `TEST-FL-TEST-S6P6101` | `S6-P6.1-01` | `flutter test` | **`29/29` passed** | `0` | `12s` | 2026-12-22 | Added `Editors` open/edit/undo/redo/conflict/conflict-copy/PDF-refusal test |
| `TEST-FL-WEB-S6P6101` | `S6-P6.1-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `40.7s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S6P6201` | `S6-P6.2-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S6P6201` | `S6-P6.2-01` | `cargo clippy -p nexus-editor -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `0.93s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S6P6201` | `S6-P6.2-01` | `cargo test -p nexus-editor -p nexus-api` | **`22/22` passed** (`15` editor + `7` api) | `0` | `3.53s` build + `1.34s` run | 2026-12-22 | End-to-end BOM/CRLF/NFC+NFD/MD frontmatter/quoted multiline CSV/leading zeros/formula neutralization/TSV/EC-08 |
| `TEST-RS-FMT-S6P6202` | `S6-P6.2-02` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S6P6202` | `S6-P6.2-02` | `cargo clippy -p nexus-editor -p nexus-documents -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `4.04s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S6P6202` | `S6-P6.2-02` | `cargo test -p nexus-editor -p nexus-documents -p nexus-api` | **`34/34` passed** (`17` editor + `10` docs + `7` api) | `0` | `11.72s` build + `1.13s` run | 2026-12-22 | Stored `.docx`/`.odt`/`.xlsx` round-trip, IEEE CRC-32, macro/XXE/zip-slip/DEFLATE blocks, honest `ReadOnly` registry |
| `TEST-RS-FMT-S6P6301` | `S6-P6.3-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S6P6301` | `S6-P6.3-01` | `cargo clippy -p nexus-editor -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `10.44s` | 2026-12-22 | Zero warnings after `as_chunks::<2>().0` fix |
| `TEST-RS-TEST-S6P6301` | `S6-P6.3-01` | `cargo test -p nexus-editor -p nexus-api` | **`28/28` passed** (`20` editor + `8` api) | `0` | `8.76s` build + `1.36s` run | 2026-12-22 | PCM16 WAV trim/fade/normalize non-destructive export, corrupt/non-PCM refusal, `NFR-LIC-01` banned codec enforcement |
| `TEST-FL-ANALYZE-S6P6401` | `S6-P6.4-01` | `flutter analyze` | **`No issues found!`** | `0` | `2.6s` | 2026-12-22 | Includes split-pane `NexusEditorsView`, recovery drafts UI, fidelity report & Browse handoff |
| `TEST-FL-TEST-S6P6401` | `S6-P6.4-01` | `flutter test` | **`31/31` passed** | `0` | `13s` | 2026-12-22 | Wide split pane (`1280×800`), compact sheet (`400dp`), recover/discard drafts & `Browse → Open in Editor` handoff |
| `TEST-FL-WEB-S6P6401` | `S6-P6.4-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `41.4s` | 2026-12-22 | Zero `dart:ffi` contamination (zero `lib/` edits after build) |
| `TEST-RS-FMT-S7P7101` | `S7-P7.1-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S7P7101` | `S7-P7.1-01` | `cargo clippy -p nexus-storage -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `5.77s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S7P7101` | `S7-P7.1-01` | `cargo test -p nexus-storage -p nexus-api` | **`14/14` passed** (`6` storage + `8` api) | `0` | `14.75s` build + `4.67s` run | 2026-12-22 | Includes `list_collections`/`delete_collection` + audit entry |
| `TEST-FL-ANALYZE-S7P7101` | `S7-P7.1-01` | `flutter analyze` | **`No issues found!`** | `0` | `3.2s` | 2026-12-22 | Clean after `NexusStateKind.offline` & `_FakeLinkedRepository` updates |
| `TEST-FL-TEST-S7P7101` | `S7-P7.1-01` | `flutter test` | **`33/33` passed** | `0` | `15s` | 2026-12-22 | Added `collections_view_test.dart` (unlinked, error retry, CRUD, tags, read-only dupes, history) |
| `TEST-FL-WEB-S7P7101` | `S7-P7.1-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `41.8s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-FL-ANALYZE-S7P7201` | `S7-P7.2-01` | `flutter analyze` | **`No issues found!`** | `0` | `3.2s` | 2026-12-22 | Includes `RootUsageDto`/`ExtensionUsageDto`, breakdown bars & filter chips |
| `TEST-FL-TEST-S7P7201` | `S7-P7.2-01` | `flutter test` | **`33/33` passed** | `0` | `21s` | 2026-12-22 | Codec `by_root`/`by_extension` test + Storage breakdown bars & kind-filter assertions |
| `TEST-FL-WEB-S7P7201` | `S7-P7.2-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `44.9s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S7P7301` | `S7-P7.3-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S7P7301` | `S7-P7.3-01` | `cargo clippy -p nexus-workflows -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `5.89s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S7P7301` | `S7-P7.3-01` | `cargo test -p nexus-workflows -p nexus-api` | **`10/10` passed** (`2` workflows + `8` api) | `0` | `12.42s` build + `1.01s` run | 2026-12-22 | Allowlisted actions, `dry_run_preview` zero side effects, `EC-16` `blocked_untrusted` audit |
| `TEST-FL-ANALYZE-S7P7301` | `S7-P7.3-01` | `flutter analyze` | **`No issues found!`** | `0` | `8.2s` | 2026-12-22 | Includes `NexusWorkflowsView`, `NexusActivityView` & DTOs |
| `TEST-FL-TEST-S7P7301` | `S7-P7.3-01` | `flutter test` | **`36/36` passed** | `0` | `25s` | 2026-12-22 | Added `automation_views_test.dart` (unlinked, dry run, `EC-16` block, Activity retry) |
| `TEST-FL-WEB-S7P7301` | `S7-P7.3-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `45.9s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-FMT-S8P8101` | `S8-P8.1-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S8P8101` | `S8-P8.1-01` | `cargo clippy -p nexus-crypto -p nexus-api --all-targets -- -D warnings` | Pass | `0` | `7.37s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S8P8101` | `S8-P8.1-01` | `cargo test -p nexus-crypto -p nexus-api` | **`14/14` passed** (`6` crypto + `8` api) | `0` | `17.27s` build + `2.18s` run | 2026-12-22 | `VaultEnvelope` seal/unwrap/rotate/revoke/AAD-swap, `UnavailableKeystore` honesty, best-effort wipe & `security_posture()` |
| `TEST-RS-FMT-S8P8201` | `S8-P8.2-01` | `cargo fmt --all -- --check` | Pass | `0` | — | 2026-12-22 | Clean formatting |
| `TEST-RS-CLIPPY-S8P8201` | `S8-P8.2-01` | `cargo clippy -p nexus-sync -p nexus-crypto --all-targets -- -D warnings` | Pass | `0` | `0.55s` | 2026-12-22 | Zero warnings; `unsafe_code = "forbid"` preserved |
| `TEST-RS-TEST-S8P8201` | `S8-P8.2-01` | `cargo test -p nexus-sync -p nexus-crypto` | **`11/11` passed** (`5` sync + `6` crypto) | `0` | `1.55s` build + `1.05s` run | 2026-12-22 | `DiskRelay` cross-reopen zero-plaintext pull, traversal block, tampering reject, revoked device reject, binary conflict copy |
| `TEST-FL-ANALYZE-S8P8202` | `S8-P8.2-02` | `flutter analyze` | **`No issues found!`** | `0` | `5.0s` | 2026-12-22 | Includes `SecurityPostureDto`, `ConsentGrantDto` & upgraded `NexusSyncView` |
| `TEST-FL-TEST-S8P8202` | `S8-P8.2-02` | `flutter test` | **`37/37` passed** | `0` | `28s` | 2026-12-22 | Verified posture honesty (`DEBT-017`, OS keystore, `EC-16`) & immediate consent revocation |
| `TEST-FL-WEB-S8P8202` | `S8-P8.2-02` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `44.4s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-DOC-S9P9101` | `S9-P9.1-01` | `flutter doctor -v` + plist XML check + desktop runner/CI audit | Pass (`ENV-02`/`ENV-03` confirmed missing; macOS XML valid) | `0` | — | 2026-12-22 | Windows/Linux/macOS honest matrix in `docs/platform/DESKTOP_VALIDATION_S9.md`; no unrun Linux/macOS build claimed |
| `TEST-DOC-S9P9102` | `S9-P9.1-02` | Android XML + iOS plist XML + Web `manifest.json` + 4 PWA icons check | Pass (`allowBackup=false`, `fullBackupContent=false`, `IOS_PLIST_OK=True`, `WEB_MANIFEST_OK=True`) | `0` | — | 2026-12-22 | Honest matrix in `docs/platform/MOBILE_WEB_VALIDATION_S9.md`; no unrun Android/iOS build claimed |
| `TEST-FL-WEB-S9P9102` | `S9-P9.1-02` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `39.1s` | 2026-12-22 | Verifies hardened `web/index.html` (`no-referrer`, `theme-color=#0B6E7D`) |
| `TEST-FL-ANALYZE-S9P9201` | `S9-P9.2-01` | `flutter analyze` | **`No issues found!`** | `0` | `2.6s` | 2026-12-22 | Clean after removing unused `nexus_empty_state.dart` import |
| `TEST-FL-TEST-S9P9201` | `S9-P9.2-01` | `flutter test` | **`40/40` passed** | `0` | `16s` | 2026-12-22 | Added `modality_views_test.dart`; caught & fixed 20px `400dp` pagination overflow via `Wrap` |
| `TEST-FL-WEB-S9P9201` | `S9-P9.2-01` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `40.6s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-FL-ANALYZE-S9P9202` | `S9-P9.2-02` | `flutter analyze` | **`No issues found!`** | `0` | `3.1s` | 2026-12-22 | Includes `Home` onboarding card & `ux_matrix_test.dart` |
| `TEST-FL-TEST-S9P9202` | `S9-P9.2-02` | `flutter test` | **`42/42` passed** | `0` | `22s` | 2026-12-22 | Zero overflow across Light/Dark + RTL + 200% text scaling on 11 core views + onboarding dismiss |
| `TEST-FL-WEB-S9P9202` | `S9-P9.2-02` | `flutter build web --release` | **Built `build\web`** (Wasm dry run OK) | `0` | `40.7s` | 2026-12-22 | Zero `dart:ffi` contamination |
| `TEST-RS-ALL-S10` | `S10-P10.1-01` | `cargo fmt --check` + `cargo clippy --workspace --all-targets -- -D warnings` + `cargo test --workspace` | **`126/126` passed (`78` harnesses, `0` failed, `0` warnings)** | `0` | `18.16s` clippy + `1m14s` build | 2026-12-22 | Full 21-crate Stage 10 baseline (`+45` tests vs Stage 0 `81/81`) |
| `TEST-RS-SBENCH-S10` | `S10-P10.1-01` | `cargo run --release -p nexus-search --example search_bench` | **Pass** (`10k` RAM / `2k` page) | `0` | `19.47s` build | 2026-12-22 | `ingest=80,650.5 docs/s`, `bm25 p50/p95/p99=0.577/0.767/1.163 ms`, `fuzzy p95=0.118 ms`, `rebuild=64.70 ms`, `search_page p50/p95=1.776/2.331 ms` |
| `TEST-RS-VBENCH-S10` | `S10-P10.1-01` | `cargo run --release -p nexus-semantic --example vector_bench` | **Pass** (`10k × 384-dim`) | `0` | `3.62s` build | 2026-12-22 | `ingest=351,992.5 vecs/s`, `shard=4,091,336 B`, `save=25.35 ms`, `load_verify=20.81 ms`, `search p50/p95/p99=2.007/2.276/3.190 ms`, `recall@10=0.9750` |
| `TEST-SEC-DENY-S10` | `S10-P10.2-01` | `cargo deny check` | **`advisories ok, bans ok, licenses ok, sources ok`** | `0` | `27s` | 2026-12-22 | Only warn-only transitive `allo-isolate 0.1.27` + routine dupes |
| `TEST-SEC-AUDIT-S10` | `S10-P10.2-01` | `cargo audit` | **`0` vulnerabilities** (`278` deps vs `1,683` advisories) | `0` | — | 2026-12-22 | Fresh RustSec advisory DB pull |
| `TEST-SEC-UNSAFE-S10` | `S10-P10.2-01` | PowerShell scan across 20 core crates | **`CORE_UNSAFE_HITS=0`** | `0` | — | 2026-12-22 | Excludes isolated `nexus-frb-glue` shim |
| `TEST-RS-STRESS-S10` | `S10-P10.2-01` | `cargo test -p nexus-api --test malformed_inputs_stress` | **`1/1` passed** (`365` inputs × `10` parsers, `0` panics) | `0` | `5.85s` build + `0.00s` run | 2026-12-22 | Deterministic stress suite; not nightly libFuzzer |
| `TEST-RS-SEC-ATTACK-S10` | `S10-P10.2-02` | `cargo test -p nexus-api --test security_attack_suite` | **`4/4` passed** (`0` failed, `0` ignored) | `0` | `4.35s` build + `0.15s` run | 2026-12-22 | SSRF/loopback, default-OFF consent persistence, prompt-injection escaping + `EC-16`, path/ADS/zip-slip/VBA/XXE/banned-codec, disabled-sync/revoked-device guards |
| `TEST-RS-E2E-S10` | `S10-P10.3-01` | `cargo test -p nexus-api --test e2e_acceptance` | **`1/1` passed** (`0` failed, `0` ignored) | `0` | `2.94s` build + `0.16s` run | 2026-12-22 | Real disk SQLite + Tantivy + temp workspace full lifecycle E2E |
| `TEST-REL-AUDIT-S11` | `S11-P11.1-01` | Crate parity scan + `Get-FileHash` on `build/web` + workflow/installer audit | **`21/21` crates** `version`/`license.workspace=true`; `build/web` SHA-256 recorded | `0` | `<5s` | 2026-12-22 | Audit-only; unsigned CI; found `release.yml` double-archiving on Linux/macOS/iOS & `SEC-003` |
| `TEST-REL-READY-S11` | `S11-P11.2-01` | Live LOC/commit measurement + register & readiness sync | `110` commits, `130` `.rs` (`29,805` LOC), `24` Dart `lib/` (`10,368` LOC), `11` Dart `test/` (`2,475` LOC) | `0` | `<5s` | 2026-12-22 | Honest **NO-GO for GA** verdict in `S11_RELEASE_READINESS.md`; no tag/publish |
| `TEST-FRB-GA01` | `GA-01` | FRB `2.13.0` codegen + `cargo test -p nexus-frb-glue` + `flutter analyze` + `flutter test` + `build web --release` | Rust **`2/2`**, Flutter **`43/43`**, analyze `0`, Web OK, `DEBT_007_REMAINING=0` in Dart bridge | `0` | `~2 min` | 2026-12-22 | Native `cdylib` link (`crate-type = ["rlib"]`) still awaits MSVC (`ENV-02`) / CI |
| `TEST-REL-GA02` | `GA-02` | Relative `LicenseFile` resolution + `git diff` review of `release.yml`/`build-matrix.yml`/`nexus.iss` | `LICENSE_PATH=I:\nexus\LICENSE` verified | `0` | `<2s` | 2026-12-22 | No Python/PyYAML or `gh` CLI on host; live CI run still pending `ENV-04` |
| `TEST-RS-CRYPTO-GA03` | `GA-03` | `cargo clippy -p nexus-crypto --all-targets -- -D warnings` + `cargo test -p nexus-crypto` | **`8/8` passed** across `4` harnesses (`snapshot_integration` `2/2`, `vault_integration` `2/2`, `crypto_integration` `3/3`, unit `1/1`) | `0` | `10s` | 2026-12-22 | Zero new deps; `DEBT-017` live DB encryption remains open per `ADR-006` |
| `TEST-RS-SNAP-GA04` | `GA-04` | `cargo clippy -p nexus-api --all-targets -- -D warnings` + `cargo test -p nexus-api --test encrypted_snapshot_api` | **`1/1` passed** (`0` warnings, `0.66s`) | `0` | `16s` | 2026-12-22 | Atomic non-clobbering `NXBK` metadata snapshot export/verify; zero passphrase logging |
| `TEST-RS-DEFLATE-GA05` | `GA-05` | `clippy -p nexus-documents -p nexus-editor -- -D warnings` + `cargo test` + `cargo deny check` | **`30/30` passed** (`nexus-documents` `10/10`, `nexus-editor` `20/20`), `cargo deny` exit `0` | `0` | `50s` | 2026-12-22 | Pure-Rust `flate2 v1.1.11` (`rust_backend`/`miniz_oxide`, MIT/Apache-2.0) + `simd-adler32 v0.3.10`; bounded inflate zip-bomb guard verified |
| `TEST-WIN-CDYLIB-GA06` | `GA-06` | MSVC `--release` `nexus_frb_glue.dll` + `flutter build windows --release` + live launch check | **`ALIVE=True`, `RAM_MB=94.4`, `LOADED_GLUE=nexus_frb_glue.dll`** (`9.46 MB` DLL, `6.06 MB` `app.so`, `90.6 KB` exe) | `0` | `3m50s` Rust + `82.2s` Flutter | 2026-12-22 | **`DEBT-007` & `ENV-02` resolved on Windows x64 Release**; `dumpbin /EXPORTS` verified FRB wire symbols |
| `TEST-WIN-INSTALLER-GA06` | `GA-06` | `ISCC.exe` local Inno Setup compile (`nexus.iss`) | **`12.82 MB`** (`13,446,131` B), SHA-256 `8FD2F1B0...34594F2` | `0` | `10.89s` | 2026-12-22 | Unsigned local installer at `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe`; includes `nexus_frb_glue.dll` & `LICENSE` |
| `TEST-ENV05-LIVE` | `ENV-05` | Live `pdftotext 26.09.0` + `tesseract 5.4.0.20240606` on temp PDF/PNG | **`[NEXUS PDF TEST 2026 ]`** & **`[NEXUS OCR 2026]`** | `0` | `<3s` | 2026-12-22 | Added `C:\Program Files\Tesseract-OCR` to User PATH; Poppler GPL runtime invoked externally only (never linked/bundled) |
| `TEST-WIN-OPENENGINE-FIX` | `GA-06` | Live `nexus_app.exe` launch after `openEngine` bootstrap fix + `flutter analyze` + `flutter test` | **`ALIVE=True`, `DB_EXISTS=True` (`4,096` B), `TANTIVY_EXISTS=True`**, `43/43` Flutter, analyze `0` | `0` | `1m39s` + `15s` | 2026-12-22 | Updated installer `12.83 MB`, SHA-256 `76572600...97CECD4` |
| `TEST-WIN-ADDROOT-FIX` | `GA-06` | Browse `Add Folder Root` UI + `index_root_json` outbox flush + MSVC `--release` test + Flutter `43/43` + live launch + installer | **`nexus_frb_glue` `2/2`, Flutter `43/43`, analyze `0`, `ALIVE=True`, `LOADED_GLUE=nexus_frb_glue.dll`, `DB_EXISTS=True`** | `0` | `5m` + `3m38s` | 2026-12-22 | Installer `12.83 MB`, SHA-256 `063320A9...40A025FE` |
| `TEST-WIN-GA07` | `GA-07` | `nexus-editor` `20/20`, `nexus-frb-glue` `--release` `2/2`, `flutter analyze` `0`, `flutter test` `43/43`, Windows Release + `ISCC` | **All green**, `0` warnings; installer SHA-256 `A780DD34...920CC1` | `0` | `~3 min` | 2026-12-22 | `IndexedFilePicker` in KG/Editors/Workflows, auto KG ingest, `docx`/`odt`/`xlsx` `StructuredEdit` |
| `TEST-WIN-PREVIEW-GA08` | `GA-08` | FRB `2.13.0` MSVC refresh + `engine_slice2` `1/1` + `nexus-frb-glue` `--release` `2/2` + `flutter analyze` `0` + `flutter test` `44/44` + live launch + `ISCC` | **All green**, `0` warnings, `ALIVE=True`, `LOADED_GLUE=nexus_frb_glue.dll` | `0` | `~3 min` | 2026-12-22 | Installer `12.97 MB`, SHA-256 `FE832E76...19E8670`; real zoomable images + text/PDF/Office reader + ZIP + AV headers |
| `TEST-WIN-PDF-MEDIA-GA09` | `GA-09` | `pdfrx` (`PDFium`) + `video_player` + `video_player_win`: `flutter analyze` `0`, `flutter test` `44/44`, Web OK, Windows Release OK, live launch + `ISCC` | **`pdfium.dll` `5.52 MB`, `video_player_win_plugin.dll` `0.17 MB`, `nexus_frb_glue.dll` `9.66 MB`, `ALIVE=True`** | `0` | `3m11s` + `18s` | 2026-12-22 | Zero GPL/AGPL (`NFR-LIC-01`); installer `15.95 MB`, SHA-256 `B728F753...FDB96C` |
| `TEST-WIN-PRO-VIEWERS-GA09B` | `GA-09` | Full-window expandable viewer + `PdfViewerScrollThumb` + `PdfTextSearcher` + outline + pro media controls (`flutter analyze` `0`, `flutter test` `44/44`, Windows Release + `ISCC`) | **All green**, `0` warnings; installer **`15.99 MB`**, SHA-256 `1B3FB36F...01CEC9E` | `0` | `1m37s` | 2026-12-22 | Zero new deps; keyboard shortcuts & focus mode added |
| `TEST-WIN-PDF-REGR-GA09C` | `GA-09` | Repro + fix `PdfTextSearcher` init order (`onViewerReady`) + permanent `pdf_reader_widget_test.dart` (`45/45` Flutter, Windows Release + `ISCC`) | **All green**, `0` issues; installer **`15.99 MB`**, SHA-256 `91FDBDEA...21B26A1571F9` | `0` | `1m45s` | 2026-12-22 | Fixed grey release error box in `PdfReaderView` |
