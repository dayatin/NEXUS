# Changelog

All notable changes to NEXUS are recorded here in append-only order. Never overwrite historical entries.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Stage 0 — P0.1 / S1 (2026-12-22)
#### Added
- `docs/requirements/NEXUS_REQUIREMENTS.md`: Master product invariants, functional requirements (`FR-*`), provisional non-functional budgets (`NFR-*`), non-goals, and open questions log (`OQ-01`–`OQ-09`).
- `docs/requirements/ACCEPTANCE_MATRIX.md`: 1:1 traceability matrix mapping all `FR-*` and `NFR-*` IDs to target phases, verification methods, pass criteria, and honest status (`planned`), plus 20 adversarial/edge-case test records (`EC-01`–`EC-20`).
- `ROADMAP.md`: Stages 0–9 roadmap with dependencies and status tracking.
- `TODO.md`: Initial action ledger and environment prerequisite tracking (disk space on `I:`, missing SDKs/CLI tools).
- `CHANGELOG.md`: Append-only project changelog initialized.

#### Validated
- **P0.1 / S1** marked `validated` after traceability verification (56/56 requirement parity, 20 edge cases, 0 broken links) and explicit user approval.

### Stage 0 — P0.1 / S2 (2026-12-22)
#### Added
- `docs/requirements/PLATFORM_MATRIX.md`: Cross-platform capability/sandboxing matrix (Windows, Linux, macOS, Android, iOS, Web/PWA), packaging/signing honesty rules, CI runner mapping, and platform edge cases.
- `docs/requirements/FORMAT_MATRIX.md`: Format-by-format support and editing fidelity matrix covering PDF, DOCX, ODT, Markdown, TXT, CSV, XLSX, raster/HEIC/RAW/SVG images, audio, video, and read-safe archives, with security risks and license flags.
- `docs/stage0/P0_2_RESEARCH_BRIEF.md`: Reproducible P0.2 prototype, benchmark (FTS5 vs Tantivy, vector, 10k–500k/1M files, 10/100 GB media), dependency/AI/license audit brief, and `OQ-01`–`OQ-09` mapping.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P0.1/S2 as `implemented` (awaiting sign-off).

#### Validated
- **P0.1 / S2** marked `validated` and **Phase P0.1** closed (all 8 files verified: 6/6 platforms, 13/13 format families, 9/9 `OQ-*` traced, 0 broken links) with explicit user approval.

### Stage 0 — P0.2 / S1 (2026-12-22)
#### Added
- `prototypes/p02_search_bench/`: Standalone Rust benchmark harness comparing SQLite FTS5 vs Tantivy + exact `f32`, quantized `i8`, and `instant-distance` HNSW across 10k/100k/500k synthetic records with Unicode/EC-01 filenames and planted-needle parity tests.
- `docs/stage0/P0_2_SEARCH_BENCHMARK_REPORT.md`: Real measured latency/throughput/RAM/size/recall tables, tokenizer pitfall finding, and draft ADR recommendations for `OQ-01` (SQLite canonical + rebuildable Tantivy) and `OQ-02` (permission-aware `i8` scan over `instant-distance` HNSW).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P0.2/S1 as `implemented` (awaiting sign-off). Isolated Cargo target/JSON scratch to `C:\nexus-bench` (794.5 MB), keeping `I:\nexus` at 0.14 MB.

#### Validated
- **P0.2 / S1** marked `validated` (3/3 unit tests passing, full 10k/100k/500k JSON & report verified, `OQ-01`/`OQ-02` draft recommendations recorded) with explicit user approval.

### Stage 0 — P0.2 / S2 (2026-12-22)
#### Added
- `prototypes/p02_bridge_spike/`: Versioned Rust C-ABI `cdylib` (`rust_core`) and pure Dart `dart:ffi` client (`dart_client`) with unit tests, integration tests, panic containment, cancellation, streaming callbacks, and 10k-call stress benchmark.
- `docs/stage0/P0_2_BRIDGE_REPORT.md`: Measured FFI latencies (`67 µs` p95 batch & 64 KB binary transfer), `+1.69 MB` RSS delta, `wasm32-unknown-unknown` pass, uninitialized out-param UB bug caught & fixed, and draft ADR for `OQ-03` (`flutter_rust_bridge` stable `2.x` behind thin `nexus_api` facade).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P0.2/S2 as `implemented` (awaiting sign-off).

#### Validated
- **P0.2 / S2** marked `validated` (3/3 Rust tests, 6/6 Dart FFI tests, `wasm32` check, `67 µs` p95 overhead, out-param UB fix, `OQ-03` draft ADR) with explicit user approval.

### Stage 0 — P0.2 / S3 (2026-12-22)
#### Added
- `docs/stage0/P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md`: WS-3/4/5/6 audits covering filesystem adapters, 10/100 GB fixture plan, all 13 format families (flagging AGPL MuPDF, GPL FFmpeg, `libfdk_aac`, HEVC/AAC patents, DOCX/XLSX fidelity limits), local AI runtimes (`ort`, `llama.cpp`, `whisper.cpp`, `candle`), and real SPDX scan of 209 locked Cargo crates (0 GPL/AGPL/LGPL; 192 inspected, 17 host-irrelevant flagged for cross-target `cargo-deny`).
- `docs/stage0/P0_2_STAGE_SUMMARY.md`: Roll-up of P0.2 S1–S3, updated `OQ-01`–`OQ-09` status table, and P0.3 entry checklist.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P0.2/S3 as `implemented` (awaiting sign-off to close P0.2).

#### Validated
- **P0.2 / S3** marked `validated` and **Phase P0.2** closed (S1–S3 complete, 28 files, 0 broken links, 0 missing `OQ-*`, 209-crate license scan verified) with explicit user approval.

### Stage 0 — P0.3 / S1 (2026-12-22)
#### Added
- `docs/adr/ADR-001`–`ADR-005`: Formal accepted ADRs for modular monolith/20 modules, `flutter_rust_bridge` stable `2.x`, canonical SQLite + rebuildable Tantivy, permission-aware `i8` quantized vector search, and provider-neutral AI/safe editing/licensing policy.
- `docs/architecture/SYSTEM_ARCHITECTURE.md`: Mermaid architecture diagram, all 20 modules with acyclic layered DAG, cross-cutting flows, and platform subsetting rules.
- `docs/architecture/API_BRIDGE_CONTRACTS.md`: Typed `nexus_api` governance, `NexusErrorCode` taxonomy, service surface, shared DTOs (`FileRef`, `Citation`, `JobStatus`), and P1.1 contract-test checklist.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P0.3/S1 as `implemented` (awaiting sign-off).

#### Validated
- **P0.3 / S1** marked `validated` (5/5 ADRs complete, 20/20 modules verified acyclic via topological sort, 35 files, 0 broken links) with explicit user approval.

### Stage 0 — P0.3 / S2 (2026-12-22)
#### Added
- `docs/architecture/DATABASE_AND_INDEXING_SPEC.md`: Canonical SQLite DDL (18 tables + covering fallback indexes + `search_outbox`), Tantivy schema (`STRING` exact path mitigation), and `i8` vector shard format.
- `docs/architecture/SECURITY_PRIVACY_SYNC_SPEC.md`: Threat model, local key hierarchy, client-side E2E encrypted sync protocol, explicit binary conflict-copy policy, prompt-injection firewall, and audit controls.
- `docs/architecture/ADAPTIVE_UI_DESIGN_SPEC.md`: Material 3 tokens, WCAG AA/RTL rules, responsive breakpoints, and all 16 required views with honest states & keyboard/touch interactions.
- `docs/architecture/BENCHMARK_BUDGETS.md`: Evidence-backed vs provisional performance budgets, adaptive CPU/RAM/thermal/battery/network/cache policy, and CI regression gates.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P0.3/S2 as `implemented` (awaiting sign-off to close Stage 0).

#### Validated
- **P0.3 / S2** marked `validated`, closing **Phase P0.3 and Stage 0** (39 files, 18/18 SQLite tables verified in `sqlite3`, 16/16 UI views, 0 broken links) with explicit user approval.

### Stage 1 — P1.1 / S1 (2026-12-22)
#### Added
- Local Git repository initialized on `main` with `.gitignore`, `.editorconfig`, `rustfmt.toml`, and `README.md` (no `LICENSE` added yet — awaiting `OQ-07`).
- Root `Cargo.toml` workspace (edition `2024`, resolver `3`, `unsafe_code = "forbid"`, `missing_docs = "warn"`) containing all 20 crates under `crates/nexus-*` enforcing the exact acyclic DAG from `SYSTEM_ARCHITECTURE.md`.
- Real Layer 0 pure-Rust implementations & unit tests (`nexus-kernel`: `FileId`, `RootId`, `NexusError`/`NexusErrorCode`, `CancelToken`, `Clock`; `nexus-domain`: `FileRef`, `Citation`, `JobStatus`, `Availability`, `CollectionKind`; `nexus-events`: `DomainEvent`, `EventBus`), 16 typed Layer 1–4 foundation boundary scaffolds, and Layer 5 `nexus-api` (`ContractInfo`, `registered_modules()`, `get_contract_info()`).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P1.1/S1 as `implemented` (awaiting sign-off).

#### Validated
- **P1.1 / S1** marked `validated` (commit `9b34530`, 20/20 crates, 21 unit tests, `fmt`/`clippy -D warnings`/`wasm32` all passing) with explicit user approval.

### Stage 1 — P1.1 / S2 (2026-12-22)
#### Added
- `apps/nexus_app/`: Multi-platform Flutter scaffold (`windows`, `linux`, `macos`, `android`, `ios`, `web`), typed Dart contracts (`lib/core/contracts/nexus_contracts.dart`), repository boundary (`nexus_repository.dart` w/ honest `UnlinkedEngineRepository`), Material 3 bootstrap shell (`lib/main.dart`), Dart↔Rust contract parity tests (`test/contracts_test.dart`), and light/dark widget smoke test (`test/widget_test.dart`).
- `crates/nexus-api`: Added `contract_info_json_matches_dart_mirror_schema` serde parity test (keeping `unsafe_code = "forbid"`).
- `docs/architecture/BRIDGE_SETUP_NOTES.md`: Verified `flutter_rust_bridge` versions (`2.13.0` stable on pub.dev vs `2.14.0-beta.2` on crates.io), leaf-shim isolation design, and per-platform build readiness.
#### Fixed
- Wrapped bootstrap card in `SingleChildScrollView` after widget test caught a 68 px vertical overflow on the default 800×600 viewport.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P1.1/S2 as `implemented` (awaiting sign-off to close P1.1).

#### Validated
- **P1.1 / S2** marked `validated` and **Phase P1.1** closed (commits `9b34530` + `8e42b96`; Rust fmt/clippy/tests + Flutter analyze/tests/web release build all passing) with explicit user approval.

### Stage 1 — P1.2 / S1 (2026-12-22)
#### Added
- Verified Antigravity directory-scoped rules: `AGENTS.md`, `crates/AGENTS.md`, `apps/nexus_app/AGENTS.md`, and `docs/AGENTS.md` (all far below 24 KB limit).
- `docs/engineering/AGENTS_REGISTRY.md`: 12 specialist agent charters with non-overlapping ownership, Security/QA veto gates, and `define_subagent` template (no unsupported YAML formats invented; `OQ-09` resolved).
- 20 verified `.agents/skills/<name>/SKILL.md` skills: 12 reusable engineering skills + 8 workflow runbooks.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P1.2/S1 as `implemented` (awaiting sign-off).

#### Validated
- **P1.2 / S1** marked `validated` (commit `4370db3`, 4 `AGENTS.md` rules = 6,324 B, 12/12 specialist roles, 20/20 valid skills) with explicit user approval.

### Stage 1 — P1.2 / S2 (2026-12-22)
#### Added
- Governance docs: `CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`.
- GitHub templates: `.github/ISSUE_TEMPLATE/{config.yml,bug_report.yml,feature_request.yml,security_note.yml}` and `.github/PULL_REQUEST_TEMPLATE.md` (no public vulnerability posting; PR checklist covers DAG, licensing, privacy, and honest status).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P1.2/S2 as `implemented` (awaiting sign-off to close P1.2).

#### Validated
- **P1.2 / S2** marked `validated` and **Phase P1.2** closed (commits `4370db3` + `9d32762`; 4 rules, 12 specialist charters, 20 skills, governance docs & GitHub templates) with explicit user approval.

### Stage 1 — P1.3 / S1 (2026-12-22)
#### Added
- `.github/workflows/`: `ci.yml`, `security-audit.yml` (`cargo-deny`, `cargo-audit`, CycloneDX SBOM), `build-matrix.yml` (selective `workflow_dispatch` for `platform`/`arch`/`build_type`/`upload_artifacts`, separate per-platform artifacts, checksums, manifests, SBOM, honest unsigned notices), `performance.yml`, and `release.yml` (draft-only w/ `release-approval` environment).
- `deny.toml`: SPDX allowlist banning GPL/AGPL/`nonfree` (`mupdf`/`mupdf-sys` explicitly denied).
- `docs/engineering/GITHUB_POLICIES.md`: Branch protection, security settings, protected signing secrets, and P1.3/S2 live validation checklist.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P1.3/S1 as `implemented` (awaiting sign-off; live remote run remains `blocked` until remote/`gh` provided).

#### Validated
- **P1.3 / S1** marked `validated` (commit `108e76f`, 5 workflows, selective matrix tests, `deny.toml`) with explicit user approval. **P1.3 / S2** remains honestly `blocked` awaiting GitHub remote / `gh` CLI.

### Stage 2 — P2.1 / S1 (2026-12-22)
#### Added
- `apps/nexus_app/lib/core/theme/`: Material 3 light/dark `ThemeData`, `NexusSemanticColors` extension, `NexusTokens`, and live `ThemeController`.
- `apps/nexus_app/lib/core/navigation/nexus_destinations.dart`: Grouped canonical enum of all 16 required views (`Core`, `Library`, `Intelligence`, `System`).
- `apps/nexus_app/lib/features/shell/adaptive_shell.dart`: 3-breakpoint shell (`<600` bottom `NavigationBar` + More sheet, `600–1024` `NavigationRail` + drawer, `>1024` collapsible grouped sidebar) with live theme toggle & honest engine status chip.
- `apps/nexus_app/lib/features/views/nexus_view_body.dart`: Honest views for all 16 destinations (real contract handshake on Home, live theme controls & default-OFF privacy status on Settings, honest planned/no-mock-data cards elsewhere).
- `apps/nexus_app/test/adaptive_shell_test.dart`: Desktop/tablet/mobile breakpoint, all-16-views, zero-overflow, and live theme-switch widget tests.
#### Changed
- Updated `main.dart`, `test/widget_test.dart`, `ROADMAP.md`, and `TODO.md` to record P2.1/S1 as `implemented` (awaiting sign-off).

#### Validated
- **P2.1 / S1** marked `validated` (commit `6040f4b`, 8/8 Flutter tests, `flutter analyze` clean, web release build green) with explicit user approval.

### Stage 2 — P2.1 / S2 (2026-12-22)
#### Added
- `lib/shared/widgets/nexus_status_pill.dart` & `nexus_empty_state.dart`: Reusable accessible status pill and honest state card (`empty`, `planned`, `offline`, `error`, `unsupported`).
- `lib/features/shell/command_palette.dart`: Keyboard-first `Ctrl/Cmd+K` quick-jump palette filtering all 16 views and live theme switches.
- `test/accessibility_and_components_test.dart`: `Ctrl+K` navigation, RTL desktop/mobile, 200% text-scale overflow checks, and reusable widget action tests.
#### Changed
- Wired `Shortcuts`/`Actions`, compact AppBar quick-jump button, responsive `_kv` stacking, and `ChoiceChip` theme controls (wrapping cleanly at 200% text scale) in `adaptive_shell.dart` and `nexus_view_body.dart`.
- Updated `ROADMAP.md` and `TODO.md` to record P2.1/S2 as `implemented` (awaiting sign-off to close P2.1).

#### Validated
- **P2.1 / S2** marked `validated` and **Phase P2.1** closed (commits `6040f4b` + `456f974`, 12/12 Flutter tests incl. `Ctrl+K`, RTL & 200% scale, web release build green) with explicit user approval.

### Stage 2 — P2.2 / S1 (2026-12-22)
#### Added
- `apps/nexus_app/lib/core/platform/platform_profile.dart` & `test/platform_profile_test.dart`: Runtime `PlatformCapabilityProfile` matching `PLATFORM_MATRIX.md` across all 6 targets, rendered honestly inside Settings.
- `docs/architecture/WEB_PWA_DEPLOYMENT.md`: HTTPS, CSP, and COOP/COEP header requirements for future WASM multi-threading plus honest browser sandbox limits.
#### Changed
- Updated branding/titles across `web/manifest.json`, `web/index.html`, Android `AndroidManifest.xml`, iOS `Info.plist`, Windows `main.cpp`, and Linux `my_application.cc`.
- Updated `ROADMAP.md` and `TODO.md` to record P2.2/S1 as `implemented` (awaiting sign-off to close P2.2).

#### Validated
- **P2.2 / S1** marked `validated` and **Phase P2.2** closed (commit `f67d566`, 13/13 Flutter tests, `manifest.json` OK, web release build green) with explicit user approval.

### Stage 2 — P2.3 / S1 (2026-12-22)
#### Added
- `crates/nexus-storage`: Real canonical SQLite WAL engine (`rusqlite 0.44` `bundled`, `unicode-normalization 0.1`), embedded `migrations/0001_initial_schema.sql` (18 tables + covering indexes), idempotent migration runner, `integrity_check()`, transactional root/file/audit repositories with atomic `search_outbox` emission, structured `NexusError` mapping, and `tests/storage_integration.rs`.
#### Changed
- Updated root `Cargo.toml` workspace dependencies, `ROADMAP.md`, and `TODO.md` to record P2.3/S1 as `implemented` (awaiting sign-off).

#### Validated
- **P2.3 / S1** marked `validated` (commit `ccefdf0`, 25/25 workspace + integration tests, 18/18 SQLite tables, WAL durability, atomic outbox, zero warnings) with explicit user approval.

### Stage 2 — P2.3 / S2 (2026-12-22)
#### Added
- `crates/nexus-jobs`: Pure-Rust bounded priority `JobScheduler` (queue backpressure `ResourceLimit`, pause/resume/cancel, `CancelToken` propagation, `DomainEvent` emission, `DiagnosticsSnapshot`) and deterministic adaptive `evaluate_policy` engine covering battery/thermal/RAM/disk-low (`<1 GB`)/cache-cap (`>85%`) thresholds from `BENCHMARK_BUDGETS.md` (zero new dependencies).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P2.3/S2 as `implemented` (awaiting sign-off to close P2.3 & Stage 2).

#### Validated
- **P2.3 / S2** marked `validated`, closing **Phase P2.3 and Stage 2** (commit `7684218`, 27/27 workspace + integration tests, zero warnings, 10 clean commits on `main`) with explicit user approval.

### Stage 3 — P3.1 / S1 (2026-12-22)
#### Added
- `crates/nexus-filesystem`: Root-containment & path-traversal guards (`path_guard.rs` rejecting `..`, absolute/drive prefixes, `\0`, Windows reserved names, symlink escapes), bounded/cancellable/symlink-safe read-only directory discovery (`discovery.rs`), safe atomic write-to-temp/`sync_all`/rename with external-edit conflict detection (`atomic_ops.rs`), and integration tests (`tests/filesystem_integration.rs`). Zero new dependencies.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P3.1/S1 as `implemented` (awaiting sign-off).

#### Validated
- **P3.1 / S1** marked `validated` (commit `a3ff879`, 30/30 workspace + integration tests, zero warnings, 11 clean commits on `main`) with explicit user approval.

### Stage 3 — P3.1 / S2 (2026-12-22)
#### Added
- `crates/nexus-metadata`: Magic-byte + extension MIME sniffing (`mime.rs`) and streaming 64 KB SHA-256 hashing (`hash.rs` w/ `sha2 0.11`, `CancelToken`-aware).
- `crates/nexus-storage/src/repo.rs`: Added `list_active_files_for_root`, `upsert_file_hash`, and `find_duplicate_hashes` (`FR-FM-05`).
- `crates/nexus-indexer`: End-to-end incremental `index_storage_root` reconciling discovery → metadata → canonical SQLite + atomic `search_outbox` + stale deletions (skipping deletions on cancelled/truncated scans) + `DomainEvent` emission; integration test suite (`tests/indexer_integration.rs`).
#### Changed
- Updated root `Cargo.toml`, `ROADMAP.md`, and `TODO.md` to record P3.1/S2 as `implemented` (awaiting sign-off; live `notify` watcher deferred cleanly).

#### Validated
- **P3.1 / S2** marked `validated` and **Phase P3.1** closed (commits `a3ff879` + `3c0b0c4`, 20/20 crates + 3 integration suites green, zero warnings, 12 clean commits on `main`) with explicit user approval.

