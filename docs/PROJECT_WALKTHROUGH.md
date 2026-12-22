# NEXUS — Comprehensive Project Walkthrough

**Document ID**: `NEXUS-WALK-001`  
**Date**: 2026-12-22  
**Repository**: `https://github.com/dayatin/NEXUS.git` (`main` at commit `1530976`, **52 commits**)  
**License**: **Apache License, Version 2.0** (`OQ-07` resolved; open-core boundary for optional future paid extensions)  
**Overall Honest Status**: **`v0.1.0` Pre-Release Foundation (`validated` locally — NOT yet signed, tagged, or `released`)**

---

## 1. Executive Summary & Live Metrics

NEXUS is a universal, privacy-first, offline-first file intelligence platform designed to discover, index, understand, search, edit, organize, automate, and optionally E2E-sync files **while preserving their original locations** across Windows, Linux, macOS, Android, iOS, and Web/PWA.

| Metric | Verified Value |
|---|---|
| Git commits on `main` (pushed to `origin/main`) | **52** |
| Rust workspace crates | **21** (20 core acyclic DAG modules + 1 isolated bridge leaf shim `nexus-frb-glue`) |
| Rust integration test suites | **20** (covering every implemented subsystem & adversarial `EC-*` guard) |
| Rust test pass tally (P9.1 full sweep + 2 post-P9.2 suites) | **79/79** in P9.1 (`59` harnesses, `0` failed, `0` ignored) + **`watcher_integration` (1/1)** + **`nexus-frb-glue` (1/1)** |
| Flutter Dart source / test files | **12** lib files · **5** test files (**13/13** tests passing, `flutter analyze`: 0 issues) |
| Accepted ADRs | **5** (`ADR-001`–`ADR-005`) |
| GitHub Actions workflows | **5** (`ci`, `security-audit`, `build-matrix`, `performance`, `release`) |
| Antigravity engineering skills | **20** (12 domain + 8 `nexus-wf-*` runbooks) + 4 scoped `AGENTS.md` rule files |
| `unsafe` code blocks in `crates/` | **0** (`unsafe_code = "forbid"` workspace lint) |
| `cargo audit` (RustSec CVEs) | **0 vulnerabilities** (`216` deps vs `1,673` advisories at P9.1; verify again on CI after `notify`) |
| `cargo deny check` | **`advisories ok, bans ok, licenses ok, sources ok` (`DENY_EXIT=0`)** |

```mermaid
flowchart TD
    UI["Flutter Material 3 Adaptive UI (16 Views, 3 Breakpoints)"] --> GLUE["nexus-frb-glue (Isolated Leaf Shim, frb 2.13.0)"]
    GLUE --> API["Layer 5: nexus-api (ContractInfo & Facade)"]
    API --> L4["Layer 4: ai · knowledge · editor · sync · workflows · plugins"]
    API --> L3["Layer 3: search · semantic · documents · media"]
    API --> L2["Layer 2: filesystem · metadata · indexer (+ live notify watcher)"]
    L4 --> L3
    L4 --> L2
    L3 --> L1["Layer 1: crypto · storage (SQLite WAL, 18 tables) · jobs"]
    L2 --> L1
    L1 --> L0["Layer 0 (wasm32-clean): kernel · domain · events"]
```

---

## 2. Implemented & Validated Inventory