### Stage 3 — P3.2 / S1 (2026-12-22)
#### Added
- `crates/nexus-storage/src/collections.rs` & `tests/collections_integration.rs`: Tags CRUD, manual & smart collections (strictly parameterized SQL w/ SQLi safety test), paginated `browse_files`, and `duplicate_report` w/ reclaimable bytes.
- `crates/nexus-filesystem/src/safe_ops.rs`: Root-contained, non-clobbering `safe_rename`, `safe_copy`, `safe_move` returning reversible `FileOpRecord` descriptors.
#### Changed
- Updated `nexus-storage/Cargo.toml`, `nexus-storage/src/lib.rs`, `nexus-filesystem/src/lib.rs`, `filesystem_integration.rs`, `ROADMAP.md`, and `TODO.md` to record P3.2/S1 as `implemented` (zero new external deps).

#### Validated
- **P3.2 / S1** marked `validated` and **Phase P3.2** closed (commit `821760e`, 20/20 crates + 4 integration suites green, zero warnings, 13 clean commits on `main`) with explicit user approval.

### Stage 3 — P3.3 / S1 (2026-12-22)
#### Added
- `crates/nexus-search`: Rebuildable Tantivy `0.27` secondary search engine (`schema.rs` w/ untokenized `rel_path_exact` `STRING` field, `lib.rs` w/ BM25, Levenshtein-1 fuzzy, root/ext/tag/size filters, 15 MB bounded writer heap, `sync_outbox_batch`, `rebuild_from_store`) and `tests/search_integration.rs`.
#### Changed
- Updated root `Cargo.toml` (`tantivy = "0.27"`), `ROADMAP.md`, and `TODO.md` to record P3.3/S1 as `implemented` (awaiting sign-off to close P3.3 & Stage 3).

#### Validated
- **P3.3 / S1** marked `validated`, closing **Phase P3.3 and Stage 3** (commit `92d6688`, 20/20 crates + 5 integration suites green, zero warnings, 14 clean commits on `main`) with explicit user approval.

### Stage 4 — P4.1 / S1 (2026-12-22)
#### Added
- `crates/nexus-documents`: Bounded, cancellable safe extraction for TXT/Markdown/CSV/TSV (`extractors.rs`, `lib.rs`, `tests/documents_integration.rs`), code-fence-safe Markdown outlines & frontmatter, CSV formula-injection risk warnings, binary-spoof rejection (`EC-08`), deterministic 16-byte SHA-256 `span_hash` anchors (`FR-AI-04`), and mandatory `untrusted = true` firewall tagging (`FR-AI-07`). Zero new external crates.
#### Changed
- Updated `nexus-documents/Cargo.toml`, `ROADMAP.md`, and `TODO.md` to record P4.1/S1 as `implemented` (awaiting sign-off).

#### Validated
- **P4.1 / S1** marked `validated` (commit `1a8f24e`, 20/20 crates + 6 integration suites green, zero warnings, 15 clean commits on `main`) with explicit user approval.

### Stage 4 — P4.1 / S2 (2026-12-22)
#### Added
- `crates/nexus-documents/src/archive_guard.rs`: Strict `EC-09` validator rejecting zip-slip, symlinks, reserved names, compression-ratio bombs, per-entry/total byte caps, entry-count caps, and nested-archive depth bombs.
- `crates/nexus-documents/src/providers.rs`: Provider-neutral `PdfExtractor`, `OfficeExtractor`, and `OcrEngine` traits plus honest `UnavailableBackend` returning `ModelUnavailable` (zero mocked content, zero new deps).
#### Changed
- Updated `nexus-documents/src/lib.rs`, `documents_integration.rs`, `ROADMAP.md`, and `TODO.md` to record P4.1/S2 as `implemented` (awaiting sign-off to close P4.1).

#### Validated
- **P4.1 / S2** marked `validated` and **Phase P4.1** closed (commits `1a8f24e` + `944e15e`, 20/20 crates + 6 integration suites green, zero warnings, 16 clean commits on `main`) with explicit user approval.

### Stage 4 — P4.2 / S1 (2026-12-22)
#### Added
- `crates/nexus-media`: Decoding safety caps (`guards.rs` blocking pixel-flood/dimension/duration bombs), pure-Rust 64-bit perceptual `dHash` + Hamming distance, NaN-safe waveform peak downsampling, video scene-boundary detection returning `TimestampMs` locators (`algorithms.rs`), and honest `Transcriber`/`VideoDecoder` traits w/ `UnavailableMediaBackend` (`providers.rs`). Zero new crates, zero GPL/`nonfree` codecs.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P4.2/S1 as `implemented` (awaiting sign-off to close P4.2).

#### Validated
- **P4.2 / S1** marked `validated` and **Phase P4.2** closed (commit `9e853e6`, 20/20 crates + 6 integration suites green, zero warnings, 17 clean commits on `main`) with explicit user approval.

### Stage 4 — P4.3 / S1 (2026-12-22)
#### Added
- `crates/nexus-semantic`: Pure-Rust `i8` scalar quantization & exact quantized cosine (`quantize.rs`), backend-agnostic `VectorIndex` trait + `QuantizedVectorStore` with exact root/modality pre-filtering before dot-product scoring, tombstone deletion + >15% compaction, optional exact `f32` reranking, checksummed `NXV1` atomic shard persistence reusing workspace `sha2` (SHA-256; zero new external crates) (`index.rs`), Reciprocal Rank Fusion (`rrf_fuse`) with per-file best-chunk deduplication (`hybrid.rs`), honest `EmbeddingProvider` / `UnavailableEmbeddingProvider` (`providers.rs`), and integration suite (`tests/semantic_integration.rs`).
#### Fixed
- Replaced unnormalized `dot * q_scale * v_scale` scoring with exact quantized cosine (`dot / (||q_i8|| * ||v_i8||)`) via `dot_and_norm_i8` after `quantized_i8_recall_at_10_and_exact_rerank` caught rounding-induced norm drift (`0.9150` → `>= 0.95`).
#### Changed
- Updated `crates/nexus-semantic/Cargo.toml`, `Cargo.lock` (workspace `sha2` edge only), `ROADMAP.md`, and `TODO.md` to record P4.3/S1 as `implemented` (awaiting sign-off to close P4.3 & Stage 4).

#### Validated
- **P5.1 / S1** marked `validated` and **Phase P5.1** closed (commit `63abdd1`, 20/20 crates + 8 integration suites green, zero warnings, zero `Cargo.lock` changes, 19 clean commits on `main`) with explicit user approval.

### Stage 5 — P5.2 / S1 (2026-12-22)
#### Added
- `crates/nexus-ai/src/rag.rs`: Prompt-injection signal detector, XML delimiter escaping, nonce-tagged `<nexus_untrusted_source>` RAG prompt builder (`FR-AI-07`), `[S#]` citation marker resolver (`span_hash` + `CitationLocator`), fabricated-marker rejection, and ungrounded-claim flag (`FR-AI-04`); extended `tests/ai_integration.rs` (5/5).
- `crates/nexus-storage/src/knowledge.rs`: Parameterized SQLite repo for `chunks`, `kg_entities` (NFC-normalized upsert dedup), `kg_edges` (`KgEdgeInput`), `list_related_files_via_kg`, and transactional `replace_file_kg_projection`.
- `crates/nexus-knowledge/src/lib.rs` & `tests/knowledge_integration.rs`: Relational-projection `KnowledgeGraph` (`neighbors`, `related_files`, atomic `rebuild_file_projection` w/ rollback & stale-edge cleanup). Zero changes to `Cargo.toml` or `Cargo.lock`.
#### Changed
- Updated `crates/nexus-ai/src/lib.rs`, `crates/nexus-storage/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P5.2/S1 as `implemented` (awaiting sign-off to close P5.2).

#### Validated
- **P5.2 / S1** marked `validated` and **Phase P5.2** closed (commit `49170fc`, 20/20 crates + 9 integration suites green, zero warnings, zero `Cargo.lock` changes, 20 clean commits on `main`) with explicit user approval.

### Stage 5 — P5.3 / S1 (2026-12-22)
#### Added
- `crates/nexus-ai/src/classify.rs`: Deterministic, explainable `classify_file` tag suggestions across MIME/extension families and topical keywords (`source = "rule"`, Unicode-safe, never auto-applied).
- `crates/nexus-knowledge/src/recommend.rs`: Explainable `recommend_related_files` fusing KG entity overlap, shared tags, and format affinity with provenance `RecommendationReason`s; extended `tests/knowledge_integration.rs` (2/2).
- `crates/nexus-ai/tests/ai_evals.rs`: Reproducible eval suite covering zero unauthorized outbound egress (`FR-AI-03`), 11-payload prompt-injection escaping/detection (`EC-16`), citation grounding/rejection (`EC-15`), `EC-19` unavailable fallback honesty, and classification precision (4/4). Zero changes to `Cargo.toml` or `Cargo.lock`.
#### Changed
- Updated `crates/nexus-ai/src/lib.rs`, `crates/nexus-knowledge/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P5.3/S1 as `implemented` (awaiting sign-off to close P5.3 & Stage 5).

#### Validated
- **P5.3 / S1** marked `validated`, closing **Phase P5.3 and Stage 5** (commit `9c4ec84`, 20/20 crates + 10 integration suites green, zero warnings, zero `Cargo.lock` changes, 21 clean commits on `main`) with explicit user approval.

### Stage 6 — P6.1 / S1 (2026-12-22)
#### Added
- `crates/nexus-editor/src/session.rs`: Format-agnostic `EditSession` (`Active`/`Saved`/`Conflict`/`Recovered`/`Discarded`), bounded undo/redo stack, root-contained open/save with dual `mtime_ms` + SHA-256 external-edit conflict detection (`EC-11`), atomic commit via `nexus_filesystem::atomic_write_if_unchanged`, and non-clobbering sibling `save_conflict_copy`.
- `crates/nexus-editor/src/recovery.rs`: Atomic `NXRS` autosave snapshot writer/loader with FNV-1a corruption check, safe `session_id` validation, `recover_session` flagging external disk divergence, and `discard_recovery`.
- `crates/nexus-editor/tests/editor_integration.rs`: 3 integration tests covering undo/redo bounds, atomic save, `EC-11` conflict copies, crash recovery, torn-file rejection, and traversal guards. Zero changes to `Cargo.toml` or `Cargo.lock`.
#### Changed
- Updated `crates/nexus-editor/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P6.1/S1 as `implemented` (awaiting sign-off to close P6.1).

#### Validated
- **P6.1 / S1** marked `validated` and **Phase P6.1** closed (commit `5eef124`, 20/20 crates + 11 integration suites green, zero warnings, zero `Cargo.lock` changes, 22 clean commits on `main`) with explicit user approval.

### Stage 6 — P6.2 / S1 (2026-12-22)
#### Added
- `crates/nexus-editor/src/text_editor.rs`: UTF-8 Plain Text & Markdown editor preserving BOM, LF/CRLF/Mixed line endings, trailing newline, and YAML frontmatter, rejecting binary spoofs (`EC-08`).
- `crates/nexus-editor/src/csv_editor.rs`: RFC-4180 CSV/TSV editor preserving delimiter, BOM, line endings, leading zeros, and per-cell quoting style (byte-for-byte clean round-trip!), plus formula-injection detection & safe export neutralization.
- `crates/nexus-editor/src/formats.rs`: Honest `format_support_registry()` (no premature `FullRoundTrip` claims before P6.4) and `DocumentFormatEditor` / `UnavailableFormatEditor` traits for PDF/DOCX/ODT/XLSX.
- `crates/nexus-editor/tests/document_editors_integration.rs`: 3 integration tests verifying byte-for-byte round-trips, session undo/save integration, formula neutralization, and format honesty. Zero changes to `Cargo.toml` or `Cargo.lock`.
#### Changed
- Updated `crates/nexus-editor/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P6.2/S1 as `implemented` (awaiting sign-off to close P6.2).

#### Validated
- **P6.2 / S1** marked `validated` and **Phase P6.2** closed (commit `59c1d65`, 20/20 crates + 12 integration suites green, zero warnings, zero `Cargo.lock` changes, 23 clean commits on `main`) with explicit user approval.

### Stage 6 — P6.3 / S1 (2026-12-22)
#### Added
- `crates/nexus-editor/src/media_editor.rs`: Bounded `RgbaImage` ops (`crop`, `rotate_90_cw`, `flip_horizontal`, `adjust_brightness`, true pixel `redact_rect`) guarded by `MediaLimits`, NaN/Inf-safe PCM ops (`trim_pcm_f32`, `fade_in_out_pcm_f32`, `normalize_peak_pcm_f32`), `validate_video_edit_plan` banning GPL/`nonfree` codecs (`libx264`, `libx265`, `libfdk_aac`), and honest `MediaExporter` / `UnavailableMediaExporter`.
- `crates/nexus-editor/tests/media_editors_integration.rs`: 3 integration tests covering image/audio/video edit ops, pixel-flood guards, banned-codec rejection, and honest exporter unavailability. Zero changes to `Cargo.toml` or `Cargo.lock`.
#### Changed
- Updated `crates/nexus-editor/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P6.3/S1 as `implemented` (awaiting sign-off to close P6.3).

#### Validated
- **P6.3 / S1** marked `validated` and **Phase P6.3** closed (commit `bca87eb`, 20/20 crates + 13 integration suites green, zero warnings, zero `Cargo.lock` changes, 24 clean commits on `main`) with explicit user approval.

### Stage 6 — P6.4 / S1 (2026-12-22)
#### Added
- `crates/nexus-editor/tests/golden_roundtrip.rs`: 5 golden validation tests covering byte-exact UTF-8 TXT/Markdown/CSV/TSV round-trips (BOM, LF/CRLF/Mixed, multilingual/RTL/emoji, quoted multiline, leading zeros, empty/no-EOL), non-UTF-8 rejection, multi-cycle `NXRS` crash recovery & `EC-11` conflict copies, image/PCM geometric & normalization identities, and 50k-line MD / 20k-row CSV bounded scale checks.
#### Changed
- `crates/nexus-editor/src/formats.rs` & `tests/document_editors_integration.rs`: Promoted **only** verified UTF-8 `txt`/`md`/`csv`/`tsv` to `EditingTier::FullRoundTrip`; `pdf`/`docx`/`odt`/`xlsx` remain honestly `ReadOnly`.
- Updated `docs/requirements/FORMAT_MATRIX.md`, `ROADMAP.md`, and `TODO.md` to record P6.4/S1 as `implemented` (awaiting sign-off to close P6.4 & Stage 6). Zero changes to `Cargo.toml` or `Cargo.lock`.

#### Validated
- **P6.4 / S1** marked `validated`, closing **Phase P6.4 and Stage 6** (commit `005f4d8`, 20/20 crates + 14 integration suites green, zero warnings, zero `Cargo.lock` changes, 25 clean commits on `main`) with explicit user approval.

### Stage 7 — P7.1 / S1 (2026-12-22)
#### Added
- Root `Cargo.toml` & `crates/nexus-crypto/Cargo.toml`: Added audited permissive RustCrypto crates (`chacha20poly1305 0.11`, `argon2 0.6`, `ed25519-dalek 3.0`, `zeroize 1.9`, `getrandom 0.4`; reused `sha2 0.11`). Verified 27/27 locked/referenced crypto crates are `MIT` / `Apache-2.0` / `BSD-3-Clause` / `BSD-1-Clause` (zero GPL/AGPL/`nonfree`).
- `crates/nexus-crypto/src/keys.rs`: `ZeroizeOnDrop` `KeyBytes` with redacted `Debug`, OS CSPRNG generators, `Argon2id` KDF (`Argon2Params::INTERACTIVE` + `TEST_FAST`), and `sha256_bytes`.
- `crates/nexus-crypto/src/aead.rs`: `NXE1` `XChaCha20-Poly1305` envelope encryption with unique 192-bit nonces and mandatory AAD binding, plus `wrap_root_key` / `unwrap_root_key` bound to `root_id`.
- `crates/nexus-crypto/src/identity.rs`: Ed25519 `DeviceKeypair` (`Zeroize`), `DevicePublicKey`, `DeviceSignature`, `verify_device_signature`, and honest `RECOVERY_WARNING` (`EC-18`).
- `crates/nexus-crypto/tests/crypto_integration.rs`: 3 integration tests verifying AEAD, unique nonces, AAD/tamper/wrong-key rejection, Argon2id determinism, cross-root key-transplant rejection, Ed25519 sign/verify, redacted `Debug`, and SHA-256 vector.
#### Changed
- Updated `crates/nexus-crypto/src/lib.rs`, `Cargo.lock`, `ROADMAP.md`, and `TODO.md` to record P7.1/S1 as `implemented` (awaiting sign-off to close P7.1).

#### Validated
- **P7.1 / S1** marked `validated` and **Phase P7.1** closed (commit `693f80a`, 20/20 crates + 15 integration suites green, zero warnings, 27/27 permissive SPDX verified, 26 clean commits on `main`) with explicit user approval.

### Stage 7 — P7.2 / S1 (2026-12-22)
#### Added
- `crates/nexus-sync/src/devices.rs`: `DeviceRegistry` managing `Active`/`Revoked` sync devices and Ed25519 signature verification (`EC-18`).
- `crates/nexus-sync/src/conflict.rs`: Explicit non-CRDT conflict-copy decision matrix (`resolve_sync_state`) and safe root-relative path builder (`FR-SYNC-03`, `EC-17`).
- `crates/nexus-sync/src/protocol.rs`: Chunked `XChaCha20-Poly1305` encryption with positional AAD, opaque ciphertext-hashed chunk IDs, encrypted metadata manifests, and verify-then-decrypt Ed25519 `open_signed_manifest`.
- `crates/nexus-sync/src/transport.rs`: `SyncTransport` trait, zero-knowledge `InMemoryRelay`, and selective-sync/resumable `push_file_if_enabled`.
- `crates/nexus-sync/tests/sync_integration.rs`: 2 integration tests verifying zero plaintext leakage on relay, selective-sync blocking, chunk-reorder rejection, device revocation, and conflict-copy matrix. Reused existing workspace `serde` & `serde_json` (zero new external crates).
#### Changed
- Updated `crates/nexus-sync/Cargo.toml`, `Cargo.lock` (edge-only), `crates/nexus-sync/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P7.2/S1 as `implemented` (awaiting sign-off to close P7.2).

#### Validated
- **P7.2 / S1** marked `validated` and **Phase P7.2** closed (commit `596250c`, 20/20 crates + 16 integration suites green, zero warnings, zero new external crates, 27 clean commits on `main`) with explicit user approval.

### Stage 7 — P7.3 / S1 (2026-12-22)
#### Added
- `crates/nexus-storage/src/analytics.rs`: Read-only `storage_summary` (per-root, per-extension, offline/missing, reclaimable duplicate bytes), `large_files`, `stale_files`, and non-destructive `cleanup_recommendations` (`requires_approval = true`, `dry_run = true`).
- `crates/nexus-storage/tests/analytics_integration.rs`: Integration test verifying analytics math and read-only invariants. Zero changes to `Cargo.toml` or `Cargo.lock`.
#### Changed
- Updated `crates/nexus-storage/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P7.3/S1 as `implemented` (awaiting sign-off to close P7.3 & Stage 7).

#### Validated
- **P7.3 / S1** marked `validated`, closing **Phase P7.3 and Stage 7** (commit `15489e3`, 20/20 crates + 17 integration suites green, zero warnings, zero `Cargo.lock` changes, 28 clean commits on `main`) with explicit user approval.

### Stage 8 — P8.1 / S1 (2026-12-22)
#### Added
- `crates/nexus-workflows/src/model.rs`: Typed `WorkflowTrigger`, `WorkflowCondition`, allowlisted `WorkflowAction` (no shell/JS/macro execution), safe-by-default `WorkflowRule` (`dry_run = true`, `requires_approval = true`), `WorkflowEventContext`, and explicit `StepOutcome`.
- `crates/nexus-workflows/src/engine.rs`: Deterministic `evaluate_rule` and `execute_workflow` enforcing the hard `EC-16` untrusted-content firewall (`BlockedUntrusted`), default `dry_run`, approval gates, selective-sync consent check (`BlockedConsent`), and append-only `audit_log` entries.
- `crates/nexus-workflows/tests/workflows_integration.rs`: Verifies dry-run preview, approval pause, hard `EC-16` blocking even when `approval_granted = true`, sync-consent gate, condition filtering, and audit trail. Zero changes to `Cargo.toml` or `Cargo.lock`.
#### Changed
- Updated `crates/nexus-workflows/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P8.1/S1 as `implemented` (awaiting sign-off to close P8.1).

#### Validated
- **P8.1 / S1** marked `validated` and **Phase P8.1** closed (commit `d32d775`, 20/20 crates + 18 integration suites green, zero warnings, zero `Cargo.lock` changes, 29 clean commits on `main`) with explicit user approval.