### 2.1 Stage 0 — Research, Requirements, Benchmarks & Architecture (`validated`)
- **Requirements & Traceability**: [NEXUS_REQUIREMENTS.md](requirements/NEXUS_REQUIREMENTS.md), [ACCEPTANCE_MATRIX.md](requirements/ACCEPTANCE_MATRIX.md) (`56/56` `FR-*`/`NFR-*` parity, `20` `EC-*` edge cases, `9` `OQ-*`), [PLATFORM_MATRIX.md](requirements/PLATFORM_MATRIX.md) (6 platforms), [FORMAT_MATRIX.md](requirements/FORMAT_MATRIX.md) (13 format families).
- **Real Stage 0 Benchmarks & Audits**:
  - [P0_2_SEARCH_BENCHMARK_REPORT.md](stage0/P0_2_SEARCH_BENCHMARK_REPORT.md) (`500k` synthetic files, `--release`, `i7-9750H`): Tantivy ingest `125,600/s` vs SQLite FTS5 `34,420/s`; filename p95 `0.42ms` vs `29.23ms`; BM25 p95 `18.72ms` vs `141.14ms`; `i8` quantized vector scan `46.55ms` p95 @ `500k` (`0.983` recall@10, `183 MB`) vs `instant-distance` HNSW rejected (`54.7s` build @ `10k`).
  - [P0_2_BRIDGE_REPORT.md](stage0/P0_2_BRIDGE_REPORT.md): `dart:ffi` ↔ Rust `cdylib` (`67 µs` p95 batch & 64 KB binary transfer; `+1.69 MB` RSS delta; `wasm32` clean).
  - [P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md](stage0/P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md) & [P0_2_STAGE_SUMMARY.md](stage0/P0_2_STAGE_SUMMARY.md).
- **ADRs (`docs/adr/`)**: `ADR-001` (20-module DAG), `ADR-002` (`flutter_rust_bridge` stable `2.x`), `ADR-003` (canonical SQLite + rebuildable Tantivy), `ADR-004` (permission-aware `i8` quantized vector search), `ADR-005` (provider-neutral AI, safe editing & `NFR-LIC-01`).
- **Architecture Specs (`docs/architecture/`)**: [SYSTEM_ARCHITECTURE.md](architecture/SYSTEM_ARCHITECTURE.md), [API_BRIDGE_CONTRACTS.md](architecture/API_BRIDGE_CONTRACTS.md), [DATABASE_AND_INDEXING_SPEC.md](architecture/DATABASE_AND_INDEXING_SPEC.md), [SECURITY_PRIVACY_SYNC_SPEC.md](architecture/SECURITY_PRIVACY_SYNC_SPEC.md), [ADAPTIVE_UI_DESIGN_SPEC.md](architecture/ADAPTIVE_UI_DESIGN_SPEC.md), [BENCHMARK_BUDGETS.md](architecture/BENCHMARK_BUDGETS.md), [BRIDGE_SETUP_NOTES.md](architecture/BRIDGE_SETUP_NOTES.md), [WEB_PWA_DEPLOYMENT.md](architecture/WEB_PWA_DEPLOYMENT.md).

### 2.2 Rust Engine — All 20 Core DAG Modules + Bridge Leaf Shim (`crates/`)

| Layer | Crate | Implemented Capabilities | Integration Tests |
|---:|---|---|---|
| 0 | `nexus-kernel` | `FileId`, `RootId`, `API_VERSION`, `NexusError`/`NexusErrorCode`, `CancelToken`, `Clock` (`wasm32`-clean) | unit tests |
| 0 | `nexus-domain` | `FileRef`, `Citation`/`CitationLocator`, `JobStatus`/`JobState`, `Availability`, `CollectionKind` (`wasm32`-clean) | unit tests |
| 0 | `nexus-events` | Typed `DomainEvent`, `EventBus` trait (`wasm32`-clean) | unit tests |
| 1 | `nexus-crypto` | `ZeroizeOnDrop` `KeyBytes` (redacted `Debug`), CSPRNG, `Argon2id` KDF, `NXE1` `XChaCha20-Poly1305` AEAD + AAD binding, `wrap_root_key`/`unwrap_root_key`, Ed25519 `DeviceKeypair`, `RECOVERY_WARNING` (`EC-18`) | `crypto_integration.rs` |
| 1 | `nexus-storage` | SQLite WAL (`rusqlite 0.44` bundled), 18-table migrations + covering indexes, `integrity_check()`, roots/files/atomic `search_outbox` + NFC names, tags/smart collections/duplicate report (SQLi-safe), `chunks`/`kg_entities`/`kg_edges`, read-only storage analytics & approval-gated `dry_run` cleanup recs | `storage_integration.rs`, `collections_integration.rs`, `analytics_integration.rs` |
| 1 | `nexus-jobs` | Bounded priority `JobScheduler` (backpressure, pause/resume/cancel, `CancelToken`, events, diagnostics) + deterministic `evaluate_policy` (disk `<1 GiB`, thermal, RAM, battery, cache `>85%`) | unit tests |
| 2 | `nexus-filesystem` | Root containment & traversal guards (`..`, abs/drive, `\0`, Win reserved names, symlink escapes), bounded/cancellable discovery, atomic temp+`sync_all`+conflict-guarded writes, non-clobbering `safe_rename`/`safe_copy`/`safe_move` | `filesystem_integration.rs` |
| 2 | `nexus-metadata` | Magic-byte + extension MIME sniffing, streaming 64 KB `CancelToken`-aware SHA-256 hashing | unit tests |
| 2 | `nexus-indexer` | Incremental `index_storage_root` reconciliation (no false deletes on cancelled/truncated scans) + **live `notify 9.0.1` `RootWatcher`** (bounded queue + debounce) | `indexer_integration.rs`, `watcher_integration.rs` |
| 3 | `nexus-search` | Rebuildable Tantivy `0.27` secondary index (untokenized `rel_path_exact` `STRING` field), 15 MB bounded writer heap, BM25, Levenshtein-1 fuzzy, root/ext/tag/size filters, `sync_outbox_batch`, `rebuild_from_store` | `search_integration.rs` |
| 3 | `nexus-documents` | Bounded TXT/Markdown/CSV/TSV extraction (code-fence-safe outlines, frontmatter, CSV formula warning, binary-spoof rejection, 16-byte SHA-256 `span_hash`, `untrusted = true`), strict `EC-09` archive bomb guard, honest PDF/Office/OCR traits (`UnavailableBackend`) | `documents_integration.rs` |
| 3 | `nexus-media` | `MediaLimits` pixel/dim/duration guards, 64-bit `dHash` + Hamming distance, NaN-safe waveform peaks, video scene boundaries (`TimestampMs`), honest `Transcriber`/`VideoDecoder` traits | unit tests |
| 3 | `nexus-semantic` | Pure-Rust `i8` scalar-quantized `QuantizedVectorStore` (`NXV1` SHA-256 shard), exact quantized cosine scoring, strict root/modality pre-filtering before scoring, >15% tombstone compaction, optional `f32` rerank, `rrf_fuse` hybrid lexical+semantic fusion, `EmbeddingProvider` trait | `semantic_integration.rs` |
| 4 | `nexus-ai` | `ModelRegistry` (SPDX + SHA-256 validation), unified 5 ADR-005 provider traits, default-OFF scope-bound `ConsentGatedLlmRunner`, `route_ai_task` (reusing `evaluate_policy`), nonce-delimited XML prompt-injection firewall + citation verifier (`[S#]` resolution, fabricated rejection), deterministic `classify_file`, adversarial eval suite | `ai_integration.rs`, `ai_evals.rs` |
| 4 | `nexus-knowledge` | Relational-projection `KnowledgeGraph` (`neighbors`, `related_files`, atomic `rebuild_file_projection`) + explainable `recommend_related_files` (KG + tags + format) | `knowledge_integration.rs` |
| 4 | `nexus-editor` | `EditSession` (bounded undo/redo, dual `mtime_ms` + SHA-256 `EC-11` conflict detection, non-clobbering conflict copies), atomic `NXRS` crash recovery, UTF-8 **`FullRoundTrip` verified** TXT/MD/CSV/TSV editors (BOM, CRLF/LF/Mixed, per-cell quoting, formula neutralization), honest `ReadOnly` PDF/DOCX/ODT/XLSX traits, bounded `RgbaImage` + PCM audio ops, `validate_video_edit_plan` banning `libx264`/`libx265`/`libfdk_aac` | `editor_integration.rs`, `document_editors_integration.rs`, `media_editors_integration.rs`, `golden_roundtrip.rs` |
| 4 | `nexus-sync` | `DeviceRegistry` (Ed25519 + instant revocation `EC-18`), explicit non-CRDT binary conflict-copy matrix (`EC-17`), chunked `XChaCha20-Poly1305` encryption w/ positional AAD, opaque ciphertext-hashed chunk IDs, signed encrypted manifests, `SyncTransport` + zero-knowledge `InMemoryRelay` + selective/resumable push | `sync_integration.rs` |
| 4 | `nexus-workflows` | Typed allowlisted `WorkflowAction` (no shell/JS/macro execution), safe defaults (`dry_run = true`, `requires_approval = true`), hard `EC-16` untrusted-content firewall (`BlockedUntrusted` even when approved), sync-consent gate, SQLite `audit_log` | `workflows_integration.rs` |
| 4 | `nexus-plugins` | Ed25519-signed `PluginManifest` (`API_VERSION`, SPDX, SHA-256, trusted publisher), deny-by-default `CapabilityBroker` (refuses undeclared grants, instant revocation) | `plugins_integration.rs` |
| 5 | `nexus-api` | `ContractInfo` handshake (`contract_handshake`, `native_filesystem`, `live_watcher`, `tantivy_search`; `local_ai` honestly OFF), `registered_modules()` (20 modules), Dart JSON parity test | unit tests |
| Shim | `nexus-frb-glue` | Isolated leaf shim wrapping `nexus_api` w/ `catch_unwind` panic containment; built as `rlib` after catching real Windows MinGW PE 65,535-symbol `cdylib` limit (`76,399` symbols) | unit tests |