### Stage 8 — P8.2 / S1 (2026-12-22)
#### Added
- `crates/nexus-plugins/src/manifest.rs`: Versioned `PluginManifest`, `PluginCapability`, `SignedPluginPackage`, canonical length-prefixed Ed25519 signing payload, `API_VERSION`/SPDX (`NFR-LIC-01`)/SHA-256 validation, and trusted-publisher signature verification.
- `crates/nexus-plugins/src/broker.rs`: Deny-by-default `CapabilityBroker` (zero grants initially, refuses undeclared grants, instant single/all revocation).
- `crates/nexus-plugins/tests/plugins_integration.rs`: End-to-end verification of untrusted publisher, tampered manifest, banned AGPL license, API mismatch, default-deny, undeclared grant refusal, and revocation. **All 20/20 modules in NEXUS's acyclic DAG are now implemented and tested!** Zero changes to `Cargo.toml` or `Cargo.lock`.
#### Changed
- Updated `crates/nexus-plugins/src/lib.rs`, `ROADMAP.md`, and `TODO.md` to record P8.2/S1 as `implemented` (awaiting sign-off to close P8.2 & Stage 8).

#### Validated
- **P8.2 / S1** marked `validated`, closing **Phase P8.2 and Stage 8** (commit `8535de5`, **20/20 DAG modules implemented**, 19 integration suites green, zero warnings, zero `Cargo.lock` changes, 30 clean commits on `main`) with explicit user approval.

### Stage 9 — P9.1 / S1 (2026-12-22)
#### Added
- `docs/releases/P9_1_VERIFICATION_AND_AUDIT_REPORT.md`: Full evidence-backed regression, security, privacy, RustSec, `cargo-deny`, SPDX, and honest cross-platform gap report.
#### Verified
- Rust: `fmt`, `clippy -D warnings`, `cargo test --workspace` (**79 passed, 0 failed, 0 ignored** across 59 harnesses), Layer 0 `wasm32`, and `cargo build --workspace --release` (`3m 49s`) all PASS.
- Flutter: `flutter analyze` (0 issues), `flutter test -r expanded` (**13/13 passed**), and `flutter build web --release` (`78.2s`, Wasm dry run succeeded) all PASS.
- Security/License: 0 tracked secrets/DBs/artifacts, 0 `unsafe` code blocks, `cargo audit` (**0 vulnerabilities** across 216 deps / 1,673 advisories), `cargo deny check` (`advisories ok, bans ok, sources ok`; 0 third-party license errors, 20 `nexus-*` crates await `OQ-07`), external SPDX scan (`188` ok, `8` unfetched non-Windows, `0` flagged).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record P9.1/S1 as `implemented` (awaiting sign-off to close P9.1).

#### Validated
- **P9.1 / S1** marked `validated` and **Phase P9.1** closed (commit `ecce5c1`, 79/79 Rust + 13/13 Flutter + release build + `cargo-audit` 0 CVEs + web release green, 32 clean commits on `main`) with explicit user approval.

### Stage 9 — P9.2 / S1 (2026-12-22)
#### Added
- `docs/releases/RELEASE_READINESS_v0.1.0.md`: Honest `v0.1.0` pre-release gate checklist, 20/20 module inventory, open blockers (`OQ-07`, `P1.3/S2`, SDKs, signing), and go-live runbook.
- `docs/ONBOARDING.md`: Developer prerequisites, `CARGO_TARGET_DIR` guidance, Rust/Flutter/security verification commands, layout, and core engineering invariants.
#### Changed
- Updated `README.md` with verified current status (20/20 Rust modules, 79/79 Rust tests, 13/13 Flutter tests, `v0.1.0` pre-release notice) and links to onboarding, governance, audit, and release-readiness docs.
- Updated `ROADMAP.md` and `TODO.md` to record P9.2/S1 as `implemented` (NOT `released`) and P9.2/S2 as honestly `blocked` on `OQ-07`, remote GitHub repo, native SDKs, and signing certs.

#### Validated
- **P9.2 / S1** marked `validated` (commit `147d9d2`), closing all executable local Stages 0–9 foundations (`v0.1.0` pre-release; **NOT** tagged, signed, or `released`). `P1.3/S2`, `P9.2/S2`, `OQ-07`, and `ENV-01..05` remain honestly open/blocked awaiting user/external inputs.

### Post-P9.2 — `OQ-07` License Resolution (2026-12-22)
#### Added
- `LICENSE`: Verbatim Apache License, Version 2.0 (recommended open-core license allowing future optional commercial/paid extensions outside this workspace).
#### Changed
- Root `Cargo.toml` (`[workspace.package] license = "Apache-2.0"`), all 20 `crates/nexus-*/Cargo.toml` (`license.workspace = true`), `README.md`, and `TODO.md` (`ENV-06`/`OQ-07` resolved).
#### Verified
- `cargo deny check`: **`advisories ok, bans ok, licenses ok, sources ok` (`DENY_EXIT=0`)**.

### Post-P9.2 — `P3.1-follow-up` Live OS Watcher (`notify 9.0.1`) (2026-12-22)
#### Added
- `crates/nexus-indexer/src/watcher.rs`: Bounded, debounced `RootWatcher` wrapping `notify::RecommendedWatcher` (`9.0.1`, `CC0-1.0`), feeding live filesystem bursts straight into `index_storage_root` without mutating user originals.
- `crates/nexus-indexer/tests/watcher_integration.rs`: Live end-to-end test verifying creation detection & incremental SQLite indexing (`0.12s`).
#### Changed
- Root `Cargo.toml`, `Cargo.lock`, `crates/nexus-indexer/Cargo.toml`, `crates/nexus-indexer/src/lib.rs`, `deny.toml` (added permissive `CC0-1.0` and `BSL-1.0` for `notify` / `xxhash-rust`), and `TODO.md`.

### Post-P9.2 — Bridge Leaf Shim (`nexus-frb-glue`) & Honest `nexus-api` Caps (2026-12-22)
#### Added
- `crates/nexus-frb-glue/`: Dedicated isolated leaf shim wrapping `nexus_api::get_contract_info()` and `registered_modules()` with `catch_unwind` panic containment (keeping all 20 core DAG crates strictly `unsafe_code = "forbid"`).
- `apps/nexus_app/flutter_rust_bridge.yaml`: Configuration pinning `flutter_rust_bridge` stable `2.13.0` (codegen deferred until `flutter_rust_bridge_codegen`, `ENV-02`, and `ENV-03` are installed).
#### Changed
- `crates/nexus-api/src/lib.rs` & `apps/nexus_app/test/contracts_test.dart`: Honestly updated `ContractInfo.capabilities` to include implemented `native_filesystem`, `live_watcher`, and `tantivy_search` (keeping `local_ai` OFF until native model packs are linked).
- `docs/architecture/BRIDGE_SETUP_NOTES.md`: Recorded real Windows MinGW `cdylib` PE 65,535-symbol export limit finding (`76,399` symbols in debug build; use `rlib` in dev/tests + explicit export list when enabling `cdylib` codegen).
#### Verified
- `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `nexus-api` (2/2), `nexus-frb-glue` (1/1), `flutter test test/contracts_test.dart` (3/3), and `cargo deny check` (`DENY_EXIT=0`) all PASS.

### Post-P9.2 — GitHub Remote Push (`P1.3/S2` `in progress`) (2026-12-22)
#### Changed
- Added remote `origin = https://github.com/dayatin/NEXUS.git` and pushed `main` (`git push -u origin main`).
- Updated `ROADMAP.md` and `TODO.md` to mark `P1.3/S2` `in progress` (live Actions run verification & branch protection policies pending on GitHub UI / `gh` CLI).

### Post-P9.2 — CI Flutter SDK Pin Fix (2026-12-22)
#### Fixed
- Pinned `flutter-version: "3.38.4"` in `.github/workflows/ci.yml` and `.github/workflows/build-matrix.yml` after unpinned `channel: stable` pulled Flutter `3.47+` on GitHub Actions, emitting 12 `deprecated_member_use` infos for `package:flutter/material.dart` and aborting `flutter analyze` before Android APK compilation. Matches the locally verified Flutter `3.38.4` / Dart `3.10.3` toolchain (`0` issues); full migration to `package:material_ui/material_ui.dart` can be scheduled as a dedicated Flutter upgrade subphase.

### Post-P9.2 — Cross-Platform Portable Packaging & Windows VC++ Runtime Fix (2026-12-22)
#### Fixed
- **Windows (`MSVCP140D.dll` missing)**: Root cause was launching a `debug` CI artifact (non-redistributable MSVC Debug CRT). Updated `apps/nexus_app/windows/CMakeLists.txt` to bundle redistributable **Release** VC++ CRT DLLs via `InstallRequiredSystemLibraries` (excluding `*D.dll`), updated `Runner.rc` product metadata to `NEXUS`, added per-user Inno Setup 6 installer script `apps/nexus_app/windows/installer/nexus.iss`, and added a `pwsh` verification/bundling step in `.github/workflows/build-matrix.yml` emitting both a flat portable `.zip` and `-setup.exe` (when `ISCC.exe` is present) on `release`, plus an unmistakable `NOT_PORTABLE_DEBUG_BUILD.txt` warning on `debug`.
- **Linux**: Switched `.github/workflows/build-matrix.yml` to `tar -czf` so `+x` executable permissions and `$ORIGIN/lib` symlinks survive `upload-artifact@v4`, and captured `ldd` diagnostics.
- **macOS & iOS**: Fixed overly broad `build/macos/Build/Products/*` copy and switched both to Apple `ditto -c -k --keepParent` so `.app` framework symlinks and executable permissions stay intact.
- **Android**: Renamed APK cleanly to `${ARTIFACT_NAME}.apk` and updated `metadata.json` honesty noting CI release APKs use Flutter's debug keystore until production keystore signing is configured.
- **Web/PWA**: Archived `build/web` into `${ARTIFACT_NAME}.zip` with `LAUNCH_README.txt` explaining local HTTP serving (since `file://` blocks ES modules / service workers).
- Added explicit `portable` field and platform-specific `LAUNCH_README.txt` / honest `installability_note` in `.github/workflows/build-matrix.yml`.

### Post-P9.2 — Flatten CI Artifacts (Eliminate Nested Zip / `payload/` Folder) (2026-12-22)
#### Fixed
- Split `build-matrix.yml` uploads into flat top-level artifacts so extracting the GitHub Actions download zip shows `nexus_app.exe` (Windows Release), `index.html` (Web), or the single `.apk`/`.tar.gz`/`.zip` immediately at the root — zero `payload/<nested>.zip` double-nesting!
- Excluded `*.pdb` debug symbols from Windows portable app payloads, emitted optional Inno Setup `*-setup.exe` as its own top-level artifact, moved `metadata.json`/`manifest.txt`/`SHA256SUMS.txt`/`sbom.cdx.json`/`logs/` into `*-meta`, and suffixed Windows `debug` artifacts with `-NOT-PORTABLE` (warning clearly about `MSVCP140D.dll`/`VCRUNTIME140D.dll`/`VCRUNTIME140_1D.dll`/`ucrtbased.dll`).