### 2.3 Flutter Adaptive UI (`apps/nexus_app/`)
- **Core**: `nexus_contracts.dart`, `nexus_repository.dart` (`UnlinkedEngineRepository` — zero mocked engine data), `nexus_destinations.dart` (16 canonical views), `platform_profile.dart` (6-platform runtime capabilities), `nexus_theme.dart` / `theme_controller.dart` (Material 3 light/dark/system).
- **Shell & Views**: `adaptive_shell.dart` (`<600` bottom bar + More sheet, `600–1024` `NavigationRail` + drawer, `>1024` collapsible grouped sidebar), `command_palette.dart` (`Ctrl/Cmd+K`), `nexus_view_body.dart` (16 honest views), `nexus_empty_state.dart`, `nexus_status_pill.dart`.
- **Platform Scaffolds**: `windows/`, `linux/`, `macos/`, `android/`, `ios/`, `web/` (branded manifests/titles; `flutter_rust_bridge.yaml` pinned to `2.13.0`).
- **Tests (`5` suites, `13/13` passing)**: `widget_test.dart`, `contracts_test.dart`, `adaptive_shell_test.dart`, `accessibility_and_components_test.dart` (RTL desktop/mobile + 200% text scaling), `platform_profile_test.dart`.
- **Web Release Build**: `flutter build web --release` (`build\web`, Wasm dry run succeeded).

### 2.4 Engineering System, Governance, CI & License
- **License**: [LICENSE](../LICENSE) (`Apache-2.0`), inherited across all 21 crates, verified via `cargo deny check` (`DENY_EXIT=0`).
- **Rules & Skills**: `AGENTS.md`, `crates/AGENTS.md`, `apps/nexus_app/AGENTS.md`, `docs/AGENTS.md`, [AGENTS_REGISTRY.md](engineering/AGENTS_REGISTRY.md) (12 specialist charters), 20 verified `.agents/skills/*/SKILL.md`.
- **Governance**: [CONTRIBUTING.md](../CONTRIBUTING.md), [SECURITY.md](../SECURITY.md), [CODE_OF_CONDUCT.md](../CODE_OF_CONDUCT.md), `.github/ISSUE_TEMPLATE/*.yml`, `.github/PULL_REQUEST_TEMPLATE.md`, [GITHUB_POLICIES.md](engineering/GITHUB_POLICIES.md).
- **Workflows (`.github/workflows/`)**: `ci.yml`, `security-audit.yml`, `build-matrix.yml` (selective `platform`/`arch`/`build_type`/`upload_artifacts`, separate per-platform artifacts + SHA-256 + manifests + CycloneDX SBOM), `performance.yml`, `release.yml` (draft-only w/ `release-approval` gate).
- **Release & Onboarding Docs**: [ONBOARDING.md](ONBOARDING.md), [P9_1_VERIFICATION_AND_AUDIT_REPORT.md](releases/P9_1_VERIFICATION_AND_AUDIT_REPORT.md), [RELEASE_READINESS_v0.1.0.md](releases/RELEASE_READINESS_v0.1.0.md).

---

## 3. Currently In-Progress Items

| ID | Item | Current State | Action Needed |
|---|---|---|---|
| **P1.3/S2** | GitHub Remote & Live CI (`https://github.com/dayatin/NEXUS.git`) | `main` pushed (`1530976`, `origin/main` tracking active) | Open **Actions** tab on GitHub (`gh` CLI not installed locally) to inspect live `ci.yml` & `security-audit.yml` runs, apply branch protections from [GITHUB_POLICIES.md](engineering/GITHUB_POLICIES.md), and run a test `workflow_dispatch` on `build-matrix.yml` |

---

## 4. Pending / Blocked Items (Honest Gaps)

### 4.1 Host SDKs & Infrastructure (`ENV-01..05`)
- **`ENV-01`**: `I:` drive has ~15.9 GB free — provision dedicated storage before running 10 GB / 100 GB real media fixtures or 1M-file benchmarks.
- **`ENV-02`**: Install Visual Studio Build Tools ("Desktop development with C++") for Windows desktop Flutter builds and MSVC Rust linking.
- **`ENV-03`**: Install Android `cmdline-tools` for local Android APK/AAB builds.
- **`ENV-04`**: Optional — install GitHub CLI (`gh`) to inspect Actions/Releases from terminal.
- **`ENV-05`**: Provision `cmake`, `ninja`, LGPL `ffmpeg` (`--disable-gpl --disable-nonfree`), and `tesseract` before building native OCR/media/AI packs.

### 4.2 Live Engine-to-UI & Native Adapters
- **`flutter_rust_bridge` `2.13.0` Codegen**: Install `flutter_rust_bridge_codegen =2.13.0`, emit an explicit export `.def` / version script (resolving the Windows MinGW 65,535-symbol `cdylib` limit caught in `nexus-frb-glue`), run `flutter_rust_bridge_codegen generate`, and replace `UnlinkedEngineRepository` in `apps/nexus_app`.
- **Full `nexus-api` Service Surface**: Expose Browse, Search, Hybrid RAG, Storage Roots, Tags/Collections, Duplicates, Edit Sessions, Knowledge Graph, Workflows, Sync, Storage Analytics, and Settings endpoints through `nexus-api` → `nexus-frb-glue` → Flutter 16 views.
- **Native Document / Media / AI Backends**:
  - **PDF**: `pdfium-render` (BSD) or `lopdf` (MIT) — **no AGPL MuPDF** — for page rendering, text/table extraction, annotations, and true redaction.
  - **DOCX / ODT / XLSX**: Pure-Rust OOXML/ODF read+write engines (e.g., `calamine` + `rust_xlsxwriter` / XML patchers) gated by P6.4 golden diffs.
  - **OCR / STT / LLM / Embeddings**: `ort` (ONNX Runtime stable `2.x`), OS-native OCR (Windows WinRT OCR, macOS/iOS Vision, Android ML Kit), optional downloadable `whisper-rs` (`whisper.cpp`) and `llama-cpp-2` (`llama.cpp` GGUF) packs.
  - **Media Containers**: `symphonia` (MPL-2.0 decode-only) / `image` crate (MIT/Apache) + OS hardware encoders or dynamic LGPL FFmpeg (never GPL `libx264`/`libx265` or `libfdk_aac`).
  - **OS Keystores**: Win DPAPI / Credential Manager, Linux Secret Service, macOS/iOS Keychain / Secure Enclave, Android Keystore / StrongBox, WebCrypto.
  - **SQLite Encryption & Secure Purge**: Optional SQLCipher/encrypted rest layer and `purge_nexus_data` (wiping indexes/keys without touching user originals).
  - **Self-Hosted Sync Server**: Standalone lightweight HTTPS/TLS relay binary implementing `SyncTransport` (zero-knowledge blob + signed-manifest storage, Docker/single-binary deployment).
  - **Daemon Event Loop**: Long-running background task tying `RootWatcher` → `JobScheduler` → `index_storage_root` → `NexusSearchIndex::sync_outbox_batch` → `WorkflowEngine`.
  - **WASM Plugin Sandbox**: Optional `wasmtime`-based isolated runtime executing verified signed plugins under `CapabilityBroker`.