### Post-P9.2 — Fix Flattened Windows `data/` Directory (Immediate Launch Failure `ExitCode=1`) (2026-12-22)
#### Fixed
- Replaced PowerShell `Get-ChildItem -Path (Join-Path $winDir "*") -Exclude "*.pdb" | Copy-Item -Destination "out/app" -Recurse -Force` in `.github/workflows/build-matrix.yml` (which flattened `data/` contents — `app.so`, `icudtl.dat`, `flutter_assets/` — directly into `out/app/`, causing both the portable zip and Inno Setup installer to exit immediately with code `1`) with an explicit per-item `ForEach-Object` copy preserving `out/app/data/`.
- Added fail-fast Windows bundle layout assertions verifying `nexus_app.exe`, `flutter_windows.dll`, `data/icudtl.dat`, `data/flutter_assets` (plus `data/app.so` and Release VC++ CRT DLLs on `release`), and asserting `app.so`/`icudtl.dat`/`flutter_assets` are never dumped at the root of `out/app/`.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.1-01` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_1_01_REPO_AND_GIT_AUDIT.md`: Read-only repository and Git history audit covering all 57 commits on `main`, 350 tracked files (`1,523.0 KB`), zero tracked secrets/artifacts/binaries, license/version consistency, and logged findings (`BUG-001`, `DEBT-001`–`DEBT-006`, `SEC-001`).
#### Changed
- `ROADMAP.md`: Added complete Master Recovery & Production Roadmap (**Stages 0–11**, all phases & subphases, standardized status enum) while preserving the historical Stages 0–9 foundation table verbatim.
- `TODO.md`: Appended Stage 0 Recovery Audit section recording `S0-P0.1-01` (`IMPLEMENTED`, awaiting approval) and `S0-P0.1-02` (`READY`, not started).
#### Validated
- **`S0-P0.1-01`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.1-02` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_1_02_RUST_ARCH_AND_DEPS_AUDIT.md`: Read-only Rust workspace audit covering 21-crate acyclic DAG (`cargo metadata`), `nexus-frb-glue` isolation (`DEPS_ON_FRB_GLUE=[]`), `15,791` Rust LOC, `0` real `unsafe` blocks, `0` `todo!()`/`unimplemented!()`, `cargo deny check` (`0`), `cargo audit` (`0` CVEs across `231` deps vs `1,673` advisories), `210` third-party SPDX licenses, and findings (`BUG-002`, `BUG-003`, `DEBT-007`–`DEBT-009`, `SEC-002`).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.1-02` (`IMPLEMENTED`, awaiting approval) and `S0-P0.1-03` (`READY`, not started).
#### Validated
- **`S0-P0.1-02`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.1-03` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_1_03_FLUTTER_UI_AND_CONTRACTS_AUDIT.md`: Read-only full-source audit of all 12 Dart `lib/` files (`1,738` LOC), 5 test files (`364` LOC), `flutter_rust_bridge.yaml`, `analysis_options.yaml`, and `pubspec.yaml`; verified zero mock data and logged `BUG-004`–`BUG-006`, `DEBT-010`.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.1-03` (`IMPLEMENTED`, awaiting approval) and `S0-P0.1-04` (`READY`, not started).
#### Validated
- **`S0-P0.1-03`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.1-04` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_1_04_ANTIGRAVITY_SYSTEM_AUDIT.md`: Read-only audit of all 4 `AGENTS.md` files, `AGENTS_REGISTRY.md` (12 specialist roles), and all 20 `.agents/skills/*/SKILL.md` files (YAML valid, no invented config formats); logged `DEBT-011`, `DEBT-012`.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.1-04` (`IMPLEMENTED`, awaiting approval) and `S0-P0.1-05` (`READY`, not started).
#### Validated
- **`S0-P0.1-04`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.1-05` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_1_05_GITHUB_CI_AND_RELEASE_AUDIT.md`: Read-only audit of all 5 `.github/workflows/*.yml` files (YAML OK, 0 tabs, `contents: read`), 5 `.github/` templates, `GITHUB_POLICIES.md`, and release/packaging gates; logged `SEC-003`, `DEBT-013`, `DEBT-014`.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.1-05` (`IMPLEMENTED`, awaiting approval) and `S0-P0.1-06` (`READY`, not started).
#### Validated
- **`S0-P0.1-05`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.1-06` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_1_06_ENV_AND_TOOLCHAINS_AUDIT.md`: Live Windows host SDK/toolchain/disk/RAM audit (`flutter doctor -v`, `rustup show`, Cargo plugins, native/media/AI tools, `C:\nexus-bench` `8.1 GB`, `I:` `15.79 GB` free, `1.85 GB` free RAM, logged `DEBT-015`).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.1-06` (`IMPLEMENTED`, awaiting approval to close Phase `P0.1`) and `S0-P0.2-01` (`READY`, not started).
#### Validated
- **`S0-P0.1-06`** marked `VALIDATED` and **Phase `P0.1` (`Repository Audit`, 6/6 subphases) closed** with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-01` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_2_01_REQUIREMENTS_TRACEABILITY_AUDIT.md`: Honest traceability matrix mapping all `46` `FR-*`, `12` `NFR-*`, `20` `EC-*`, and `9` `OQ-*` against real Rust crates, `nexus-api`, Flutter UI, and native backends; logged `DEBT-016`.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-01` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-02` (`READY`, not started).
#### Validated
- **`S0-P0.2-01`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-02` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_2_02_UI_VIEWS_FUNCTIONAL_AUDIT.md`: 1:1 spec-vs-code functional matrix for all 16 UI views, keyboard/touch/a11y controls, missing honest states, and required Stage 2 `nexus-api` endpoints (`2/16` partial, `14/16` static `planned`, `0/16` linked, `0/16` mocks).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-02` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-03` (`READY`, not started).
#### Validated
- **`S0-P0.2-02`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-03` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_2_03_FILESYSTEM_AND_STORAGE_AUDIT.md`: Source-level audit of `nexus-filesystem` (`672` LOC), `nexus-metadata` (`236` LOC), and `nexus-storage` (`1,893` LOC); logged `BUG-007` and `DEBT-017`.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-03` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-04` (`READY`, not started).
#### Validated
- **`S0-P0.2-03`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-04` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_2_04_INDEXING_AND_SEARCH_AUDIT.md`: Full read audit of `nexus-indexer` (`lib.rs`, `watcher.rs`) and `nexus-search` (`lib.rs`), uncovering `BUG-008` (empty body on outbox/rebuild + `upsert_root` resetting `volume_uuid`/`sync_enabled`), `BUG-009` (`now_ms=0`, missing cancel/pagination/snippets/facets), and `BUG-010` (swallowed `notify` errors, no rename reconciliation or async multi-root loop).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-04` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-05` (`READY`, not started).
#### Validated
- **`S0-P0.2-04`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-05` (2026-12-22)
#### Added
- `docs/stage0_recovery/S0_P0_2_05_DOCUMENTS_AND_MEDIA_AUDIT.md`: Public API audit of `nexus-documents` (`624` LOC) and `nexus-media` (`376` LOC), separating real UTF-8 text/guard/math routines from `Unavailable*` PDF/Office/OCR/image/audio/video/STT trait-only stubs (`BUG-003`).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-05` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-06` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-06` (2026-12-22)
#### Validated
- **`S0-P0.2-05`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_2_06_AI_AND_KNOWLEDGE_AUDIT.md`: Public API audit of `nexus-semantic`, `nexus-ai`, and `nexus-knowledge`, separating real `NXV1`/RRF/firewall/graph code from `Unavailable*` LLM/embedding/reranker traits and logging `DEBT-018` (`InMemoryConsentGate` only, no live LLM evals, no entity extractor).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-06` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-07` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-07` (2026-12-22)
#### Validated
- **`S0-P0.2-06`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_2_07_EDITORS_AND_RECOVERY_AUDIT.md`: Audit of `nexus-editor` (`1,683` LOC) confirming honest `FullRoundTrip` (UTF-8 `txt`/`md`/`csv`/`tsv` only) vs `ReadOnly` (`pdf`/`docx`/`odt`/`xlsx`) and RAM-only media ops; logged `DEBT-019`.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-07` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-08` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-06` (2026-12-22)
#### Validated
- **`S0-P0.2-05`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_2_06_AI_AND_KNOWLEDGE_AUDIT.md`: Public API audit of `nexus-semantic`, `nexus-ai`, and `nexus-knowledge`, separating real `NXV1`/RRF/firewall/graph code from `Unavailable*` LLM/embedding/reranker traits and logging `DEBT-018` (`InMemoryConsentGate` only, no live LLM evals, no entity extractor).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-06` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-07` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-07` (2026-12-22)
#### Validated
- **`S0-P0.2-06`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_2_07_EDITORS_AND_RECOVERY_AUDIT.md`: Audit of `nexus-editor` (`1,683` LOC) confirming honest `FullRoundTrip` (UTF-8 `txt`/`md`/`csv`/`tsv` only) vs `ReadOnly` (`pdf`/`docx`/`odt`/`xlsx`) and RAM-only media ops; logged `DEBT-019`.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-07` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-08` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-08` (2026-12-22)
#### Validated
- **`S0-P0.2-07`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_2_08_ORG_SYNC_CRYPTO_SECURITY_AUDIT.md`: Audit of `nexus-crypto`, `nexus-sync`, `nexus-workflows`, `nexus-plugins`, and `nexus-jobs`; logged `DEBT-020` (OS keystores, relay server/TLS, WASM plugin sandbox, persistent job queue, thermal/battery probes).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-08` (`IMPLEMENTED`, awaiting approval) and `S0-P0.2-09` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.2-09` (2026-12-22)
#### Validated
- **`S0-P0.2-08`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_2_09_MOCKS_STUBS_DEADCODE_SWEEP.md`: Programmatic sweep confirming `7` `Unavailable*` backend structs, `2` `InMemory*` services, `1` `Unlinked*` repo, `0` `TODO`/`FIXME`/`HACK`/`dead_code`, `0` deceptive fake data, and `0` domain functions called across `19` core deps in `nexus-api/src/lib.rs`.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.2-09` (`IMPLEMENTED`, awaiting approval to close Phase `P0.2`) and `S0-P0.3-01` (`READY`, blocked on `P0.2` close approval).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.3-01` (2026-12-22)
#### Validated
- **`S0-P0.2-09`** marked `VALIDATED` and **Phase `P0.2` (`Functional Audit`, 9/9 subphases) closed** with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_3_01_BASELINE_VERIFICATION.md`: Live `7/7` pass baseline (`cargo fmt`, `clippy -D warnings`, `cargo test` `81/81` across `62` harnesses, Layer 0 `wasm32`, `flutter analyze`, `flutter test` `13/13`, `flutter build web --release` — `93.0s` total; plus `cargo deny` & `cargo audit` exit `0` from `S0-P0.1-02`).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.3-01` (`IMPLEMENTED`, awaiting approval) and `S0-P0.3-02` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.3-02` (2026-12-22)
#### Validated
- **`S0-P0.3-01`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_3_02_DEFECT_CLASSIFICATION.md`: Consolidated, deduplicated defect register covering `33` unique findings (`10` `BUG-*`, `20` `DEBT-*`, `3` `SEC-*` — `2` Critical, `7` High, `14` Medium, `8` Low, `2` Info).
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.3-02` (`IMPLEMENTED`, awaiting approval) and `S0-P0.3-03` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.3-03` (2026-12-22)
#### Validated
- **`S0-P0.3-02`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/REQUIREMENT_TRACEABILITY.md`: Full `46` `FR-*` + `12` `NFR-*` traceability table with honest statuses.
- `docs/IMPLEMENTATION_REGISTER.md`: Per-crate (`21`) and Flutter layer implementation register.
- `docs/TEST_EVIDENCE.md`: Live executed test/audit evidence log (`10` checks) + missing-evidence ledger.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.3-03` (`IMPLEMENTED`, awaiting approval) and `S0-P0.3-04` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.3-04` (2026-12-22)
#### Validated
- **`S0-P0.3-03`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/KNOWN_LIMITATIONS.md`: Permanent register of critical integration limits, missing native/runtime backends (`BUG-003`, `DEBT-017`–`020`), platform/signing limits, host environment blockers (`ENV-01`–`07`), and CI/governance caveats.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.3-04` (`IMPLEMENTED`, awaiting approval) and `S0-P0.3-05` (`READY`, not started).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.3-05` (2026-12-22)
#### Validated
- **`S0-P0.3-04`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/GAP_ANALYSIS.md` & `docs/PROJECT_STATUS.md`: Completed all 6/6 permanent master governance registers (`DEBT-004` resolved) with P0/P1/P2/P3 root-cause recovery sequencing.
#### Changed
- Updated `ROADMAP.md` and `TODO.md` to record `S0-P0.3-05` (`IMPLEMENTED`, awaiting approval) and `S0-P0.3-06` (`READY`, final subphase of Stage 0).

### Recovery Roadmap v2 — Stage 0 / `S0-P0.3-06` (2026-12-22)
#### Validated
- **`S0-P0.3-05`** marked `VALIDATED` with explicit user approval.
#### Added
- `docs/stage0_recovery/S0_P0_3_06_RECOVERY_PLAN_AND_STAGE0_GATE.md`: Per-stage recovery estimates & token ceilings (Stages 1–11, `~226–432h` provisional across `53` subphases), complete Stage 0 exit gate (`21/21` delivered), and Stage 1 entry scope (`S1-P1.1-01`).
#### Changed
- Updated `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md` (`S0-P0.3-06` `IMPLEMENTED`, awaiting approval to close Phase `P0.3` & Stage 0).
#### Validated
- **`S0-P0.3-06`** marked `VALIDATED`; **Phase `P0.3` (`6/6`) and Stage 0 (`21/21`) closed** with explicit user approval.

### Recovery Roadmap v2 — Stage 1 / `S1-P1.1-01` (2026-12-22)
#### Added
- `.gitattributes`: Enforced LF line endings matching `.editorconfig` (CRLF for `.bat`/`.cmd`/`.ps1`/`.iss`, binary flags for assets/jars/fonts) resolving `DEBT-002`.
#### Changed
- `.gitignore`: Added `*.nxrs` crash-recovery pattern (`DEBT-006`).
- `apps/nexus_app/pubspec.yaml`: Aligned version to `0.1.0+1` and updated description (`DEBT-001` — matches `Cargo.toml`/`nexus.iss`/`build-matrix.yml`).
- `README.md`, `docs/engineering/GITHUB_POLICIES.md`, `docs/requirements/ACCEPTANCE_MATRIX.md`, `TODO.md`: Updated stale status/count/disk/remote wording (`DEBT-003`, `DEBT-014` doc line, `DEBT-015` note, `DEBT-016` note).
- Updated `ROADMAP.md` and `docs/PROJECT_STATUS.md` (`S1-P1.1-01` `IMPLEMENTED`, awaiting approval; `S1-P1.1-02` `READY`).
#### Validated
- **`S1-P1.1-01`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 1 / `S1-P1.1-02` (2026-12-22)
#### Changed
- `deny.toml`: Removed unused `Unicode-DFS-2016` allowlist entry (`DEBT-009`) and stale `OQ-07` comment.
- `docs/ONBOARDING.md`: Removed stale `OQ-07` comment, updated crate count (`21` incl. `nexus-frb-glue`), added `flutter_rust_bridge_codegen =2.13.0` & persistent `CARGO_TARGET_DIR` tip (`DEBT-015`), and linked all 6 master recovery registers.
- Noted deliberate deferrals: `nexus-indexer` `#[allow(clippy::too_many_arguments)]` refactor deferred to `S3-P3.2` alongside `BUG-008`/`BUG-010`; `nexus-domain`/`nexus-events` deps retained in `nexus-api/Cargo.toml` for `S2-P2.2`.
- Updated `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md` (`S1-P1.1-02` `IMPLEMENTED`, awaiting approval to close `P1.1`).
#### Validated
- **`S1-P1.1-02`** marked `VALIDATED` and **Phase `P1.1` (`2/2`) closed** with explicit user approval.

### Recovery Roadmap v2 — Stage 1 / `S1-P1.2-01` (2026-12-22)
#### Changed
- `AGENTS.md`: Updated status enum to Master Roadmap v2 uppercase values, noted `nexus-frb-glue` leaf shim (`21` crates), and listed the 6 permanent master registers.
- `crates/AGENTS.md`: Updated workspace crate wording (`20` core crates + `nexus-frb-glue`).
- `docs/engineering/AGENTS_REGISTRY.md`: Assigned `crates/nexus-frb-glue/` and the 6 master registers to Principal Architect (`DEBT-011` partially resolved; skill updates follow in `S1-P1.2-02`).
- Updated `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md` (`S1-P1.2-01` `IMPLEMENTED`, awaiting approval; `S1-P1.2-02` `READY`).
#### Validated
- **`S1-P1.2-01`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 1 / `S1-P1.2-02` (2026-12-22)
#### Changed
- `.agents/skills/nexus-wf-release/SKILL.md`: Updated `Stage 9` → `Stage 11`, added master register updates, and aligned post-release status label (`DEBT-011` resolved).
- `.agents/skills/nexus-wf-subphase-implement/SKILL.md`: Aligned status enum to `IMPLEMENTED` and referenced the 6 permanent master registers.
- Updated `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md` (`S1-P1.2-02` `IMPLEMENTED`, awaiting approval to close `P1.2`; `S1-P1.3-01` `READY`).
#### Validated
- **`S1-P1.2-02`** marked `VALIDATED` and **Phase `P1.2` (`2/2`) closed** with explicit user approval.

### Recovery Roadmap v2 — Stage 1 / `S1-P1.3-01` (2026-12-22)
#### Changed
- Pinned Rust toolchain `"1.99.1"` in `ci.yml`, `security-audit.yml`, `performance.yml`, and `build-matrix.yml` (`DEBT-013`).
- `security-audit.yml`: Added `actions/cache@v4` caching for `cargo-deny` and `cargo-audit` binaries (`DEBT-013`).
- `ci.yml`: Widened governance artifact grep to cover `.pdb`, `.apk`, `.aab`, `.ipa`, `.zip`, `.tar`, `.gz`, `.7z`, `.db`, `.sqlite3`, `.nxrs`, `.bin`, `.safetensors`, `.pt`, `.pfx`, and `node_modules/`.
- `release.yml`: Added `concurrency` guard (`cancel-in-progress: false`) and stopped double-zipping single-file `*-setup` Windows installer `.exe` artifacts (`DEBT-014`).
- Honestly left open: `SEC-003` (40-char Action SHA pinning — no fabricated SHAs), live branch-protection/alerts verification (`gh` CLI `ENV-04` missing), and `release.yml` signing/CI-gate secrets.
- Updated `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md`.
#### Validated
- **`S1-P1.3-01`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 1 / `S1-P1.3-02` (2026-12-22)
#### Changed
- Committed `S1-P1.3-01` workflow hardening and pushed Stage 0 + Stage 1 commits cleanly to `origin/main` (`https://github.com/dayatin/NEXUS.git`).
- Marked `S1-P1.3-02` `IMPLEMENTED` *(live GitHub Actions run status & Windows `release` matrix re-run cannot be polled locally without `gh` CLI; awaiting user confirmation to close Stage 1 and begin Stage 2 `S2-P2.1-01`)*.
#### Validated
- **`S1-P1.3-02`** marked `VALIDATED` and **Stage 1 (`Engineering Foundation`, 6/6 subphases) closed** with explicit user approval *(live GitHub UI Actions check pending `ENV-04`)*.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.1-01` (2026-12-22)
#### Added
- `docs/architecture/STAGE2_API_SURFACE_PLAN.md`: Full Stage 2 bridge architecture, `flutter_rust_bridge.yaml` fixes (`BUG-004`), MinGW `.def` / MSVC `cdylib` symbol-export strategy (`DEBT-007`), `FileRef` `contentHash` fix (`BUG-006`), and phased 3-slice pure-Rust `nexus-api` `EngineSession` surface plan (`BUG-002`).
#### Changed
- Updated `docs/architecture/BRIDGE_SETUP_NOTES.md`, `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md` (`S2-P2.1-01` `IMPLEMENTED`, awaiting approval; `S2-P2.1-02` `READY`).
#### Validated
- **`S2-P2.1-01`** marked `VALIDATED` with explicit user approval; proceeding with recommended pure-Rust `nexus-api` `EngineSession` Slice 1 (`S2-P2.2-01`) before FRB codegen.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.2-01` (2026-12-22)
#### Added
- `crates/nexus-api/src/engine.rs`: Real pure-Rust `EngineSession` Slice 1 (`open`, `open_in_memory`, `integrity_check`, `schema_version`, `list_roots`, `add_root`, `remove_root`, `index_root`, safe paginated `list_directory`, `browse_files`, `stat_file`, `rename_file`, `copy_file`, `move_file`, `cancel_op`, `list_jobs`, `diagnostics`, `list_audit_log`) with `BUG-008` root-metadata preservation safeguard.
- `crates/nexus-api/tests/engine_slice1.rs`: Full end-to-end integration test with real temp directory, Unicode Arabic filenames, traversal rejection, no-clobber conflict, cooperative cancellation, and SQLite audit log verification.
#### Changed
- `crates/nexus-api/Cargo.toml` (added `serde_json.workspace = true`), `crates/nexus-api/src/lib.rs` (exported `engine` & DTOs).
- Updated `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md` (`S2-P2.2-01` `IMPLEMENTED`, awaiting approval; `S2-P2.2-02` `READY`).
#### Validated
- **`S2-P2.2-01`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.2-02` (2026-12-22)
#### Added
- `crates/nexus-api/src/slice2.rs`: Search (`open_search_dir`, `open_search_in_ram`, `sync_search_outbox`, `rebuild_search_index`, `search_files`, `exact_path_lookup`, `search_doc_count`), tags, manual/smart collections, exact SHA-256 `find_duplicates`, and bounded UTF-8 `extract_text_preview` (honest `ModelUnavailable` for binary formats until Stage 4).
- `crates/nexus-api/tests/engine_slice2.rs`: Integration tests covering outbox sync, Tantivy search, exact lookup, tags, smart collections, exact duplicates, rebuild parity, untrusted preview chunks, and honest PDF fallback.
#### Changed
- `crates/nexus-api/src/{engine,lib}.rs`, `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`.
#### Validated
- **`S2-P2.1-01`** marked `VALIDATED` with explicit user approval; proceeding with recommended pure-Rust `nexus-api` `EngineSession` Slice 1 (`S2-P2.2-01`) before FRB codegen.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.2-01` (2026-12-22)
#### Added
- `crates/nexus-api/src/engine.rs`: Real pure-Rust `EngineSession` Slice 1 (`open`, `open_in_memory`, `integrity_check`, `schema_version`, `list_roots`, `add_root`, `remove_root`, `index_root`, safe paginated `list_directory`, `browse_files`, `stat_file`, `rename_file`, `copy_file`, `move_file`, `cancel_op`, `list_jobs`, `diagnostics`, `list_audit_log`) with `BUG-008` root-metadata preservation safeguard.
- `crates/nexus-api/tests/engine_slice1.rs`: Full end-to-end integration test with real temp directory, Unicode Arabic filenames, traversal rejection, no-clobber conflict, cooperative cancellation, and SQLite audit log verification.
#### Changed
- `crates/nexus-api/Cargo.toml` (added `serde_json.workspace = true`), `crates/nexus-api/src/lib.rs` (exported `engine` & DTOs).
- Updated `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md` (`S2-P2.2-01` `IMPLEMENTED`, awaiting approval; `S2-P2.2-02` `READY`).
#### Validated
- **`S2-P2.2-01`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.2-02` (2026-12-22)
#### Added
- `crates/nexus-api/src/slice2.rs`: Search (`open_search_dir`, `open_search_in_ram`, `sync_search_outbox`, `rebuild_search_index`, `search_files`, `exact_path_lookup`, `search_doc_count`), tags, manual/smart collections, exact SHA-256 `find_duplicates`, and bounded UTF-8 `extract_text_preview` (honest `ModelUnavailable` for binary formats until Stage 4).
- `crates/nexus-api/tests/engine_slice2.rs`: Integration tests covering outbox sync, Tantivy search, exact lookup, tags, smart collections, exact duplicates, rebuild parity, untrusted preview chunks, and honest PDF fallback.
#### Changed
- `crates/nexus-api/src/{engine,lib}.rs`, `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`.
#### Validated
- **`S2-P2.2-02`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.2-03` (2026-12-22)
#### Added
- `crates/nexus-api/src/slice3.rs`: Deterministic `classify_indexed_file`, honest `ModelUnavailable` `ask_rag_honest`, `kg_related_files`, `storage_summary`, `large_files`, `cleanup_recommendations` (`requires_approval=true`, `dry_run=true`), `supported_edit_formats`, full UTF-8 `EditSession` lifecycle (`open_edit_session`, `apply_edit_text`, `undo_edit`, `redo_edit`, `save_edit_session`), and honest `sync_status`.
- `crates/nexus-api/tests/engine_slice3.rs`: End-to-end integration tests verifying all Slice 3 APIs, dry-run invariants, round-trip file save, binary `ReadOnly` rejection, and honest AI/sync status.
#### Changed
- `crates/nexus-api/src/{engine,lib}.rs`, `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md` (all 3 pure-Rust `P2.2` slices delivered; awaiting approval to close `P2.2` and begin `S2-P2.1-02` FRB codegen).
#### Validated
- **`S2-P2.2-03`** marked `VALIDATED` and **Phase `P2.2` (`3/3` pure-Rust `nexus-api` slices) closed** with explicit user approval (`BUG-002` resolved in pure Rust).

### Recovery Roadmap v2 — `BUG-008` Fix (`nexus-search` + `nexus-indexer`) (2026-12-22)
#### Fixed
- `crates/nexus-search/src/lib.rs`: Loaded persisted SQLite `chunks.text_excerpt` (bounded to 1 MiB, UTF-8 char-boundary safe) in both `sync_outbox_batch` and `rebuild_from_store` instead of indexing empty `""`, and replaced hardcoded `now_ms = 0` in `mark_outbox_processed` with live Unix ms (`BUG-008`, partial `BUG-009`).
- `crates/nexus-indexer/src/lib.rs`: Preserved existing `volume_uuid`, `sync_enabled`, and `created_at_ms` across `index_storage_root` re-indexes (`BUG-008`).
- `crates/nexus-api/src/engine.rs`: Removed redundant caller-side `BUG-008` root-metadata workaround.
- Added regression tests `bug_008_outbox_sync_and_rebuild_preserve_chunk_body_text` and `bug_008_index_storage_root_preserves_existing_root_metadata`.
#### Validated
- **`BUG-008`** marked `VALIDATED` with explicit user approval.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.1-03` (2026-12-22)
#### Fixed
- `apps/nexus_app/lib/core/contracts/nexus_contracts.dart`: Added `contentHash` field on `FileRef` eliminating lossy `'content_hash': null` serialization (`BUG-006`).
#### Added
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`: Typed Dart mirrors matching `nexus-api` `engine.rs`/`slice2.rs`/`slice3.rs` `serde` JSON 1:1.
#### Changed
- `apps/nexus_app/lib/core/contracts/nexus_repository.dart`: Expanded `NexusEngineRepository` with typed service methods; `UnlinkedEngineRepository` throws honest `NexusError` (never fabricates files/hits/answers).
- `apps/nexus_app/test/contracts_test.dart`: Added `contentHash`, v1 DTO round-trip, and honest unlinked-repo tests.
- Updated `ROADMAP.md` and `TODO.md`.
#### Validated
- **`S2-P2.1-03`** marked `VALIDATED` with explicit user approval; pushed Stage 2 checkpoint (`7d2487d..HEAD`) to `origin/main`.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.1-02` Partial Progress (`BLOCKED` on `libclang.dll`) (2026-12-22)
#### Added / Verified
- Installed `flutter_rust_bridge_codegen v2.13.0` and `cargo-expand` locally.
- Created `crates/nexus-frb-glue/src/api.rs` (27 panic-contained JSON bridge endpoints wrapping `EngineSession`), exposed `pub mod api;` in `lib.rs`, pinned `flutter_rust_bridge = "=2.13.0"` in `nexus-frb-glue/Cargo.toml` (all 20 core crates remain strictly `unsafe_code = "forbid"`), and pinned `flutter_rust_bridge: 2.13.0` + `ffigen: ^13.0.0` in `apps/nexus_app/pubspec.yaml`.
- Fixed `apps/nexus_app/flutter_rust_bridge.yaml` against the real `v2.13.0` schema (`BUG-004` config fixed).
- Verified `cargo clippy -p nexus-frb-glue --lib -- -D warnings` (`0`), `cargo test -p nexus-frb-glue --lib` (`1/1`), `cargo deny check` (`0`; `allo-isolate 0.1.27` manifest `no-license-field` warning logged).
#### Blocked
- `flutter_rust_bridge_codegen generate` parsed all 27 endpoints but stopped at `ffigen` requiring `libclang.dll` (LLVM-MinGW ships `libclang-cpp.dll` only) → install `LLVM.LLVM` or run codegen on CI.
- Re-confirmed debug MinGW `cdylib` linker cap (`got 86742, max 65535` symbols); kept `crate-type = ["rlib"]` until `frb_generated.rs` + MSVC/`.def` export list are enabled.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.1-02` Bindings Generated & Verified (2026-12-22)
#### Added / Verified
- Installed `LLVM 23.1.7` (`winget install LLVM.LLVM`) providing `C:\Program Files\LLVM\bin\libclang.dll`.
- Generated real `flutter_rust_bridge` `2.13.0` bindings via `flutter_rust_bridge_codegen generate --llvm-path "C:\Program Files\LLVM" "--llvm-compiler-opts=-IC:/PROGRA~1/LLVM/lib/clang/23/include"`:
  - `crates/nexus-frb-glue/src/frb_generated.rs`
  - `apps/nexus_app/lib/core/bridge/frb_generated/{api.dart,frb_generated.dart,frb_generated.io.dart}`
- Repositioned `mod frb_generated;` below `//!` inner doc comments in `crates/nexus-frb-glue/src/lib.rs` with `#[allow(missing_docs, clippy::all)]`.
- Verified: `cargo test -p nexus-frb-glue --lib` (`1/1`), `cargo clippy -p nexus-frb-glue --lib -- -D warnings` (`0`), `cargo fmt --all -- --check` (`0`), `flutter analyze` (`0` issues), `flutter test` (`15/15`).
- Honest remaining item: native `cdylib` link awaits MSVC (`ENV-02` / `windows-latest` CI) or explicit `.def` export list (`DEBT-007`).
#### Validated
- **`S2-P2.1-02`** marked `VALIDATED` and **Phase `P2.1` (`3/3`) closed** with explicit user approval; pushed generated FRB `2.13.0` bindings to `origin/main`.

### Recovery Roadmap v2 — Stage 2 / `S2-P2.3-01` (2026-12-22)
#### Added
- `apps/nexus_app/lib/core/bridge/rust_bridge_json_codec.dart`: Pure-Dart JSON decoding & `NexusError` unwrapping helper.
- `apps/nexus_app/lib/core/bridge/bridge_bootstrap{,_io,_web}.dart`: Web-safe conditional import bootstrapper returning live `RustBridgeEngineRepository` when native `nexus_frb_glue` loads, or honest `UnlinkedEngineRepository` on Web / when native DLL is absent.
- `apps/nexus_app/test/bridge_codec_test.dart`: Codec, error unwrapping, and safe fallback unit tests.
#### Changed
- `apps/nexus_app/lib/main.dart`: Replaced hardcoded `const UnlinkedEngineRepository()` with `await createNexusRepository()` (`BUG-001` resolved at app wiring layer; native DLL execution awaits `DEBT-007` `cdylib`).
- Updated `ROADMAP.md`, `TODO.md`, and `docs/PROJECT_STATUS.md`.
#### Validated
- **`S2-P2.3-01`** marked `VALIDATED` with explicit user approval (`flutter analyze` 0, `flutter test` `18/18`, `flutter build web --release` exit `0`).

### Recovery Roadmap v2 — Stage 2 / `S2-P2.3-02` (2026-12-22)
#### Added
- `apps/nexus_app/lib/features/views/connected_views.dart`: Connected `NexusBrowseView` (roots, pagination, directory descend/up, index root progress/summary, skipped-entry indicator, permission/error retry), `NexusSearchView` (fuzzy/ext filters, empty/error retry, honest file-ID/score display awaiting `BUG-009` snippet hydration), `NexusStorageView` (metrics + dry-run/requires-approval cleanup recommendations), and `NexusSyncView` (honest unconfigured/disconnected/connected status + refresh).
- `apps/nexus_app/test/connected_views_test.dart`: Widget tests using a test-only `_FakeLinkedRepository` strictly inside `test/` covering unlinked, empty, populated, pagination, indexing, and error/retry paths.
#### Changed
- `apps/nexus_app/lib/features/shell/adaptive_shell.dart` & `apps/nexus_app/lib/features/views/nexus_view_body.dart`: Passed `NexusEngineRepository` to views and wired `Browse`, `Search`, `Storage Intelligence`, and `Sync` to the new live-state widgets; updated `Home` badge text from stale `Stage 2 P2.1 Shell` to `Engine Unlinked`.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S2-P2.3-02`** marked `VALIDATED`; **Phase `P2.3` (`2/2`)** and **Stage 2 (`Rust–Flutter Integration`) closed** with explicit user approval (`flutter analyze` 0, `flutter test` `23/23`, `flutter build web --release` exit `0`).
#### Validated
- **`S3-P3.1-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-filesystem -p nexus-api` `14/14`).

### Recovery Roadmap v2 — Stage 3 / `S3-P3.1-02` (2026-12-22)
#### Fixed / Security Hardening
- `crates/nexus-filesystem/src/path_guard.rs`:
  - Walked upward to the nearest existing ancestor (stopping on dangling symlinks via `symlink_metadata`) so non-existent nested paths under an escaping symlink/junction (`escape_link/new_dir/payload.txt`) cannot bypass root containment.
  - Added Windows-only rejection of `:` inside path segments to block NTFS alternate data stream (`foo.txt:stream`) escapes.
- `crates/nexus-filesystem/src/discovery.rs`:
  - Added explicit `canon.starts_with(&canonical_root)` check on `ft.is_dir()` entries to block Windows NTFS directory junctions even when `ft.is_symlink()` is false.
  - Rejected non-directory root paths cleanly with `NexusErrorCode::InvalidArgument`.
  - Moved `max_entries` truncation check after `ft.is_file()` so empty subdirs/skipped links no longer cause false truncation flags.
#### Added
- `crates/nexus-filesystem/tests/filesystem_integration.rs`: Added `discovery_rejects_file_root_handles_missing_and_preserves_nfc_nfd` and `symlink_or_junction_escape_and_nested_ancestor_are_blocked` (real Windows NTFS junction / Unix symlink test).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S3-P3.1-02`** marked `VALIDATED` and **Phase `P3.1` (`2/2`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-filesystem` `10/10`).

### Recovery Roadmap v2 — Stage 3 / `S3-P3.2-01` (2026-12-22)
#### Fixed (`BUG-010`)
- `crates/nexus-indexer/src/watcher.rs` & `lib.rs`:
  - Stopped silently swallowing `notify::Error` events; added atomic `WatchHealth` (`overflowed`, `error_count`, `last_error`) and `WatchBatch` (`needs_full_rescan()`).
  - Propagated `event.need_rescan()` and `TrySendError::Full` queue overflows so callers always trigger a full incremental reconciliation even when `paths` is empty.
  - Added `wait_for_batch()`, `reconcile_batch()`, `drain_health()`, and pure `process_notify_result()` while preserving compatibility of `wait_for_changes()` and `reconcile_next_change()`.
#### Added / Verified
- `crates/nexus-indexer/tests/watcher_integration.rs`: Expanded to test real live `notify` create → rename → delete reconciliation plus deterministic overflow, `notify::Error`, and `Flag::Rescan` fault-injection tests.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S3-P3.2-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-indexer` `5/5`).

### Recovery Roadmap v2 — Stage 3 / `S3-P3.2-02` (2026-12-22)
#### Added
- `crates/nexus-storage/src/repo.rs`: Added `get_file_hash()` and atomic `relocate_file()` preserving canonical `file_id`, tags, collections, and graph edges when `new_rel_path` is unoccupied (gracefully returning `Ok(None)` on path conflicts).
- `crates/nexus-indexer/src/lib.rs`: Added `IndexReport::renamed` and unambiguous 1-to-1 `(sha256, size_bytes)` rename/move reconciliation on complete hashed scans; preserves interrupted/truncated scan safety with zero false deletions.
- `crates/nexus-indexer/tests/indexer_integration.rs`: Added `rename_and_move_preserve_file_id_and_attached_tags` and `truncated_scan_recovers_cleanly_without_false_deletions`.
#### Changed
- `crates/nexus-indexer/tests/watcher_integration.rs`: Updated live rename assertion to expect `renamed: 1, removed: 0` (preserving `file_id`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S3-P3.2-02`** marked `VALIDATED` and **Phase `P3.2` (`2/2`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-storage -p nexus-indexer -p nexus-api` `19/19`).

### Recovery Roadmap v2 — Stage 3 / `S3-P3.3-01` (2026-12-22)
#### Added / Changed
- `apps/nexus_app/lib/features/views/connected_views.dart`:
  - Added dependency-free `formatTimestampUtc()`.
  - Upgraded `NexusBrowseView` with clickable breadcrumb navigation, text & kind (`All`/`Folders`/`Files`) filtering with honest `Page-scoped filter` pill when `total > entries.length`, dirs-first sorting (`Name`/`Size`/`Modified`, ascending/descending), and an adaptive metadata inspector (side pane `>=720 dp`, modal bottom sheet on compact width) showing exact `DirEntryDto` metadata (`Name`, `Type`, `Root`, `Relative Path`, `Extension`, `Size`, `Modified`).
- `apps/nexus_app/test/connected_views_test.dart`: Added UTC formatter checks, breadcrumb navigation, kind/text filter + sort toggle, wide side-pane inspector, and compact bottom-sheet inspector widget tests (`24/24` total).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S3-P3.3-01`** marked `VALIDATED` with explicit user approval (`flutter analyze` 0, `flutter test` `24/24`, `flutter build web --release` exit `0`).

### Recovery Roadmap v2 — Stage 3 / `S3-P3.3-02` (2026-12-22)
#### Added / Changed
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`: Added `FileOpDto` matching `nexus-api::FileOpDto`.
- `apps/nexus_app/lib/core/contracts/nexus_repository.dart`: Added `addRoot`, `removeRoot`, `renameFile`, `copyFile`, `moveFile` to `NexusEngineRepository` and honest `UnlinkedEngineRepository` error implementations.
- `apps/nexus_app/lib/core/bridge/rust_bridge_json_codec.dart` & `bridge_bootstrap_io.dart`: Added `decodeRootJson`/`decodeFileOpJson`, wired `addRoot`/`removeRoot` to generated FRB `2.13.0` functions, and returned honest `modelUnavailable` for `renameFile`/`copyFile`/`moveFile` pending the next FRB codegen refresh (`DEBT-007`).
- `apps/nexus_app/lib/features/views/connected_views.dart`: Added multi-select mode (`Select visible`, `Clear`, batch `Move selected`), Inspector-top `Rename`/`Copy`/`Move` buttons (preventing below-the-fold clipping on `1280×800`), reversible `_undoStack` for rename/move/batch-move (non-destructive copy never queues silent deletes), `ValueKey` row stability on virtualized `ListView.separated`, and `_DestinationPromptDialog` owning its `TextEditingController` lifecycle cleanly across exit animations.
- `apps/nexus_app/test/connected_views_test.dart` & `bridge_codec_test.dart`: Added unit/widget coverage for `decodeRootJson`, `decodeFileOpJson`, rename+undo, non-destructive copy, conflict error handling, and multi-select batch move+undo (`25/25` total).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S3-P3.3-02`** marked `VALIDATED`; **Phase `P3.3` (`2/2`)** and **Stage 3 (`Filesystem and Storage`) closed** with explicit user approval (`flutter analyze` 0, `flutter test` `25/25`, `flutter build web --release` exit `0`).

### Recovery Roadmap v2 — Stage 4 / `S4-P4.1-01` (2026-12-22)
#### Fixed (`BUG-009`)
- `crates/nexus-search/src/lib.rs`:
  - Added `offset` pagination to `SearchQuery` (`search()` and `search_page()`), exact `total_hits`, `SearchFacets` (`by_ext`, `by_root`, bounded `MAX_FACET_SCAN_DOCS = 20_000`), plain-text UTF-8 `build_plain_snippet()` (zero HTML injection, bounded `200` chars), and hydrated `SearchHitRich`.
  - Added `bulk_upsert_documents()` (single writer/commit), `sync_outbox_batch_cancellable()` (coalescing duplicate `file_id` mutations per batch), and `rebuild_from_store_cancellable()` (aborts before commit so existing index stays intact).
- `crates/nexus-api/src/slice2.rs` & `lib.rs`: Added `offset` (`#[serde(default)]`) to `SearchRequestDto`, plus `FacetBucketDto`, `SearchFacetsDto`, `RichSearchHitDto`, `SearchPageDto`, and `EngineSession::search_files_page()`.
#### Added / Verified
- `crates/nexus-search/tests/search_integration.rs`: Added `bug_009_search_page_facets_snippets_pagination_coalescing_and_cancel` and `bulk_upsert_documents_commits_single_batch`.
- `crates/nexus-api/tests/engine_slice2.rs`: Verified `search_files_page()` returns hydrated metadata and facets.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S4-P4.1-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-search -p nexus-api` `12/12`).

### Recovery Roadmap v2 — Stage 4 / `S4-P4.1-02` (2026-12-22)
#### Added / Changed
- `crates/nexus-search/src/lib.rs`: Added `3.0×` `display_name` BM25 field boost so filename hits outrank body-only hits.
- `crates/nexus-search/examples/search_bench.rs`: Added reproducible `--release` benchmark outputting raw JSON metrics (10k RAM corpus + 2k SQLite/Tantivy `search_page` corpus).
- `crates/nexus-search/tests/search_integration.rs`: Added `filename_boost_ranks_display_name_match_above_body_only_match`.
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart`, `bridge_bootstrap_io.dart`: Added `offset`, `FacetBucketDto`, `SearchFacetsDto`, `RichSearchHitDto`, `SearchPageDto`, and `searchFilesPage()` (honest `modelUnavailable` on native bridge until FRB codegen refresh `DEBT-007`).
- `apps/nexus_app/lib/features/views/connected_views.dart` & `test/connected_views_test.dart`: Upgraded `NexusSearchView` with hydrated filename/path/snippet rows, clickable `ext`/`root` facet chips, offset pagination, and cooperative `Cancel` button (stale response guard via generation counter).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S4-P4.1-02`** marked `VALIDATED` and **Phase `P4.1` (`2/2`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-search` `7/7`, `--release` `search_bench`, `flutter analyze` 0, `flutter test` `25/25`, `flutter build web --release` exit `0`).

### Recovery Roadmap v2 — Stage 4 / `S4-P4.2-01` (2026-12-22)
#### Added
- `crates/nexus-media/src/image_header.rs` & `tests/image_header_integration.rs`: Pure-safe (`unsafe_code = "forbid"`, zero new deps) `PNG`/`GIF`/`BMP`/`JPEG`/`WebP` header & dimension inspection enforced by `MediaLimits` (`EC-08` pixel-flood cap).
- `crates/nexus-documents/src/pdf_header.rs`: Pure-safe bounded `%PDF-` header, `/Encrypt` hint, and heuristic `/Type /Page` count inspector (never executes JS; explicitly marks `is_page_count_exact = false`).
- `crates/nexus-api/src/slice2.rs` & `lib.rs`: Added `FilePreviewDto` enum (`Text` / `ImageHeader` / `PdfHeader`) and unified `EngineSession::preview_file()`, honestly returning `ModelUnavailable` for audio/video/Office/archive formats pending `S4-P4.2-02`/`P4.3`.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S4-P4.2-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-media -p nexus-documents -p nexus-api` `17/17`).
#### Validated
- **`S4-P4.2-02`** marked `VALIDATED` and **Phase `P4.2` (`2/2`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-media -p nexus-documents -p nexus-api` `19/19`).

### Recovery Roadmap v2 — Stage 4 / `S4-P4.3-01` (2026-12-22)
#### Added
- `crates/nexus-documents/src/adapters.rs` & `tests/adapters_integration.rs` (zero new deps, zero AGPL/GPL, `unsafe_code = "forbid"`):
  - `CliPdfExtractor` (`pdftotext`) and `CliOcrEngine` (`tesseract`) runtime-probed adapters with zero shell invocation, `--` flag-injection guard, `sanitize_ocr_language`, `16 MiB` stdout cap, `untrusted = true` tagging, and honest `ModelUnavailable` degradation when binaries are absent (`ENV-05`).
  - `StoredOfficeExtractor` for uncompressed (method 0) `.docx`/`.odt`/`.xlsx` XML parts, validated via `validate_archive_entries` (`EC-09`) with XXE-safe `strip_xml_to_plain_text`; honestly returns `ModelUnavailable` for `DEFLATE` entries until SPDX-clean `flate2` + `quick-xml` are approved.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S4-P4.3-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-documents` `10/10`).

### Recovery Roadmap v2 — Stage 4 / `S4-P4.3-02` (2026-12-22)
#### Added
- `crates/nexus-media/src/intelligence.rs` & `tests/intelligence_integration.rs` (zero new deps, zero GPL codecs, `unsafe_code = "forbid"`):
  - `find_similar_images`: bounded union-find perceptual-hash (`dHash`) near-duplicate clustering with configurable Hamming threshold and quadratic safety cap.
  - `build_scene_index`: provenance-anchored `SceneIndexEntry` wrapping `detect_scene_boundaries` with `FileId`, `scene_index`, `CitationLocator::TimestampMs`, and `duration_ms`.
  - `CliWhisperTranscriber`, `parse_whisper_srt`, and `sanitize_stt_language`: runtime-probed local `whisper.cpp` CLI adapter (zero shell, strict lang allowlist, `16 MiB` stdout cap, every segment tagged `untrusted = true`, honest `ModelUnavailable` when binary or model weights are absent per `ENV-05`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S4-P4.3-02`** marked `VALIDATED`; **Phase `P4.3` (`2/2`)** and **Stage 4 (`Search and Content Intelligence`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-media` `9/9`).

### Recovery Roadmap v2 — Stage 5 / `S5-P5.1-01` (2026-12-22)
#### Added
- `crates/nexus-semantic/src/loopback.rs` & `tests/loopback_integration.rs` (zero new deps, `unsafe_code = "forbid"`):
  - `LoopbackEndpoint` strictly allowing only `127.0.0.1` / `localhost` / `::1` (rejecting all external hosts with `PermissionDenied` to block unauthorized uploads).
  - `LoopbackEmbeddingProvider` implementing Ollama `/api/embed` JSON over bounded `TcpStream` (`8 MiB` cap, dim/finiteness/count validation, honest `ModelUnavailable` when unreachable).
- `crates/nexus-api/src/engine.rs`, `slice3.rs`, `lib.rs` & `tests/engine_slice3.rs`:
  - Wired `QuantizedVectorStore` (`NXV1`) into `EngineSession` with `open_vector_store`, `save_vector_shard`, `load_vector_shard`, `vector_live_count`, `upsert_chunk_vector`, and permission-isolated `hybrid_search` (`HybridHitDto`, RRF fusion over Tantivy + `NXV1`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S5-P5.1-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-semantic -p nexus-api` `14/14`).

### Recovery Roadmap v2 — Stage 5 / `S5-P5.1-02` (2026-12-22)
#### Added / Changed
- `crates/nexus-api/src/slice3.rs` & `tests/engine_slice3.rs`: Added `hybrid_search_filtered()` enforcing both `allowed_roots` and `allowed_modalities` isolation cleanly alongside backward-compatible `hybrid_search()`.
- `crates/nexus-semantic/examples/vector_bench.rs`: Reproducible `--release` `NXV1` `i8` benchmark (`10k × 384-dim` synthetic unit vectors, zero deps).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S5-P5.1-02`** marked `VALIDATED` and **Phase `P5.1` (`2/2`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-semantic -p nexus-api` `14/14`, `--release` `vector_bench` `recall@10=0.9750`).

### Recovery Roadmap v2 — Stage 5 / `S5-P5.2-01` (2026-12-22)
#### Added / Changed
- `crates/nexus-ai/src/loopback_llm.rs` & `tests/loopback_llm_integration.rs` (zero new deps, `unsafe_code = "forbid"`):
  - `LoopbackLlmRunner` implementing `LlmRunner` against Ollama `/api/generate` strictly over `LoopbackEndpoint` (`127.0.0.1`/`localhost`/`::1` only, `8 MiB` response cap, `outbound_network_used = false`).
  - Wraps untrusted file excerpts in escaped `<untrusted_file_data>` XML delimiters (`escape_untrusted_xml`) before sending to the model (`FR-AI-07`).
- `crates/nexus-ai/src/registry.rs` & `router.rs`: Added `ModelRegistry::smallest_available_for()` and updated throttled routing in `route_ai_task()` to select the lightest fitting local model under RAM/thermal/battery pressure (`NFR-RES-01`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S5-P5.2-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-ai` `12/12`).

### Recovery Roadmap v2 — Stage 5 / `S5-P5.2-02` (2026-12-22)
#### Resolved (`DEBT-018`) / Added
- `crates/nexus-storage/src/repo.rs`: Added `ConsentGrantRecord`, `grant_consent()`, `revoke_consent()`, `is_consent_granted()`, and `list_consent_grants()` persisting default-OFF consent grants inside canonical SQLite `consent_grants` (zero schema change).
- `crates/nexus-api/src/slice3.rs`, `lib.rs` & `tests/engine_slice3.rs`: Added `ConsentGrantDto` + audited `grant_consent`/`revoke_consent`/`is_consent_granted`/`list_consent_grants` endpoints with reopen persistence verification.
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart`, `bridge_bootstrap_io.dart`: Added `RagCitationDto`, `RagAnswerDto`, and `askRag()` (honest `modelUnavailable` when unlinked or no model runtime is provisioned).
- `apps/nexus_app/lib/features/views/connected_views.dart`, `nexus_view_body.dart` & `test/connected_views_test.dart`: Wired honest `NexusAiWorkspaceView` (offline/default-OFF badges, citation verification cards, `FR-AI-07` untrusted-content warning banner, honest unavailable error retry).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md`.
#### Validated
- **`S5-P5.2-02`** marked `VALIDATED` and **Phase `P5.2` (`2/2`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-storage -p nexus-api` `12/12`, `flutter analyze` 0, `flutter test` `26/26`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 5 / `S5-P5.3-01` (2026-12-22)
#### Added / Changed
- `crates/nexus-knowledge/src/ingest.rs`, `lib.rs` & `tests/knowledge_integration.rs` (zero new deps, `unsafe_code = "forbid"`):
  - Added deterministic `ingest_file_metadata_projection()` projecting factual SQLite file, `has_format`, `in_folder`, and `tagged_with` edges atomically into `kg_entities`/`kg_edges` with explicit confidence scores (never fabricating LLM-guessed relationships).
  - Added integration test `metadata_kg_ingestion_links_files_by_folder_format_and_tags`.
- `crates/nexus-api/src/slice3.rs`: Exposed `EngineSession::kg_ingest_file()` (caught and removed duplicate method definition during verification).
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart`, `bridge_bootstrap_io.dart`: Added `RelatedFileDto` and `getKgRelatedFiles()` (honest `modelUnavailable` pending FRB refresh `DEBT-007`).
- `apps/nexus_app/lib/features/views/connected_views.dart`, `nexus_view_body.dart`, `test/connected_views_test.dart`, `test/accessibility_and_components_test.dart`: Added honest `NexusKnowledgeGraphView` (`fileId` lookup, `minConfidence` slider `0.1–1.0`, empty/unlinked/error-retry states), added widget test, and updated `Ctrl+K` assertion.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S5-P5.3-01` → `IMPLEMENTED`, awaiting user sign-off).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-knowledge -p nexus-api --all-targets -- -D warnings` (`0`, `1.69s`), `cargo test -p nexus-knowledge -p nexus-api` (`10/10` passed, `0`).
- `flutter analyze` (`No issues found!`, `2.3s`), `flutter test` (`27/27` passed, `12s`), `flutter build web --release` (`Built build\web`, `53.8s`, Wasm dry run OK).
#### Validated
- **`S5-P5.3-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-knowledge -p nexus-api` `10/10`, `flutter analyze` 0, `flutter test` `27/27`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 5 / `S5-P5.3-02` (2026-12-22)
#### Added / Changed
- `crates/nexus-api/src/slice3.rs`, `lib.rs` & `tests/engine_slice3.rs` (zero new deps, `unsafe_code = "forbid"`):
  - Updated `classify_indexed_file()` to pass a bounded UTF-8 chunk excerpt (`<= 4 KiB`, `truncate_utf8_bytes`, strictly untrusted `FR-AI-07`) with deterministic `""` fallback.
  - Added `RecommendationDto` and `EngineSession::recommend_related_files()` wrapping `nexus_knowledge::recommend_related_files()` with human-readable reasons.
  - Added `OrganizationPlanItemDto`, `EngineSession::plan_tag_organization()` (`dry_run = true`, `requires_approval = true`, zero writes), `approve_tag_suggestion()` (strict tag/confidence validation, `ai_suggested` source matching SQLite `CHECK` constraint, `tag_suggestion_approved` audit log), and `reject_tag_suggestion()` (zero tag writes, `tag_suggestion_rejected` audit log).
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart` & `core/bridge/bridge_bootstrap_io.dart`: Added `RecommendationDto`, `OrganizationPlanItemDto`, `getRecommendations`, `planTagOrganization`, `approveTagSuggestion`, `rejectTagSuggestion` (honest `modelUnavailable` pending FRB refresh `DEBT-007`).
- `apps/nexus_app/lib/features/views/connected_views.dart` & `test/connected_views_test.dart`: Upgraded `NexusKnowledgeGraphView` with `SegmentedButton` tabs (`Related`, `Recommendations`, `Tag Plan`), `Dry run · approval required` status pill, reason chips, explicit Approve/Reject controls with immediate status feedback, and widget test coverage.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S5-P5.3-02` → `IMPLEMENTED`, awaiting sign-off to close Phase `P5.3` & Stage 5).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-knowledge -p nexus-api --all-targets -- -D warnings` (`0`, `7.52s`), `cargo test -p nexus-knowledge -p nexus-api` (`10/10` passed, `0`).
- `flutter analyze` (`No issues found!`, `3.8s`), `flutter test` (`28/28` passed, `12s`), `flutter build web --release` (`Built build\web`, `41.1s`, Wasm dry run OK).
#### Validated
- **`S5-P5.3-02`** marked `VALIDATED`; **Phase `P5.3` (`2/2`)** and **Stage 5 (`Semantic Search and AI`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-knowledge -p nexus-api` `10/10`, `flutter analyze` 0, `flutter test` `28/28`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 6 / `S6-P6.1-01` (2026-12-22)
#### Added / Changed
- `crates/nexus-api/src/slice3.rs`, `lib.rs` & `tests/engine_slice3.rs` (zero new deps, `unsafe_code = "forbid"`):
  - Added `state` field to `EditSessionDto` (`active`, `saved`, `conflict`, `recovered`, `discarded`).
  - Added `RecoveryDraftDto`, `RecoveryResultDto`, `close_edit_session()`, `save_edit_session_as_conflict_copy()` (audited `save_edit_conflict_copy`), `autosave_edit_session()`, `list_recovery_drafts()`, `recover_edit_session()`, and `discard_recovery_draft()` wrapping `nexus_editor::recovery`.
  - Added end-to-end integration test verifying autosave → close → external disk edit → recovery drift flag → conflict block → non-clobbering conflict copy + audit → discard.
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart` & `core/bridge/bridge_bootstrap_io.dart`: Added `state` to existing `EditSessionDto`, exposed `getSupportedEditFormats`/`openEditSession`/`applyEditText`/`undoEdit`/`redoEdit`/`saveEditSession`/`saveEditConflictCopy`/`closeEditSession` (honest `modelUnavailable` pending FRB refresh `DEBT-007`).
- `apps/nexus_app/lib/features/views/connected_views.dart`, `nexus_view_body.dart` & `test/connected_views_test.dart`: Added honest `NexusEditorsView` wired to `NexusDestination.editors` (format registry pills, dirty/state badges, Undo/Redo, Save, EC-11 Conflict banner + `Save Conflict Copy`, Close, honest PDF read-only refusal) + widget test.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S6-P6.1-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P6.1`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-editor -p nexus-api --all-targets -- -D warnings` (`0`, `4.30s`), `cargo test -p nexus-editor -p nexus-api` (`21/21` passed, `0`).
- `flutter analyze` (`No issues found!`, `3.6s`), `flutter test` (`29/29` passed, `12s`), `flutter build web --release` (`Built build\web`, `40.7s`, Wasm dry run OK).
#### Validated
- **`S6-P6.1-01`** marked `VALIDATED` and **Phase `P6.1` (`1/1`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-editor -p nexus-api` `21/21`, `flutter analyze` 0, `flutter test` `29/29`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 6 / `S6-P6.2-01` (2026-12-22)
#### Added
- `crates/nexus-api/src/slice3.rs` & `lib.rs` (zero new deps, `unsafe_code = "forbid"`):
  - Added `TextMetaDto`, `TabularPreviewDto`, `EngineSession::inspect_text_session()`, `set_markdown_frontmatter()`, `inspect_tabular_session()` (row cap `1..=500` + formula-injection risk cell coordinates), and `update_tabular_cell()` (zero numeric coercion, undo/redo/recovery compatible).
- `crates/nexus-api/tests/engine_editors_roundtrip.rs`: End-to-end `EngineSession` golden round-trip suite verifying UTF-8 BOM, CRLF/LF, trailing newline, NFC/NFD preservation, Markdown frontmatter undo/redo, quoted multiline CSV with embedded quotes/leading zeros/formula neutralization, TSV tab delimiter preservation, and `EC-08` binary-spoof rejection at `open_edit_session`.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S6-P6.2-01` → `IMPLEMENTED`, awaiting sign-off).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-editor -p nexus-api --all-targets -- -D warnings` (`0`, `0.93s`), `cargo test -p nexus-editor -p nexus-api` (`22/22` passed, `0`).
#### Validated
- **`S6-P6.2-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-editor -p nexus-api` `22/22`).


### Recovery Roadmap v2 — Stage 6 / `S6-P6.2-02` (2026-12-22)
#### Added
- `crates/nexus-editor/src/stored_office.rs` & `lib.rs` (zero new deps, `unsafe_code = "forbid"`, zero AGPL/GPL):
  - `StoredOfficeEditor` (`docx()`, `odt()`, `xlsx()`) for **uncompressed (method-0)** OOXML/ODF XML parts with full `EC-09` central-directory validation, macro/script rejection (`vbaProject.bin`, `.js`, `macros/`), XML DTD/ENTITY rejection (XXE-safe), XML-escaped replacements, IEEE 802.3 CRC-32 checksum rebuilding (`crc32_ieee`), and honest `ModelUnavailable` refusal for `DEFLATE`-compressed entries.
  - `format_support_registry()` keeps `pdf`, `docx`, `odt`, and `xlsx` honestly at `EditingTier::ReadOnly` until general DEFLATE/PDFium backends are approved.
- `crates/nexus-editor/tests/stored_office_integration.rs`: Verified stored `.docx`/`.odt`/`.xlsx` round-trips (re-extracted via `StoredOfficeExtractor`), XML escaping, IEEE CRC-32 test vector (`0xCBF4_3926`), VBA macro block, XXE block, zip-slip block, `DEFLATE` honest refusal, and PDF `ReadOnly` honesty.
- `crates/nexus-api/src/slice3.rs` & `lib.rs`: Added `FormatFidelityDto` and `EngineSession::format_fidelity_report()` surfacing current tier, target tier, licensing, and safety notes.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S6-P6.2-02` → `IMPLEMENTED`, awaiting sign-off to close Phase `P6.2`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-editor -p nexus-documents -p nexus-api --all-targets -- -D warnings` (`0`, `4.04s`), `cargo test -p nexus-editor -p nexus-documents -p nexus-api` (`34/34` passed, `0`).
#### Validated
- **`S6-P6.2-02`** marked `VALIDATED` and **Phase `P6.2` (`2/2`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-editor -p nexus-documents -p nexus-api` `34/34`).


### Recovery Roadmap v2 — Stage 6 / `S6-P6.3-01` (2026-12-22)
#### Added
- `crates/nexus-editor/src/wav_pcm.rs`, `lib.rs` & `tests/wav_pcm_integration.rs` (zero new deps, `unsafe_code = "forbid"`, `NFR-LIC-01` clean):
  - Pure-safe uncompressed PCM16 RIFF/WAV parser, non-destructive recipe runner (`trim_ms`, `fade_in_frames`, `fade_out_frames`, `normalize_peak`), and encoder enforcing `MAX_WAV_BYTES = 64 MiB`, NaN/clip guards, and honest `ModelUnavailable` for non-PCM16/compressed WAV.
  - Verified `validate_video_edit_plan` blocks `libx264`/`libx265`/`libfdk_aac` (`PermissionDenied`) while allowing `vp9`/`av1`/`opus`/`copy`.
- `crates/nexus-api/src/slice3.rs`, `lib.rs` & `tests/engine_editors_roundtrip.rs`:
  - Added `VideoRecipeCheckDto`, `WavExportRequestDto`, `EngineSession::validate_video_edit_recipe()` (reports `encoder_available: false` honestly pending `ENV-05`), and `EngineSession::export_wav_edit_non_destructive()` (refuses in-place overwrite, preserves source WAV byte-for-byte, refuses clobbering existing targets, logs `export_wav_edit` to `audit_log`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S6-P6.3-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P6.3`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-editor -p nexus-api --all-targets -- -D warnings` (`0`, `10.44s`), `cargo test -p nexus-editor -p nexus-api` (`28/28` passed, `0`).
#### Validated
- **`S6-P6.3-01`** marked `VALIDATED` and **Phase `P6.3` (`1/1`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-editor -p nexus-api` `28/28`).


### Recovery Roadmap v2 — Stage 6 / `S6-P6.4-01` (2026-12-22)
#### Added / Changed
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart` & `core/bridge/bridge_bootstrap_io.dart`: Added `FormatFidelityDto`, `RecoveryDraftDto`, `RecoveryResultDto`, `getFormatFidelityReport`, `listRecoveryDrafts`, `recoverEditSession`, and `discardRecoveryDraft` (honest `modelUnavailable` pending FRB refresh `DEBT-007`).
- `apps/nexus_app/lib/features/views/connected_views.dart` & `nexus_view_body.dart`:
  - Added optional `onOpenInEditor(rootId, relPath)` callback and Inspector **Open in Editor** button in `NexusBrowseView`, wired cleanly through stateful `NexusViewBody` into `NexusEditorsView` with pre-filled `Root ID` and selection hint banner.
  - Upgraded `NexusEditorsView` with responsive split pane (`>= 900 dp` right panel, `< 900 dp` **Fidelity & Recovery** bottom sheet) displaying **Crash Recovery Drafts** (Refresh / Recover w/ external-drift conflict warning / Discard) and **Format Fidelity & Limitations**.
- `apps/nexus_app/test/connected_views_test.dart`: Added wide split-pane + recovery/discard + Browse handoff test and compact `400dp` bottom-sheet test (`theme: NexusTheme.light()`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S6-P6.4-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P6.4` & **Stage 6**).
#### Verification
- `flutter analyze` (`No issues found!`, `2.6s`), `flutter test` (`31/31` passed, `13s`), `flutter build web --release` (`Built build\web`, `41.4s`, Wasm dry run OK).
#### Validated
- **`S6-P6.4-01`** marked `VALIDATED`; **Phase `P6.4` (`1/1`)** and **Stage 6 (`Editing`) closed** with explicit user approval (`flutter analyze` 0, `flutter test` `31/31`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 7 / `S7-P7.1-01` (2026-12-22)
#### Added / Changed
- `crates/nexus-storage/src/collections.rs`, `crates/nexus-api/src/slice2.rs` & `tests/engine_slice2.rs`: Added `list_collections()` and audited `delete_collection()` (zero file mutations, zero new deps).
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart` & `core/bridge/bridge_bootstrap_io.dart`: Added `CollectionDto`, `DuplicateGroupDto`, `AuditDto`, `listCollections`, `createCollection`, `deleteCollection`, `listTagsForFile`, `attachTag`, `detachTag`, `findDuplicates`, and `listAuditLog` (honest `modelUnavailable` pending FRB refresh `DEBT-007`).
- `apps/nexus_app/lib/features/views/collections_view.dart`, `nexus_view_body.dart` & `test/collections_view_test.dart`: Added honest `NexusCollectionsView` wired to `NexusDestination.collections` (tabs: `Collections` manual/smart CRUD, `Tags` load/attach/detach, `Duplicates` read-only review, `History` audit log) + widget tests.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S7-P7.1-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P7.1`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-storage -p nexus-api --all-targets -- -D warnings` (`0`, `5.77s`), `cargo test -p nexus-storage -p nexus-api` (`14/14` passed, `0`).
- `flutter analyze` (`No issues found!`, `3.2s`), `flutter test` (`33/33` passed, `15s`), `flutter build web --release` (`Built build\web`, `41.8s`, Wasm dry run OK).
#### Validated
- **`S7-P7.1-01`** marked `VALIDATED` and **Phase `P7.1` (`1/1`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-storage -p nexus-api` `14/14`, `flutter analyze` 0, `flutter test` `33/33`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 7 / `S7-P7.2-01` (2026-12-22)
#### Added / Changed
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`: Added `RootUsageDto`, `ExtensionUsageDto`, and `byRoot`/`byExtension` fields on `StorageSummaryDto` (defaulting `const []`).
- `apps/nexus_app/lib/features/views/connected_views.dart`: Upgraded `NexusStorageView` with proportional `LinearProgressIndicator` breakdown bars (**Usage by Storage Root** & **Usage by Extension**, top 10), cleanup category `FilterChip`s (`all`, `duplicate_copy`, `large_file`, `stale_file`, `missing_entry`), zero-byte safe ratio clamping, and a read-only **Cold-Storage & Archive Policy** card.
- `apps/nexus_app/test/bridge_codec_test.dart` & `test/connected_views_test.dart`: Added JSON decoding assertions for `by_root`/`by_extension` and widget test assertions for breakdown bars and cleanup filter chips.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S7-P7.2-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P7.2`).
#### Verification
- `flutter analyze` (`No issues found!`, `3.2s`), `flutter test` (`33/33` passed, `21s`), `flutter build web --release` (`Built build\web`, `44.9s`, Wasm dry run OK).
#### Validated
- **`S7-P7.2-01`** marked `VALIDATED` and **Phase `P7.2` (`1/1`) closed** with explicit user approval (`flutter analyze` 0, `flutter test` `33/33`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 7 / `S7-P7.3-01` (2026-12-22)
#### Added / Changed
- `crates/nexus-api/src/slice3.rs`, `lib.rs` & `tests/engine_slice3.rs` (zero new deps, `unsafe_code = "forbid"`):
  - Added `WorkflowActionInfoDto`, `WorkflowPreviewDto`, `EngineSession::list_allowlisted_workflow_actions()` (`attach_rule_tag`, `request_cleanup_review`, `queue_sync_upload` — arbitrary shell/JS/macro exec unrepresentable), and `preview_workflow_tag_rule()` (`dry_run = true`, `requires_approval = true`, `EC-16` untrusted-content firewall, audited outcomes).
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart` & `core/bridge/bridge_bootstrap_io.dart`: Added `WorkflowActionInfoDto`, `WorkflowPreviewDto`, `listAllowlistedWorkflowActions`, and `previewWorkflowTagRule` (honest `modelUnavailable` pending FRB refresh `DEBT-007`).
- `apps/nexus_app/lib/features/views/automation_views.dart`, `nexus_view_body.dart` & `test/automation_views_test.dart`: Added honest `NexusWorkflowsView` (allowlist cards, `EC-16` firewall pills, dry-run preview form w/ untrusted simulation chip) and `NexusActivityView` (live `audit_log` timeline w/ error retry & blocked indicator) + widget tests.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S7-P7.3-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P7.3` & **Stage 7**).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-workflows -p nexus-api --all-targets -- -D warnings` (`0`, `5.89s`), `cargo test -p nexus-workflows -p nexus-api` (`10/10` passed, `0`).
- `flutter analyze` (`No issues found!`, `8.2s`), `flutter test` (`36/36` passed, `25s`), `flutter build web --release` (`Built build\web`, `45.9s`, Wasm dry run OK).
#### Validated
- **`S7-P7.3-01`** marked `VALIDATED`; **Phase `P7.3` (`1/1`)** and **Stage 7 (`Organization and Automation`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-workflows -p nexus-api` `10/10`, `flutter analyze` 0, `flutter test` `36/36`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 8 / `S8-P8.1-01` (2026-12-22)
#### Added
- `crates/nexus-crypto/src/vault.rs`, `lib.rs` & `tests/vault_integration.rs` (zero new deps, `unsafe_code = "forbid"`):
  - `VaultEnvelope` (`Argon2id` + `XChaCha20-Poly1305` + `ZeroizeOnDrop` `KeyBytes`) binding `(key_id, version)` in AEAD AAD with `KeyLifecycleState::{Active, Rotated, Revoked}`, rotation re-wrap preserving DEK bytes, and immediate revocation denying future unwraps.
  - Platform-neutral `OsKeystore` trait + honest `UnavailableKeystore` returning `ModelUnavailable` (never faking keychain persistence).
  - `best_effort_wipe_file(path)` zero-overwriting + `sync_all` + unlink (honestly documenting SSD/COW wear-leveling caveat).
- `crates/nexus-api/src/slice3.rs`, `lib.rs` & `tests/engine_slice3.rs`: Added `SecurityPostureDto` and `EngineSession::security_posture()` reporting exact runtime status (`sqlite_at_rest_encrypted: false` `DEBT-017`, `os_keystore_available: false`, active `consent_grants`, `offline_first_enforced: true`, `untrusted_firewall_active: true`, `e2e_sync_configured: false` `DEBT-020`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S8-P8.1-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P8.1`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-crypto -p nexus-api --all-targets -- -D warnings` (`0`, `7.37s`), `cargo test -p nexus-crypto -p nexus-api` (`14/14` passed, `0`).
#### Validated
- **`S8-P8.1-01`** marked `VALIDATED` and **Phase `P8.1` (`1/1`) closed** with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-crypto -p nexus-api` `14/14`).


### Recovery Roadmap v2 — Stage 8 / `S8-P8.2-01` (2026-12-22)
#### Added
- `crates/nexus-sync/src/disk_relay.rs`, `lib.rs` & `tests/disk_relay_integration.rs` (zero new deps, `unsafe_code = "forbid"`):
  - `DiskRelay` implementing `SyncTransport` over local disk with atomic temp/`sync_all`/rename writes, storing strictly opaque `NXE1`-encrypted chunks (`.nxe1`) and signed `NXM1` manifests (`.nxm1`).
  - Strict ASCII ID validation rejecting `../` traversal, unauthenticated/short chunks, and non-`NXE1` payloads.
  - Verified cross-reopen pull, zero plaintext leakage across all relay files, tampered ciphertext rejection, revoked device rejection, and explicit non-CRDT binary conflict copies (`SyncAction::ConflictCopy`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S8-P8.2-01` → `IMPLEMENTED`, awaiting sign-off; WAN TLS/QUIC relay server remains honestly tracked under `DEBT-020`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-sync -p nexus-crypto --all-targets -- -D warnings` (`0`, `0.55s`), `cargo test -p nexus-sync -p nexus-crypto` (`11/11` passed, `0`).
#### Validated
- **`S8-P8.2-01`** marked `VALIDATED` with explicit user approval (`cargo fmt --check`, `clippy -D warnings`, `cargo test -p nexus-sync -p nexus-crypto` `11/11`).


### Recovery Roadmap v2 — Stage 8 / `S8-P8.2-02` (2026-12-22)
#### Added / Changed
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`, `nexus_repository.dart` & `core/bridge/bridge_bootstrap_io.dart`: Added `SecurityPostureDto`, `ConsentGrantDto`, `getSecurityPosture`, `listConsentGrants`, and `revokeConsent` (honest `modelUnavailable` pending FRB refresh `DEBT-007`).
- `apps/nexus_app/lib/features/views/connected_views.dart` & `test/connected_views_test.dart`: Upgraded `NexusSyncView` with the honest **Security & Privacy Posture** card (`DEBT-017`, OS keystore availability, offline-first, `EC-16`), **Cloud Consent Grants (Default OFF)** list with immediate **Revoke** action, and **Conflict Policy & Relay Scope** card (`DEBT-020`) + widget test.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S8-P8.2-02` → `IMPLEMENTED`, awaiting sign-off to close Phase `P8.2` & **Stage 8**).
#### Verification
- `flutter analyze` (`No issues found!`, `5.0s`), `flutter test` (`37/37` passed, `28s`), `flutter build web --release` (`Built build\web`, `44.4s`, Wasm dry run OK).
#### Validated
- **`S8-P8.2-02`** marked `VALIDATED`; **Phase `P8.2` (`2/2`)** and **Stage 8 (`Security, Privacy and Sync`) closed** with explicit user approval (`flutter analyze` 0, `flutter test` `37/37`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 9 / `S9-P9.1-01` (2026-12-22)
#### Added / Fixed
- `apps/nexus_app/macos/Runner/Release.entitlements` & `DebugProfile.entitlements`: Added `com.apple.security.files.user-selected.read-write = true` so sandboxed macOS builds can grant user-selected storage root access (no default `network.client` entitlement added in Release).
- `docs/platform/DESKTOP_VALIDATION_S9.md`: Recorded honest local toolchain (`flutter doctor -v`: Windows 11, Flutter `3.38.4`, `ENV-02` & `ENV-03` missing) and per-OS desktop build/permission/signing/daemon matrix (no unrun Linux/macOS builds claimed).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S9-P9.1-01` → `IMPLEMENTED`, awaiting sign-off).
#### Validated
- **`S9-P9.1-01`** marked `VALIDATED` with explicit user approval (macOS `user-selected.read-write` entitlement fix validated + `DESKTOP_VALIDATION_S9.md`).


### Recovery Roadmap v2 — Stage 9 / `S9-P9.1-02` (2026-12-22)
#### Added / Fixed
- `apps/nexus_app/android/app/src/main/AndroidManifest.xml`: Added `android:allowBackup="false"` and `android:fullBackupContent="false"` to prevent silent OS cloud/ADB backup of local SQLite DBs, indexes, and recovery drafts (`INTERNET` remains absent from `main/` manifest).
- `apps/nexus_app/web/index.html`: Added `<meta name="referrer" content="no-referrer">` and `<meta name="theme-color" content="#0B6E7D">` (aligned with `manifest.json`); verified all 4 PWA icon PNGs and `favicon.png` exist on disk.
- `docs/platform/MOBILE_WEB_VALIDATION_S9.md`: Recorded honest Android/iOS/Web/PWA audit matrix, deployment CSP/COOP/COEP header recommendations, and remaining gaps (no unrun APK/IPA claims).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S9-P9.1-02` → `IMPLEMENTED`, awaiting sign-off to close Phase `P9.1`).
#### Verification
- XML/JSON checks: `ANDROID_ALLOW_BACKUP=false`, `ANDROID_FULL_BACKUP=false`, `IOS_PLIST_OK=True`, `WEB_MANIFEST_OK=True` (`0`).
- `flutter build web --release` → `Built build\web` (`39.1s`, Wasm dry run OK, `0`).
#### Validated
- **`S9-P9.1-02`** marked `VALIDATED` and **Phase `P9.1` (`2/2`) closed** with explicit user approval (Android `allowBackup="false"`/`fullBackupContent="false"`, Web `no-referrer`/`theme-color`, `MOBILE_WEB_VALIDATION_S9.md`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 9 / `S9-P9.2-01` (2026-12-22)
#### Added / Fixed
- `apps/nexus_app/lib/features/views/modality_views.dart`: Added `NexusModalityKind` (`documents`, `images`, `videos`, `audio`) and `NexusModalityView` wired to `searchFilesPage` with extension `ChoiceChip`s, text filter, wrapping pagination bar (fixing a 20px `400dp` overflow caught by test), `Edit` handoff for editable text formats, honest backend limitation notes, and unlinked/empty/error-retry states.
- `apps/nexus_app/lib/features/views/nexus_view_body.dart`: Exhaustively switched all **16/16** `NexusDestination` variants; removed `_buildPlannedView` fallback and unused `nexus_empty_state.dart` import.
- `apps/nexus_app/test/modality_views_test.dart`: Verified unlinked states for all 4 modality views, Documents error retry / chip switching / editor handoff, and Images/Videos/Audio responsive rendering at `800×1024` and `400×800`.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S9-P9.2-01` → `IMPLEMENTED`, awaiting sign-off).
#### Verification
- `flutter analyze` (`No issues found!`, `2.6s`), `flutter test` (`40/40` passed, `16s`), `flutter build web --release` (`Built build\web`, `40.6s`, Wasm dry run OK).
#### Validated
- **`S9-P9.2-01`** marked `VALIDATED` with explicit user approval (**16/16** views live-wired, `flutter analyze` 0, `flutter test` `40/40`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 9 / `S9-P9.2-02` (2026-12-22)
#### Added
- `apps/nexus_app/lib/features/views/nexus_view_body.dart`: Added dismissible **Quick Start — Privacy-First Workflow** onboarding card on `Home` with links to `Browse` and `Privacy & Settings` plus `Ctrl/Cmd+K` tip.
- `apps/nexus_app/test/ux_matrix_test.dart`: Added Home onboarding visibility/dismiss test and Light/Dark + RTL + 200% text-scale overflow matrix across 11 core views.
- `docs/platform/UX_A11Y_VALIDATION_S9.md`: Recorded UX/a11y/RTL/theme coverage and honest remaining gaps (ARB localization extraction, OS drag-and-drop plugin, manual screen-reader pass).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S9-P9.2-02` → `IMPLEMENTED`, awaiting sign-off to close Phase `P9.2` & **Stage 9**).
#### Verification
- `flutter analyze` (`No issues found!`, `3.1s`), `flutter test` (`42/42` passed, `22s`), `flutter build web --release` (`Built build\web`, `40.7s`, Wasm dry run OK).
#### Validated
- **`S9-P9.2-02`** marked `VALIDATED`; **Phase `P9.2` (`2/2`)** and **Stage 9 (`Cross-Platform and UX`) closed** with explicit user approval (`flutter analyze` 0, `flutter test` `42/42`, `flutter build web --release` exit `0`).


### Recovery Roadmap v2 — Stage 10 / `S10-P10.1-01` (2026-12-22)
#### Added / Verified
- Executed full 21-crate Rust workspace gate (`cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` → **`126/126` passed across `78` harnesses**, `0` failed, `0` warnings).
- Executed fresh `--release` benchmarks (`search_bench`: `80,650.5 docs/s`, `bm25 p95=0.767 ms`, `fuzzy p95=0.118 ms`, `search_page p95=2.331 ms`; `vector_bench`: `351,992.5 vecs/s`, `search p95=2.276 ms`, `recall@10=0.9750`).
- Authored `docs/benchmarks/STAGE10_PERF_REPORT.md` honestly separating measured host results from unmeasured/provisional budgets (`ENV-02`/`ENV-05`/`DEBT-007`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S10-P10.1-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P10.1`).
#### Validated
- **`S10-P10.1-01`** marked `VALIDATED` and **Phase `P10.1` (`1/1`) closed** with explicit user approval (`126/126` Rust workspace tests across `78` harnesses, fresh `--release` `search_bench`/`vector_bench`, `STAGE10_PERF_REPORT.md`).


### Recovery Roadmap v2 — Stage 10 / `S10-P10.2-01` (2026-12-22)
#### Added / Verified
- Fresh `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`, exit `0`), `cargo audit` (`0` vulnerabilities across `278` deps vs `1,683` advisories), and `0` `unsafe` hits across all 20 core crates.
- Added `crates/nexus-api/tests/malformed_inputs_stress.rs` testing `365` malformed/random/magic-prefixed payloads across `10` pure-safe parsers (`0` panics, `0.00s`).
- Authored `docs/security/STAGE10_AUDIT_AND_STRESS_REPORT.md` documenting results and honest open security debt (`DEBT-017`, `DEBT-020`, `SEC-003`, nightly `cargo-fuzz` not run on Windows host).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S10-P10.2-01` → `IMPLEMENTED`, awaiting sign-off).
#### Validated
- **`S10-P10.2-01`** marked `VALIDATED` with explicit user approval (`cargo deny`/`audit` exit `0`, `0` CVEs, `0` core `unsafe`, `malformed_inputs_stress.rs` `365 × 10` green).


### Recovery Roadmap v2 — Stage 10 / `S10-P10.2-02` (2026-12-22)
#### Added / Verified
- `crates/nexus-api/tests/security_attack_suite.rs`: Cross-module adversarial security suite (`4/4` passed, `0.15s`) verifying:
  - Non-loopback SSRF & unauthorized egress blocking (`LoopbackEndpoint`) and persistent default-OFF `consent_grants` across disk reopen.
  - Prompt-injection XML delimiter escaping & warning detection (`build_grounded_request` / `RagSourceChunk`) and `EC-16` untrusted workflow trigger blocking (`preview_workflow_tag_rule`).
  - Path traversal, absolute paths, Windows ADS (`:`), NUL bytes, archive zip-slip, VBA macro (`word/vbaProject.bin`), XXE (`<!DOCTYPE ... ENTITY>`), and banned GPL/nonfree codec (`NFR-LIC-01`) rejection.
  - Sync disabled-consent & revoked-device immediate rejection on `DiskRelay`.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S10-P10.2-02` → `IMPLEMENTED`, awaiting sign-off to close Phase `P10.2`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-api --all-targets -- -D warnings` (`0`, `0.72s`), `cargo test -p nexus-api --test security_attack_suite` (`4/4` passed, `4.35s` build + `0.15s` run).
#### Validated
- **`S10-P10.2-02`** marked `VALIDATED` and **Phase `P10.2` (`2/2`) closed** with explicit user approval (`security_attack_suite.rs` `4/4` passed, `0` warnings).


### Recovery Roadmap v2 — Stage 10 / `S10-P10.3-01` (2026-12-22)
#### Added / Verified
- `crates/nexus-api/tests/e2e_acceptance.rs`: Consolidated E2E acceptance test (`1/1` passed, `0.16s`) exercising real disk SQLite + Tantivy + temp files across `storage → index → browse → search → preview → edit/undo/redo/NXRS-autosave/recover/EC-11-conflict-copy → duplicates/smart-collection/KG/approval-gated-tag-plan → storage summary/cleanup → EC-16 workflow dry-run → security/sync posture → audit log`.
- `docs/STAGE10_ACCEPTANCE_REPORT.md`: Consolidated Stage 10 report pairing verified evidence with honest open blockers (`DEBT-007`, `DEBT-017`, `DEBT-020`, `ENV-02/03/04/05`, `BUG-003`, `SEC-003`).
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S10-P10.3-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P10.3` & **Stage 10**).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-api --all-targets -- -D warnings` (`0`, `0.85s`), `cargo test -p nexus-api --test e2e_acceptance` (`1/1` passed, `2.94s` build + `0.16s` run).
#### Validated
- **`S10-P10.3-01`** marked `VALIDATED`; **Phase `P10.3` (`1/1`)** and **Stage 10 (`Quality and Acceptance`) closed** with explicit user approval (`e2e_acceptance.rs` `1/1` passed, `STAGE10_ACCEPTANCE_REPORT.md`).


### Recovery Roadmap v2 — Stage 11 / `S11-P11.1-01` (2026-12-22)
#### Added / Verified
- `docs/release/S11_DISTRIBUTION_AUDIT.md`: Audited `release.yml`, `build-matrix.yml`, `windows/installer/nexus.iss`, `Cargo.toml`, `apps/nexus_app/pubspec.yaml`, `LICENSE`, and all 21 workspace crates (`0` version/license mismatches; Apache-2.0; `0.1.0` / `0.1.0+1`).
- Verified local `apps/nexus_app/build/web` (`9` top-level files) SHA-256 hashes for `index.html` and `main.dart.js`.
- Documented concrete pre-GA findings honestly: `release.yml` double-archiving Linux/macOS/iOS bundles, hardcoded `"0.1.0"` in `build-matrix.yml`, `xargs` whitespace safety, Inno Setup `LicenseFile`/`UninstallDisplayIcon`, `SEC-003` tag-pinned actions, `ENV-04` live CI check, and `DEBT-007` native bridge linkage.
- No Git tag created, no release published, and no artifact claimed signed or notarized.
- Updated `ROADMAP.md`, `TODO.md`, `docs/PROJECT_STATUS.md`, and `docs/TEST_EVIDENCE.md` (`S11-P11.1-01` → `IMPLEMENTED`, awaiting sign-off to close Phase `P11.1`).
#### Validated
- **`S11-P11.1-01`** marked `VALIDATED` and **Phase `P11.1` (`1/1`) closed** with explicit user approval (`S11_DISTRIBUTION_AUDIT.md`, `21/21` crate parity verified, `build/web` SHA-256 recorded; unsigned CI, no tagging/publishing).


### Recovery Roadmap v2 — Stage 11 / `S11-P11.2-01` (2026-12-22)
#### Added / Synced
- `docs/release/S11_RELEASE_READINESS.md`: Final honest Go/No-Go report (**`NO-GO` for GA production release**; conditional internal/alpha preview only; explicit pre-GA checklist and release-gate reminder).
- Synced `README.md` status callout and all 6 master registers (`PROJECT_STATUS.md`, `GAP_ANALYSIS.md`, `KNOWN_LIMITATIONS.md`, `REQUIREMENT_TRACEABILITY.md`, `IMPLEMENTATION_REGISTER.md`, `TEST_EVIDENCE.md`) with freshly measured stats (`110` commits, `130` `.rs` / `29,805` LOC, `24` Dart `lib/` / `10,368` LOC, `11` Dart `test/` / `2,475` LOC) while preserving historical Stage 0 records verbatim.
- Updated `ROADMAP.md` and `TODO.md` (`S11-P11.2-01` → `IMPLEMENTED`, awaiting final sign-off to close **Stage 11**).
- **No Git tag created, no GitHub Release published, and no code signing performed.**
#### Validated
- **`S11-P11.2-01`** marked `VALIDATED`; **Phase `P11.2` (`1/1`)** and **Stage 11 (`Production Release` readiness gate)** closed with explicit user approval. **Master Recovery Roadmap v2 (Stages 0–11) closed** with honest **NO-GO for GA** verdict; **NO tag created and NO GitHub Release published**.


### Pre-GA Hardening Wave — `GA-01` (`DEBT-007` Codegen & Bridge Surface) (2026-12-22)
#### Added / Fixed
- `crates/nexus-frb-glue/src/api.rs`: Added panic-contained JSON-over-FRB wrappers for all remaining `EngineSession` endpoints (`rename_file_json`, `copy_file_json`, `move_file_json`, `search_files_page_json`, `ask_rag_honest`, `kg_related_files_json`, `recommend_related_files_json`, `plan_tag_organization_json`, `approve_tag_suggestion`, `reject_tag_suggestion`, `save_edit_conflict_copy`, `close_edit_session`, `format_fidelity_report_json`, `list_recovery_drafts_json`, `recover_edit_session_json`, `discard_recovery_draft`, `list_collections_json`, `create_collection_json`, `delete_collection`, `list_tags_for_file_json`, `attach_tag`, `detach_tag`, `list_allowlisted_workflow_actions_json`, `preview_workflow_tag_rule_json`, `security_posture_json`, `list_consent_grants_json`, `revoke_consent`).
- Regenerated `flutter_rust_bridge` `2.13.0` bindings (`crates/nexus-frb-glue/src/frb_generated.rs`, `apps/nexus_app/lib/core/bridge/frb_generated/{api,frb_generated,frb_generated.io}.dart`) with clang `stdbool.h` include path (`C:\Program Files\LLVM\lib\clang\23\include`).
- `apps/nexus_app/lib/core/contracts/nexus_service_dtos.dart`: Added `CollectionDto.toJson()` and `fromJson()` on `DuplicateGroupDto`, `AuditDto`, `WorkflowActionInfoDto`, `WorkflowPreviewDto`, `SecurityPostureDto`, and `ConsentGrantDto`.
- `apps/nexus_app/lib/core/bridge/rust_bridge_json_codec.dart` & `bridge_bootstrap_io.dart`: Replaced **all** `DEBT-007` `modelUnavailable` stubs (`DEBT_007_REMAINING=0`) with live `frb.*` calls.
- Added round-trip unit tests in `crates/nexus-frb-glue/src/lib.rs` and `apps/nexus_app/test/bridge_codec_test.dart`.
- **Remaining:** `crates/nexus-frb-glue/Cargo.toml` stays `crate-type = ["rlib"]`; MSVC `cdylib` export linking awaits `ENV-02` / CI runner.
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-frb-glue --all-targets -- -D warnings` (`0`), `cargo test -p nexus-frb-glue` (`2/2` passed, `0.20s`).
- `flutter analyze` (`No issues found!`, `3.0s`), `flutter test` (`43/43` passed), `flutter build web --release` (`√ Built build\web`, `44.1s`, Wasm dry run OK).


### Pre-GA Hardening Wave — `GA-02` (Release Workflow & Installer Polish) (2026-12-22)
#### Fixed
- `.github/workflows/release.yml`: Copied pre-archived Linux `.tar.gz`, macOS/iOS `.zip`, Android `.apk`, and Windows `*-setup` `.exe` artifacts directly without double-zipping (raw folder payloads Windows portable and Web remain zipped cleanly).
- `.github/workflows/build-matrix.yml`: Derived `APP_VERSION` dynamically from `Cargo.toml` (replacing hardcoded `"0.1.0"` in `metadata.json` and `/DMyAppVersion=`) and hardened `SHA256SUMS.txt` generation with `find ... -print0 | sort -z | xargs -0 sha256sum`.
- `apps/nexus_app/windows/installer/nexus.iss`: Added `LicenseFile=..\..\..\..\LICENSE` (verified `I:\nexus\LICENSE`) and `UninstallDisplayIcon={app}\nexus_app.exe`.
- No signing secrets configured, no tag created, no release published; live Actions run awaits `ENV-04`.


### Pre-GA Hardening Wave — `GA-03` (Encrypted `NXBK` Snapshots & `ADR-006`) (2026-12-22)
#### Added
- `crates/nexus-crypto/src/snapshot.rs`: Pure-Rust `NXBK` v1 encrypted snapshot backup/restore (`seal_snapshot` / `open_snapshot`) reusing `Argon2id` + `XChaCha20-Poly1305` (`NXE1`) + `ZeroizeOnDrop` with raw header bound directly into AEAD AAD (prevents KDF downgrade/tampering), `64 MiB` cap, and zero new dependencies.
- `crates/nexus-crypto/tests/snapshot_integration.rs`: Verified round-trip, unique salts/nonces, wrong passphrase, ciphertext bit-flip, KDF header tamper, bad magic/version, truncation, empty passphrase, and oversized payload guards (`2/2` passed).
- `docs/adr/ADR-006-SQLITE-AT-REST-ENCRYPTION.md`: Documented phased encryption strategy (`Option A` implemented now; `Option B` live SQLite page encryption / `DEBT-017` remains honestly open).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-crypto --all-targets -- -D warnings` (`0`), `cargo test -p nexus-crypto` (`8/8` passed across `4` harnesses).


### Pre-GA Hardening Wave — `GA-04` (`EngineSession` Encrypted Snapshot Export & Verify) (2026-12-22)
#### Added
- `crates/nexus-api/src/slice3.rs`: Added `export_encrypted_metadata_snapshot` (exports `roots`, `collections`, `consent_grants`, and recent `audit_log` into an `NXBK` v1 encrypted snapshot using `atomic_write_if_unchanged`, refuses overwrite, never logs passphrases) and `verify_encrypted_metadata_snapshot` (size-bounded read, AEAD auth + JSON format check, read-only against live DB).
- `crates/nexus-api/tests/encrypted_snapshot_api.rs`: Verified round-trip, zero passphrase leakage in ciphertext/audit log, overwrite refusal (`Conflict`), and wrong-passphrase denial (`PermissionDenied`).
- Updated `docs/TEST_EVIDENCE.md` (`TEST-RS-SNAP-GA04`). Live SQLite page encryption (`DEBT-017`) remains honestly open per `ADR-006`.
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-api --all-targets -- -D warnings` (`0`), `cargo test -p nexus-api --test encrypted_snapshot_api` (`1/1` passed, `0.66s`).


### Pre-GA Hardening Wave — `GA-05` (Pure-Rust DEFLATE Office Support via `flate2`) (2026-12-22)
#### Added / Fixed
- Added approved pure-Rust `flate2 = { version = "1", default-features = false, features = ["rust_backend"] }` (`flate2 v1.1.11` + `simd-adler32 v0.3.10`, reusing existing `miniz_oxide v0.9.1`, MIT/Apache-2.0, zero C deps, zero `unsafe` in core crates) to workspace `Cargo.toml`, `crates/nexus-documents/Cargo.toml`, and `crates/nexus-editor/Cargo.toml`.
- `crates/nexus-documents/src/adapters.rs`: Added bounded DEFLATE (method-8) inflation (`take(limits.max_entry_bytes + 1)`) returning `ResourceLimit` on zip-bomb overflow, `CorruptData` on malformed streams, and honest `ModelUnavailable` only on unsupported compression methods (`!= 0 && != 8`).
- `crates/nexus-editor/src/stored_office.rs`: Added DEFLATE (method-8) inflate/re-deflate round-trip editing preserving untouched sibling entries (original method, CRC-32, compressed/uncompressed sizes) and computing IEEE CRC-32 over uncompressed edited XML; added `build_deflated_zip_from_parts` test helper.
- Updated `crates/nexus-documents/tests/adapters_integration.rs` and `crates/nexus-editor/tests/stored_office_integration.rs` to test real DEFLATE extraction/editing, corrupt DEFLATE handling, and unsupported method-12 refusal.
- Updated `docs/TEST_EVIDENCE.md` (`TEST-RS-DEFLATE-GA05`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-documents -p nexus-editor --all-targets -- -D warnings` (`0`), `cargo test -p nexus-documents -p nexus-editor` (`30/30` passed across `11` harnesses), `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`, exit `0`).


### Pre-GA Hardening Wave — `GA-06` (Native MSVC `nexus_frb_glue.dll` & First Local Windows Release Build) (2026-12-22)
#### Added / Fixed
- Installed local Windows toolchains via `winget` (`ENV-02` resolved): Visual Studio Build Tools 2022 (`17.14.47`, C++ workload), GitHub CLI (`2.108.0`), Inno Setup 6 (`6.7.3`), Tesseract OCR (`5.4.0.20240606`), and Poppler (`26.09.0-0` / `pdftotext`).
- Built native MSVC `--release` **`nexus_frb_glue.dll`** (`9,924,096` bytes / `9.46 MB`, `3m50s`, `0` errors) via `cargo +stable-x86_64-pc-windows-msvc rustc --release -p nexus-frb-glue --lib --crate-type cdylib`; `dumpbin /EXPORTS` verified exported FRB `2.13.0` wire symbols (`frb_get_rust_content_hash`, `frb_init_frb_dart_api_dl`, `frb_pde_ffi_dispatcher_*`, `frbgen_nexus_app_wire__crate__api__*`).
- Ran first local `flutter build windows --release` (`82.2s`, `nexus_app.exe` `90,624` B, `data\app.so` `6,063,024` B, `flutter_windows.dll` `18,511,360` B, full Release VC++ CRT DLLs, zero `*D.dll` debug libs).
- Bundled `nexus_frb_glue.dll` beside `nexus_app.exe` and verified live process launch (`ALIVE=True`, `RAM_MB=94.4`, `LOADED_GLUE=nexus_frb_glue.dll`).
- Updated `.github/workflows/build-matrix.yml` to compile, bundle, and fail-fast verify `nexus_frb_glue.dll` on Windows Release builds.
- Note: `crates/nexus-frb-glue/Cargo.toml` intentionally retains `crate-type = ["rlib"]` for MinGW `cargo test` compatibility; MSVC `--crate-type cdylib` emits the DLL cleanly.
- Updated `docs/TEST_EVIDENCE.md` (`TEST-WIN-CDYLIB-GA06`). **`DEBT-007` and `ENV-02` resolved on Windows x64 Release.**
- **Cross-OS CI Fix (`nexus-filesystem/src/path_guard.rs`):** Removed `#[cfg(windows)]` gate on `raw.contains(':')` so Windows Alternate Data Stream / colon segments (`safe.txt:hidden_stream`) are rejected consistently on Linux/macOS CI too (`nexus-filesystem` `10/10`, `security_attack_suite` `4/4`, `clippy -D warnings` exit `0`).


### Local Installer & Live `ENV-05` Extraction Verification (2026-12-22)
#### Verified
- Built local unsigned Inno Setup installer via `ISCC.exe` (`6.7.3`): `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe` (`12.82 MB` / `13,446,131` bytes, `10.89s`, SHA-256 `8FD2F1B0D0A09CD9A0E44972F6546B1B9F2890CAECD61974190D268A634594F2`), bundling `nexus_app.exe`, `data\app.so`, `flutter_windows.dll`, `nexus_frb_glue.dll`, Release VC++ CRTs, and `LICENSE`.
- Added `C:\Program Files\Tesseract-OCR` to User `PATH` and verified live extraction on real temp files:
  - `pdftotext 26.09.0` → `[NEXUS PDF TEST 2026 ]`
  - `tesseract 5.4.0.20240606` → `[NEXUS OCR 2026]`
- Note: `GA-06` + cross-OS ADS colon fix was already committed and pushed as `d8f6d32` on `origin/main`.


### Live Runtime Bug Fix — Auto-Open Engine Session on Startup (2026-12-22)
#### Fixed
- `apps/nexus_app/lib/core/bridge/bridge_bootstrap_io.dart`: After `RustLib.init()`, resolved a private per-user app data directory (`%LOCALAPPDATA%\NEXUS` on Windows, `$XDG_DATA_HOME/nexus` or `$HOME/.local/share/nexus` on Linux, `$HOME/Library/Application Support/NEXUS` on macOS) and called `await frb.openEngine(dbPath: ..., searchDir: ...)` — fixing `"engine session is not open; call open_engine first"` across `Browse`, `Search`, `Documents`, and all other engine-backed views.
- `apps/nexus_app/lib/features/views/modality_views.dart`: Updated stale Documents note from `"pending flate2/PDFium"` to accurately reflect `GA-05` stored & DEFLATE Office XML editing.
#### Verification
- `flutter analyze` (`No issues found!`, `29.7s`), `flutter test` (`43/43` passed), `flutter build windows --release` (`37.8s`).
- Live `nexus_app.exe` launch verified: `ALIVE=True`, `DB_EXISTS=True` (`4,096` bytes at `%LOCALAPPDATA%\NEXUS\db\nexus.sqlite`), `TANTIVY_EXISTS=True`.
- Rebuilt local unsigned Inno Setup installer: `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe` (`12.83 MB`, SHA-256 `7657260021D9E57ADAB8AEB19B6F7A5B0D48684A89577721BBAD3AAAA97CECD4`).


### Live Usability Fix — Add Folder Root UI & Auto-Flush Tantivy Outbox (2026-12-22)
#### Fixed
- `apps/nexus_app/lib/features/views/connected_views.dart`: Added **Add Folder Root** action both on the empty **Browse** state (replacing `Refresh`-only) and as **Add root** in the toolbar, with one-click chips for real existing user folders (`Documents`, `Downloads`, `Desktop`, `Pictures`, `Music`, `Videos`), custom path/label fields, and automatic indexing on submit.
- `apps/nexus_app/lib/core/bridge/suggested_folders{,_io,_web}.dart`: Added Web-safe conditional folder discovery (zero new packages).
- `crates/nexus-frb-glue/src/api.rs`: Updated `index_root_json` to drain `sync_search_outbox(500)` immediately (bounded up to 200 batches) so **Search**, **Documents**, **Images**, **Videos**, and **Audio** populate right after indexing.
#### Verification
- `cargo +stable-x86_64-pc-windows-msvc rustc --release -p nexus-frb-glue --lib --crate-type cdylib` (`44.83s`, `0` errors) + `cargo test --release -p nexus-frb-glue` (`2/2` passed, `0.12s`).
- `flutter analyze` (`No issues found!`, `7.7s`), `flutter test` (`43/43` passed), `flutter build windows --release` (`136.5s`).
- Live `nexus_app.exe` launch verified: `ALIVE=True LOADED_GLUE=nexus_frb_glue.dll DB_EXISTS=True`.
- Rebuilt local unsigned Inno Setup installer: `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe` (`12.83 MB`, SHA-256 `063320A9036876766C60FB67A8AAB4EFCE571C9762BDB7965614061440A025FE`).


### Pre-GA Hardening Wave — `GA-07` (Indexed File Pickers, Auto KG Ingest & Office Fidelity Labels) (2026-12-22)
#### Added / Fixed
- `apps/nexus_app/lib/shared/widgets/indexed_file_picker.dart`: Shared dropdown picker populated from `searchFilesPage` (zero raw `File ID` typing), wired into **Knowledge Graph**, **Editors** (filtered to editable text/MD/CSV/TSV), and **Workflows**.
- `crates/nexus-frb-glue/src/api.rs`: Auto-ingested factual folder/format/tag metadata into the SQLite Knowledge Graph inside `index_root_json` (bounded at 500 files per index call).
- `crates/nexus-editor/src/formats.rs`: Promoted `docx`, `odt`, and `xlsx` to `EditingTier::StructuredEdit` with accurate `flate2` XML-patch notes (`pdf` remains `ReadOnly`), updated `document_editors_integration.rs` & `stored_office_integration.rs`, and rendered `structured_edit` chips as `(xml patch)` in `NexusEditorsView`.
- Updated `apps/nexus_app/test/connected_views_test.dart` (scroll right-hand fidelity list after picker layout change).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-editor -p nexus-frb-glue --all-targets -- -D warnings` (`0`), `cargo test -p nexus-editor` (`20/20`), `cargo +stable-x86_64-pc-windows-msvc rustc --release -p nexus-frb-glue --lib --crate-type cdylib` + `cargo test --release -p nexus-frb-glue` (`2/2`).
- `flutter analyze` (`0` issues), `flutter test` (`43/43` passed), `flutter build windows --release` (`32.5s`), local Inno Setup installer rebuilt (`ISCC_EXIT=0`, SHA-256 `A780DD3407548C1D3B7E5560EFB81D76AC38237E0F4101541E34EC43EF920CC1`).


### Pre-GA Hardening Wave — `GA-08` (Universal File Preview & Reader) (2026-12-22)
#### Added / Fixed
- `crates/nexus-api/src/slice2.rs`: Extended `preview_file` to read `.docx`/`.odt`/`.xlsx` via `StoredOfficeExtractor` (`flate2`) and live `.pdf` text via `CliPdfExtractor` (`pdftotext`, falling back cleanly to `PdfHeader` metadata); added root-contained `resolve_file_abs_path(file_id)`.
- `crates/nexus-frb-glue/src/api.rs` & regenerated FRB `2.13.0` bindings (MSVC + clang `23` `stdbool.h`, `0` warnings): exposed `preview_file_json` and `resolve_file_path`.
- `apps/nexus_app/lib/core/contracts/nexus_preview_dto.dart`, `open_external{,_io,_web}.dart`, `local_image_view{,_io,_web}.dart`, and `nexus_preview_sheet.dart`: Built universal Preview/Reader dialog supporting zoomable live images (`Image.file` + `InteractiveViewer`), scrollable text/MD/CSV/TSV/PDF/Office reading (`SelectableText` + `untrusted` badge), safe ZIP listings, AV header metadata, safe **Open externally** (blocks executable/script extensions), and **Edit** handoff.
- Wired click-to-preview into **Search**, **Documents / Images / Videos / Audio**, and **Browse** Inspector; added `apps/nexus_app/test/preview_dto_test.dart`.
- Updated `crates/nexus-api/tests/engine_slice2.rs` (`report.docx` placeholder bytes now return `CorruptData`).
#### Verification
- `cargo fmt --all -- --check` (`0`), `cargo clippy -p nexus-api -p nexus-frb-glue --all-targets -- -D warnings` (`0`), `cargo test -p nexus-api --test engine_slice2` (`1/1`), `cargo test --release -p nexus-frb-glue` (`2/2`).
- `flutter analyze` (`No issues found!`, `5.7s`), `flutter test` (`44/44` passed), `flutter build windows --release` (`55.0s`), live launch `ALIVE=True LOADED_GLUE=nexus_frb_glue.dll`.
- Rebuilt local unsigned Inno Setup installer: `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe` (`12.97 MB`, SHA-256 `FE832E762175C88BE42A2183CB9FCAEB97BE50624DC11F29FC8E3036919E8670`).


### Pre-GA Hardening Wave — `GA-09` (Full Visual PDFium Reader & Native Media Player) (2026-12-22)
#### Added
- Added approved license-clean (`NFR-LIC-01`, zero GPL/AGPL) Flutter plugins to `apps/nexus_app/pubspec.yaml`: `pdfrx: ^2.2.24` (MIT + PDFium BSD/Apache-2.0), `video_player: ^2.11.1` (BSD-3-Clause), and `video_player_win: ^3.3.2` (MIT, native Windows Media Foundation).
- `apps/nexus_app/lib/shared/widgets/pdf_reader_view{,_io,_web}.dart`: Full visual PDFium reader with page navigation (`Page X / N`), zoom in/out, and text selection.
- `apps/nexus_app/lib/shared/widgets/media_player_view{,_io,_web}.dart`: In-app audio/video player with play/pause, seekable slider, elapsed/total duration, mute/unmute, and honest external-open fallback for un-decodable codecs.
- `apps/nexus_app/lib/shared/widgets/nexus_preview_sheet.dart`: Defaulted PDFs to visual PDFium reader with a **PDF / Text** `SegmentedButton` toggle (when `pdftotext` text is available) and wired native playback for video/audio extensions.
- Updated `docs/TEST_EVIDENCE.md` (`TEST-WIN-PDF-MEDIA-GA09`).
#### Verification
- `flutter analyze` (`No issues found!`, `9.0s`), `flutter test` (`44/44` passed), `flutter build web --release` (`52.2s`, Wasm dry run OK), `flutter build windows --release` (`82.2s`).
- Verified Release DLLs (`pdfium.dll` `5.52 MB`, `video_player_win_plugin.dll` `0.17 MB`, `url_launcher_windows_plugin.dll` `0.09 MB`, `nexus_frb_glue.dll` `9.66 MB`, zero `*D.dll`), live launch `ALIVE=True LOADED_GLUE=nexus_frb_glue.dll`.
- Rebuilt local unsigned Inno Setup installer: `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe` (`15.95 MB`, SHA-256 `B728F7538C483E25B5409CB372F5F1B93AB3C086E177B4586D493358F6FDB96C`).
- **Pro Viewer Polish (`GA-09b`):**
  - `apps/nexus_app/lib/shared/widgets/nexus_preview_sheet.dart`: Defaulted to full-window edge-to-edge layout with **Windowed / Expand full view** toggle and **Focus mode** (hide/show header).
  - `apps/nexus_app/lib/shared/widgets/pdf_reader_view_io.dart`: Added draggable vertical scrollbar thumb (`PdfViewerScrollThumb`), jump-to-page input, First/Prev/Next/Last buttons, zoom `%` + fit reset, live in-PDF text search (`PdfTextSearcher`), collapsible Outline sidebar, and keyboard navigation.
  - `apps/nexus_app/lib/shared/widgets/media_player_view_io.dart`: Added click-to-play/pause, right-click controls toggle, auto-restart at end, `-10s`/`+10s`/Restart, loop/repeat, playback speed (`0.5×`–`2.0×`), volume slider + mute, remaining-time toggle, and keyboard shortcuts (`Space`/`←`/`→`/`M`).
  - Verified: `flutter analyze` (`0` issues), `flutter test` (`44/44`), `flutter build windows --release` (`43.7s`), updated local installer `15.99 MB` (`SHA-256: 1B3FB36FA53AD52EC2340137DBC7CF177F5446FDD5A3BE46F5E315E7B01CEC9E`).
- **Grey-Screen Regression Fix (`GA-09c`):**
  - Reproduced Release grey error box via debug widget test: `PdfTextSearcher(_controller)` in `pdfrx 2.2.24` throws `Null check operator used on a null value` when called inside `initState()` before `_controller` attaches to `PdfViewer`.
  - Fixed in `apps/nexus_app/lib/shared/widgets/pdf_reader_view_io.dart` by initializing `_searcher` lazily inside `onViewerReady`, and added permanent regression test `apps/nexus_app/test/pdf_reader_widget_test.dart`.
  - Verified: `flutter analyze` (`0` issues), `flutter test` (`45/45` passed), `flutter build windows --release` (`48.0s`), updated local installer `15.99 MB` (`SHA-256: 91FDBDEA15F2C7C8C99EE037E9A5B0D5BF5853FB29B62EE64E7C21B26A1571F9`).

### Transformation Stages 11–16 — Android Declutter, EXIF Cache, On-Device AI, Storyboards, Smart Cleanup, Folder Lock & Delivery (2026-12-23)
#### Added / Changed
- **Stage 11 (`22c96bf`, `9a45aa2`, `c11c999`)**: Platform gating (`Ollama`/`MCP`/`Tesseract` hidden on mobile; `Knowledge Graph` & `Workflows` under `Advanced`), deleted heuristic `smart_category_carousel.dart`, renamed mobile `Library` → **Files**, added SQLite migration v2 `hidden_folders` + `.nomedia` exclusion, long-press **Hide / Ignore folder**, and `HiddenFoldersSettingsCard`.
- **Stage 12 (`72a0d65`, `966bc9a`, `2ee55b0`)**: Pure-Rust EXIF TIFF/IFD parser (`crates/nexus-media/src/exif.rs`), SQLite migration v3 `media_metadata`, incremental indexing & single-query `LEFT JOIN` timeline (**`5.00 ms`** for 2,000 rows in `--release`, 15.5× faster), pull-to-refresh, live scan banner, and real EXIF/GPS/camera filters + `MediaInfoPanel` fields.
- **Stage 13 (`d4c73fd`, `0d5276c`, `5d5bdaa`)**: Bundled offline Android ML Kit OCR & image labeling (`default-OFF`), `persist_media_annotations_json` reusing `chunks.modality='ocr'|'image'` (`untrusted: true`), `On-Device Label` badge, cancellable batch scanner in `OnDeviceAiSettingsCard`, and Spotlight presets (**Invoices**, **WhatsApp**, **Offline Drives**) with cold-drive badges.
- **Stage 14 (`ffb8802`, `46f32fd`)**: Zero-GPL Android `MediaMetadataRetriever` 4-keyframe storyboard extractor, `VideoStoryboardStrip` tap-to-seek chapter scrubbing in `MediaPlayerView`, and video duration pills.
- **Stage 15 (`19f6cc7`, `0dc7405`, `6fe8cb4`)**: Pure-Rust Laplacian-variance blur & screenshot heuristics (`crates/nexus-media/src/cleanup_heuristics.rs`), `get_smart_cleanup_summary_json` (`>500 MiB` videos, screenshots, exact SHA-256 duplicates), **Free Up Space** `SmartCleanupCard` with approval-gated `RecycleBin` cleanup, Storage Studio **Bin** tab + lossless restore, and zero-move Argon2id PIN/biometric folder locking (migration v4, `21` tables, `locked_folders`, `FlutterFragmentActivity` + `androidx.biometric:biometric:1.1.0`, `LockedFoldersSettingsCard`).
- **Stage 16 (`6f7e70f`, `7b2b410`, `16.2.1`)**: Exposed `refresh_root_availability_json` (`98` FRB `2.13.0` exports), upgraded `DrivesView` **Refresh Drives** with reconnect/offline feedback, strengthened offline folder summary tests, completed deep static audit (`0` `TODO`/`FIXME`/`todo!()`/`unimplemented!()`/core `unsafe {}`/mock data).
#### Verification
- Rust workspace: `cargo fmt --all -- --check` clean, `cargo clippy --workspace --all-targets -- -D warnings` (`0` warnings), `cargo test --workspace` (**`182/182`** across `86` suites, `0` ignored), `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`).
- Flutter: `flutter analyze` (`0` issues), `flutter test -r compact` (**`147/147`** passed).
- Windows MSVC Release DLL: `C:\nexus-bench\target-msvc\release\nexus_frb_glue.dll` (`11,633,152` bytes, `98` `pub fn` exports, SHA-256 `5CA841DBF0776048DF6CE79783A08DE79A723CB62E8459F87F60F3C529E1FFC7`), staged into `apps/nexus_app/build/windows/x64/runner/Release/`.
- Honest CI note: `C:\Program Files\GitHub CLI\gh.exe` is unauthenticated locally; Android ML Kit/Biometric/Storyboard APK builds & multi-OS matrix status must be checked on GitHub Actions web UI and physical hardware.