### 4.3 Release Gate (`P9.2/S2` — `blocked`)
- Platform code-signing certificates (Windows Authenticode, Apple Developer ID + notarization, Android keystore), protected GitHub Actions secrets, live `release.yml` draft verification, real cross-OS installer smoke tests, `git tag v0.1.0`, and explicit user sign-off before changing status to **`released`**.

---

## 5. Further Enhancements & New Feature Roadmap

### Horizon A — High-Impact Immediate UX & Integration (After Bridge Codegen)
1. **Real Interactive Browse, Search & Inspector Views**: Connect Flutter's Home, Browse, Search, and Duplicate Manager views to live SQLite/Tantivy results with virtualized lists (`ListView.builder`) capable of smooth 60 FPS scrolling over 100k+ items.
2. **Progressive Hybrid Search UI**: Instant filename/metadata hits (<100ms) followed seamlessly by Tantivy BM25 + `i8` semantic RRF results, facet chips (root, ext, tag, modality, size, date), and typo-1 fuzzy suggestions.
3. **Interactive Storage Intelligence Dashboard**: Visual treemap/sunburst breakdown by root and extension, duplicate review queue with side-by-side preview and reversible trash/cleanup confirmation.
4. **Live Activity & Resource Control Center**: Real-time job queue bars, thermal/battery/RAM throttle badges, pause/resume/cancel buttons, and filterable append-only `audit_log` viewer.
5. **Drag-and-Drop, Multi-Select & Undo Toast**: Desktop drag/drop root registration, batch tagging/collection assignment, and 1-click undo using `FileOpRecord`.

### Horizon B — Deep Intelligence & Editing Features
6. **True Multimodal Cross-Media Search**: Unified query ("whiteboard sketch mentioning Q4 budget") retrieving PDF pages, scanned OCR images, audio transcript timestamps, and video scene keyframes in one RRF-ranked timeline.
7. **Interactive Knowledge Graph Explorer**: Force-directed / hierarchical graph canvas built from `kg_entities`/`kg_edges` with confidence sliders, provenance click-through to exact file/page/timestamp, and manual merge/pin curation.
8. **AI Workspace with Verifiable Inline Citations**: Chat/Q&A over scoped roots/collections where clicking `[S1]` opens the exact source excerpt/page/timestamp with `span_hash` drift warning if externally edited; visible local vs opt-in cloud badge and zero-egress toggle.
9. **Rich Split-Pane Editors**: Live Markdown preview + outline sync, virtualized CSV/TSV spreadsheet grid with formula-risk warnings and column stats, non-destructive image editor with true pixel redaction brush, and audio waveform trimmer.
10. **Smart Rules & Visual Workflow Builder**: Drag-and-drop trigger → condition → allowlisted-action builder with live `dry_run` preview showing exact affected files before enabling.

### Horizon C — Advanced Differentiators & Scale
11. **Removable Drive & Volume Reconciliation**: Match reconnected USB/external drives by `volume_uuid` and OS inode/NTFS `FileId` so tags, collections, and graph links survive drive letter changes (`EC-03/04`).
12. **Smart Archive & Cold-Storage Intelligence**: Safe read-only browsing inside ZIP/TAR/7Z archives (protected by `EC-09`), plus suggestions for compressing rarely accessed large folders while keeping searchable metadata indexes locally.
13. **Versioned Snapshots & Time-Travel Diff**: Opt-in local content-addressed snapshots for edited documents with visual side-by-side diffs before saving or resolving sync conflicts.
14. **Team / Multi-Device Self-Hosted Relay**: One-command Docker image (`nexus-relay`) with QR-code device pairing (Ed25519 + X25519 key exchange), bandwidth caps, storage quotas, and selective folder sharing across trusted devices.
15. **SIMD / Optional ANN Vector Upgrade**: Add AVX2/NEON dot-product kernels to `QuantizedVectorStore` and evaluate optional IVF-PQ / `usearch` behind the `VectorIndex` trait when real libraries exceed 500k–1M chunks.

### Horizon D — Open-Core Commercial / Paid Extensions *(Apache-2.0 Compatible, Separate Repo)*
Because the core workspace uses **Apache-2.0**, future optional paid/hosted offerings can remain cleanly separated without relicensing core contributors' work:
- **Managed E2E Encrypted Cloud Relay**: Zero-knowledge hosted sync plans (storage + bandwidth tiers; still zero plaintext visibility).
- **Enterprise Governance & Fleet Pack**: Centralized policy templates (mandatory local-only AI, banned cloud providers), SSO/device enrollment, signed audit exports, and role-based shared encrypted roots.
- **Curated Pro Model / Codec Packs & Priority Support**: Signed, tested, pre-quantized domain model packs (legal/medical/engineering OCR & embeddings), dedicated support SLAs, and custom workflow connectors.
- **Team Collaborative Workspaces**: Zero-knowledge shared team collections, review/approval chains, and cross-workspace knowledge graph federation.

### Horizon E — Quality, Reliability & Platform Polish
16. **Automated Fuzzing (`cargo-fuzz`)**: Continuous fuzz targets for `CsvDocument`, `TextDocument`, `NXV1`/`NXRS`/`NXE1` binary decoders, `archive_guard`, and `path_guard`.
17. **Dedicated 10 GB / 100 GB Media & 1M-File Benchmarks**: Re-run full latency, RSS, battery/thermal, crash-recovery, and index-size suites on dedicated NVMe test storage (`ENV-01`).
18. **Platform-Native Integrations**: Windows File Explorer / Shell context menu & Quick Look preview; macOS Finder Quick Look + Menu Bar helper; Linux `.desktop`/Nautilus integration; Android SAF + Share Sheet; iOS Files Provider extension + Share Sheet; Web/PWA offline File System Access API fallback.
19. **i18n / Full Localization**: Extract UI strings into ARB files covering RTL (Arabic/Hebrew) and CJK locales with font-fallback testing.
20. **Dependency Cleanup & Single-Version Consolidation**: Gradually align duplicate transitive versions flagged as warnings by `cargo deny` (`getrandom` 0.3/0.4, `windows-sys` 0.59/0.61/0.101) as upstream crates (`tantivy`, `rusqlite`, `notify`) update.

---

## 6. Quick-Reference Verification Commands

```powershell
# Rust workspace (keep target off I:)
$env:CARGO_TARGET_DIR = 'C:\nexus-bench\target'
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p nexus-kernel -p nexus-domain -p nexus-events --target wasm32-unknown-unknown
cargo build --workspace --release

# Security & license audits
cargo audit
cargo deny check

# Flutter app
Set-Location apps/nexus_app
flutter analyze
flutter test -r expanded
flutter build web --release
```

## 7. Key Files Index
- **Tracking**: [ROADMAP.md](../ROADMAP.md) · [TODO.md](../TODO.md) · [CHANGELOG.md](../CHANGELOG.md)
- **Setup & Releases**: [README.md](../README.md) · [ONBOARDING.md](ONBOARDING.md) · [P9_1_VERIFICATION_AND_AUDIT_REPORT.md](releases/P9_1_VERIFICATION_AND_AUDIT_REPORT.md) · [RELEASE_READINESS_v0.1.0.md](releases/RELEASE_READINESS_v0.1.0.md)
- **Governance & CI**: [LICENSE](../LICENSE) · [deny.toml](../deny.toml) · [GITHUB_POLICIES.md](engineering/GITHUB_POLICIES.md) · [AGENTS_REGISTRY.md](engineering/AGENTS_REGISTRY.md)
