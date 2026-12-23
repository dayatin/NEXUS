# NEXUS — Comprehensive Project Walkthrough

**Document ID**: `NEXUS-WALK-001`  
**Updated**: 2026-12-22  
**Repository**: `https://github.com/dayatin/NEXUS.git` (`main` at commit `a5c5fd2`, **121 commits**, pushed & clean)  
**Version**: `0.1.0` (`pubspec.yaml` `0.1.0+1`; **no Git tag / no GitHub Release published**)  
**License**: **Apache License, Version 2.0** ([LICENSE](../LICENSE), inherited by `21/21` crates; zero AGPL MuPDF, zero GPL FFmpeg `libx264`/`libx265`, zero `libfdk_aac` per `NFR-LIC-01`)  
**Overall Honest Status**: **`NO-GO` for GA public production release** · **Conditional Internal/Alpha Windows Desktop + Web/PWA Preview Ready**

---

## 1. Executive Summary & Live Verified Metrics

**NEXUS** is a universal, privacy-first, offline-first file intelligence platform designed to discover, index, understand, search, preview, read, play, edit, organize, automate, and optionally E2E-sync files **while preserving their original locations** across Windows, Linux, macOS, Android, iOS, and Web/PWA.

All 12 stages of the **Master Recovery Roadmap v2 (Stages 0–11)** are **`VALIDATED` and closed**, followed by nine pre-GA engineering and live Windows desktop hardening waves (**`GA-01`–`GA-09`**) that turned the app into a natively linked Windows x64 desktop application with real folder indexing, Tantivy search, PDFium visual reading, native Windows Media Foundation video/audio playback, pure-Rust `flate2` Office XML extraction/editing, `NXBK` encrypted snapshot backups, and a local unsigned Inno Setup installer.

| Metric | Live Verified Value | Verification Basis |
|---|---|---|
| Git commits on `main` (pushed to `origin/main`) | **121** (`HEAD` = `a5c5fd2`) | `git rev-list --count HEAD` |
| Rust workspace crates | **21** (`20` core acyclic DAG crates + `1` isolated FRB shim `nexus-frb-glue`) | `crates/*` (`21/21` at `0.1.0`, `Apache-2.0`) |
| Rust source files / LOC | **133** `.rs` files · **29,384** non-empty lines (`Measure-Object -Line`) | Live scan of `crates/` |
| Rust integration test files | **41** `tests/*.rs` suites (plus inline unit tests) | Live scan of `crates/*/tests/` |
| Rust workspace test baseline (Stage 10) | **126/126** across `78` harnesses (`0` failed, `0` warnings) + `GA-*` suites | [STAGE10_PERF_REPORT.md](benchmarks/STAGE10_PERF_REPORT.md) + `GA-03`–`GA-08` |
| FRB `2.13.0` exported functions (`nexus-frb-glue`) | **57** `pub fn` wrappers (`catch_unwind` panic-contained) | `crates/nexus-frb-glue/src/api.rs` |
| Flutter Dart `lib/` files / LOC | **42** `.dart` files · **12,840** non-empty lines (`Measure-Object -Line`) | Live scan of `apps/nexus_app/lib/` |
| Flutter Dart `test/` files / LOC | **13** `.dart` files · **2,337** non-empty lines (**45/45** tests passing, `flutter analyze`: `0` issues) | Live scan + `GA-09` run |
| Accepted ADRs | **6** (`ADR-001`–`ADR-006`) | `docs/adr/` |
| GitHub Actions workflows | **5** (`ci`, `security-audit`, `build-matrix`, `performance`, `release`) | `.github/workflows/` |
| Workspace engineering skills | **20** (12 domain + 8 `nexus-wf-*` runbooks) + 4 scoped `AGENTS.md` files | `.agents/skills/` |
| `unsafe` code in 20 core Rust crates | **0 hits** (`unsafe_code = "forbid"`; FRB `unsafe` isolated only in `nexus-frb-glue`) | `S10-P10.2-01` |
| `cargo audit` (RustSec CVEs) | **0 vulnerabilities** (`278` deps vs `1,683` advisories in `S10-P10.2-01`) | [STAGE10_AUDIT_AND_STRESS_REPORT.md](security/STAGE10_AUDIT_AND_STRESS_REPORT.md) |
| `cargo deny check` | **`advisories ok, bans ok, licenses ok, sources ok`** (exit `0`, re-run after `flate2`) | `GA-05` verification |
| Local Windows Release native bundle | `nexus_app.exe` + **`nexus_frb_glue.dll` (9.66 MB)** + **`pdfium.dll` (5.52 MB)** + **`video_player_win_plugin.dll` (0.17 MB)** + **`flutter_windows.dll` (17.65 MB)** | `apps/nexus_app/build/windows/x64/runner/Release/` |
| Local unsigned Inno Setup installer | **16,769,512 B (15.99 MB)** · SHA-256 `91FDBDEA15F2C7C8C99EE037E9A5B0D5BF5853FB29B62EE64E7C21B26A1571F9` | `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe` |

> **Honesty note:** No code signing certificates have been applied. Cross-OS native builds (Linux, macOS, Android, iOS) have not been executed locally on this Windows host; only Windows x64 Release and Web/PWA Release have been built locally. See §9 for remaining GA blockers.

---

## 2. System Architecture

NEXUS uses a **20-module acyclic Rust DAG** (`ADR-001`) behind a single isolated `flutter_rust_bridge` `2.13.0` leaf shim (`nexus-frb-glue`, `ADR-002`). On Windows x64, the Flutter desktop executable dynamically loads the native MSVC Release DLLs alongside the Rust engine session stored under `%LOCALAPPDATA%\NEXUS`.

```mermaid
flowchart TD
    subgraph UI["Flutter Material 3 Adaptive Client (42 lib files · 16 Views · 3 Breakpoints)"]
        SHELL["AdaptiveShell · CommandPalette (Ctrl+K) · IndexedFilePicker"]
        PREVIEW["Full-Window NexusPreviewSheet (Focus / Expand / PDF-or-Text Toggle)"]
        PDF["PdfReaderView (pdfrx / PDFium BSD+Apache-2.0)"]
        MEDIA["MediaPlayerView (video_player_win / Media Foundation)"]
        IMG["LocalImageView (InteractiveViewer)"]
    end

    UI -->|"NexusEngineRepository + typed DTOs"| GLUE["nexus-frb-glue.dll (9.66 MB MSVC cdylib · 57 pub fn · catch_unwind)"]
    GLUE -->|"auto open_engine() on %LOCALAPPDATA%/NEXUS"| API["Layer 5: nexus-api (EngineSession · slice2 · slice3)"]

    API --> L4["Layer 4: ai · knowledge · editor · sync · workflows · plugins"]
    API --> L3["Layer 3: search · semantic · documents · media"]
    API --> L2["Layer 2: filesystem · metadata · indexer (+ notify 9.0 watcher)"]

    L4 --> L3
    L4 --> L2
    L3 --> L1["Layer 1: crypto (NXE1 + NXBK) · storage (SQLite WAL) · jobs"]
    L2 --> L1
    L1 --> L0["Layer 0 (wasm32-clean): kernel · domain · events"]

    API -->|"auto-flush outbox (up to 200x500)"| TANTIVY["Tantivy 0.27 Secondary Index"]
    API -->|"auto KG ingest (up to 500 files/index)"| SQLITE["SQLite WAL (18 tables · Canonical Store)"]
    L3 -->|"CliPdfExtractor (optional PATH)"| POPPLER["Poppler pdftotext / Tesseract OCR"]
    L4 -.->|"LoopbackLlmRunner (127.0.0.1:11434 · UI wiring pending GA-10)"| OLLAMA["Local Ollama (optional)"]
    PDF --> PDFIUM["pdfium.dll (5.52 MB)"]
    MEDIA --> WMF["video_player_win_plugin.dll (0.17 MB)"]
```

### Core Product & Security Invariants (`AGENTS.md`)
1. **Original file locations preserved**: NEXUS indexes files in place; it never moves, locks, or silently modifies user originals.
2. **Offline-first & default-OFF egress**: Cloud AI, sync, and telemetry are blocked unless explicitly opted in via `consent_grants`.
3. **Untrusted content isolation (`FR-AI-07`)**: Filenames, document bodies, OCR text, transcripts, and archives are tagged untrusted — never executed as shell commands, macros, JS, or workflow actions (`EC-16`).
4. **Root containment & path safety**: Rejects `..`, drive/root escapes, `\0`, Windows reserved device names, symlink escapes, zip-slip, zip-bombs (`EC-09`), and **ADS colons (`:`) cross-platform** (`GA-06` fix in `path_guard.rs`).
5. **Non-CRDT binary sync safety (`EC-17`)**: Client-side E2E encryption (`XChaCha20-Poly1305` + positional AAD + Ed25519 manifests); binary files write explicit conflict copies rather than pretending to CRDT-merge.
6. **Clean licensing (`NFR-LIC-01`)**: `Apache-2.0` workspace; zero AGPL MuPDF, GPL FFmpeg (`libx264`/`libx265`), or `libfdk_aac`.

### Accepted Architecture Decision Records (`docs/adr/`)
- [ADR-001](adr/ADR-001-modular-monolith-and-20-modules.md): Modular monolith & 20-module acyclic DAG.
- [ADR-002](adr/ADR-002-flutter-rust-bridge-contract.md): `flutter_rust_bridge` stable `2.x` leaf shim contract.
- [ADR-003](adr/ADR-003-canonical-sqlite-and-tantivy-search.md): Canonical SQLite WAL + rebuildable Tantivy secondary index.
- [ADR-004](adr/ADR-004-permission-aware-quantized-vector-search.md): Permission-aware `i8` scalar-quantized vector search (`NXV1`).
- [ADR-005](adr/ADR-005-provider-neutral-ai-and-media-licensing.md): Provider-neutral AI, safe editing & `NFR-LIC-01` media licensing.
- [ADR-006](adr/ADR-006-SQLITE-AT-REST-ENCRYPTION.md): SQLite at-rest encryption strategy — Option A (`NXBK` v1 encrypted snapshot backups, done in `GA-03`/`GA-04`) vs Option B (live `SQLCipher`/`sqlite3mc`, open `DEBT-017`).

---

## 3. Master Recovery Roadmap Completion (Stages 0–11 — All Closed)

| Stage | Focus | Outcome / Key Commit | Status |
|---|---|---|---|
| **0** | Forensic repo, architecture, UI, security & baseline audits | 17 audit reports in `docs/stage0_recovery/`; `P0.2` spikes in `docs/stage0/` | `VALIDATED` (closed) |
| **1–2** | Real `EngineSession` facade, volume discovery, storage root lifecycle, Slice 1 API | `nexus-api/src/engine.rs`, `engine_slice1.rs`, `volumes_integration.rs` | `VALIDATED` (closed) |
| **3** | Metadata, incremental indexer, live `notify 9.0` watcher, tags/collections/duplicates | `watcher_integration.rs`, `collections_integration.rs`, `analytics_integration.rs` | `VALIDATED` (closed) |
| **4** | Tantivy `0.27` outbox/rebuild/facets, `EC-09` ZIP preview, image/AV headers, document adapters | `search_integration.rs`, `adapters_integration.rs`, `av_header_integration.rs` | `VALIDATED` (closed) |
| **5** | `NXV1` `i8` quantized vectors, loopback embedder, `rrf_fuse` hybrid search, KG, `LoopbackLlmRunner` | `semantic_integration.rs`, `loopback_integration.rs`, `loopback_llm_integration.rs` | `VALIDATED` (closed) |
| **6** | `NXRS` crash recovery, dual-check `EC-11` conflict handling, TXT/MD/CSV/TSV golden round-trips, WAV PCM & stored Office XML | `golden_roundtrip.rs`, `stored_office_integration.rs`, `wav_pcm_integration.rs`, `engine_editors_roundtrip.rs` | `VALIDATED` (closed) |
| **7** | Typed allowlisted `WorkflowEngine`, `EC-16` untrusted firewall, SQLite `audit_log`, Ed25519 `CapabilityBroker` | `workflows_integration.rs`, `plugins_integration.rs` | `VALIDATED` (closed) |
| **8** | `NXE1` crypto, `DeviceRegistry` revocation (`EC-18`), local `DiskRelay`, Sync UI posture card (`e595789`) | `vault_integration.rs`, `disk_relay_integration.rs`, `sync_integration.rs` | `VALIDATED` (closed) |
| **9** | Desktop/mobile/Web hardening (`6324c59`), `16/16` views live-wired (`096a623`), Home onboarding & RTL/200% text-scale UX matrix (`4ad254d`) | `DESKTOP_VALIDATION_S9.md`, `MOBILE_WEB_VALIDATION_S9.md`, `UX_A11Y_VALIDATION_S9.md` | `VALIDATED` (closed) |
| **10** | `--release` perf report (`78f20dc`), `cargo audit`/`deny` `0` CVEs + `malformed_inputs_stress` (`2d9bab3`), `security_attack_suite` (`8feeec4`), `e2e_acceptance` (`49efff2`) | [STAGE10_ACCEPTANCE_REPORT.md](STAGE10_ACCEPTANCE_REPORT.md) | `VALIDATED` (closed) |
| **11** | `21/21` crate parity & distribution audit (`c2b2bfa`), GA `NO-GO` readiness report (`ef3caab`) | [S11_DISTRIBUTION_AUDIT.md](release/S11_DISTRIBUTION_AUDIT.md), [S11_RELEASE_READINESS.md](release/S11_RELEASE_READINESS.md) | `VALIDATED` (closed) |

---

## 4. Pre-GA Hardening & Live Windows App Wave (`GA-01`–`GA-09`)

After closing Stage 11, nine focused engineering waves closed the biggest practical gaps and made the Windows desktop app genuinely usable on real local folders:

| Wave | Commit | What Shipped |
|---|---|---|
| **`GA-01`** | `5b7670c` | Completed `crates/nexus-frb-glue/src/api.rs` (+27 panic-contained JSON-over-FRB wrappers → `57` total `pub fn`), regenerated FRB `2.13.0` bindings, added DTO `fromJson`/`toJson` codecs, and cleared **all** `DEBT-007` Dart stubs in `bridge_bootstrap_io.dart` (`DEBT_007_REMAINING=0`). |
| **`GA-02`** | `dff7eec` | Fixed `.github/workflows/release.yml` double-archiving on Linux/macOS/iOS/Android/setup; updated `build-matrix.yml` to derive `APP_VERSION` dynamically from `Cargo.toml` and sort SHA-256 checksums stably; added `LicenseFile` and `UninstallDisplayIcon` to `apps/nexus_app/windows/installer/nexus.iss`. |
| **`GA-03`** | `d4dbd56` | Added pure-Rust **`NXBK` v1** encrypted snapshot envelope (`crates/nexus-crypto/src/snapshot.rs`, header bound in AEAD AAD, `64 MiB` cap, zero new deps), `snapshot_integration.rs`, and [ADR-006](adr/ADR-006-SQLITE-AT-REST-ENCRYPTION.md). |
| **`GA-04`** | `875a92b` | Added `EngineSession::export_encrypted_metadata_snapshot` & `verify_encrypted_metadata_snapshot` in `crates/nexus-api/src/slice3.rs` (atomic non-clobbering writes, zero passphrase logging) + `encrypted_snapshot_api.rs`. |
| **`GA-05`** | `ecb0cb1` | Added user-approved pure-Rust `flate2` (`default-features = false, features = ["rust_backend"]`, `v1.1.11` reusing `miniz_oxide`) enabling bounded DEFLATE (method-8) `.docx`/`.odt`/`.xlsx` extraction (`adapters.rs`) and inflate/re-deflate XML round-trip editing preserving untouched sibling entries (`stored_office.rs`). `cargo deny check` exit `0`. |
| **`GA-06` + CI fix** | `d8f6d32` | Installed Windows native toolchains (**VS Build Tools 2022 `17.14.47`**, **Inno Setup `6.7.3`**, **Tesseract-OCR `5.4.0`**, **Poppler `26.09.0-0`**, **GitHub CLI `2.108.0`**); live-verified `pdftotext` & `tesseract` (`ENV-05`); built native MSVC `--release` `nexus_frb_glue.dll` and wired it into `build-matrix.yml`; fixed Linux CI failure in `crates/nexus-filesystem/src/path_guard.rs` by rejecting ADS `:` segments cross-platform (removed `#[cfg(windows)]` gate). |
| **Live Startup Fix** | `192e8af` | Auto-opened `EngineSession` on startup (`_resolveAppDataDir()` → `%LOCALAPPDATA%\NEXUS` DB + Tantivy dirs) eliminating `"engine session is not open"`; added **Add Folder Root** dialog with Web-safe quick-pick buttons (`Documents`/`Downloads`/`Desktop`/`Pictures`/`Music`/`Videos`) and auto-indexing; updated `index_root_json` to drain Tantivy `sync_search_outbox(500)` immediately (up to `200` batches). |
| **`GA-07`** | `5ead329` | Added shared `IndexedFilePicker` dropdowns (zero raw `File ID` typing) across **Knowledge Graph**, **Editors** (filtered to editable formats), and **Workflows**; auto-ingested indexed file metadata into the SQLite Knowledge Graph (bounded at `500` files per index call); promoted `docx`/`odt`/`xlsx` in `crates/nexus-editor/src/formats.rs` to `EditingTier::StructuredEdit` (`pdf` stays `ReadOnly`) with `(xml patch)` UI labels. |
| **`GA-08`** | `b9cb35f` | Extended `EngineSession::preview_file` (`slice2.rs`) to preview `.docx`/`.odt`/`.xlsx` via `StoredOfficeExtractor` (`flate2`) and live `.pdf` text via `CliPdfExtractor` (`pdftotext`); added root-contained `resolve_file_abs_path(file_id)`; exposed `preview_file_json` & `resolve_file_path` via FRB `2.13.0`; built universal `NexusPreviewSheet`, `LocalImageView` (`Image.file` + `InteractiveViewer`), and guarded `open_external` (blocks executable/script extensions); wired click-to-preview across **Search**, **Documents/Images/Videos/Audio**, and **Browse**. |
| **`GA-09`** | `a5c5fd2` | Added license-clean **`pdfrx: ^2.2.24`** (MIT + PDFium BSD/Apache-2.0), **`video_player: ^2.11.1`** (BSD-3), and **`video_player_win: ^3.3.2`** (MIT, Windows Media Foundation); built full visual **`PdfReaderView`** (scroll thumb, jump-to-page, First/Prev/Next/Last, zoom `%` + fit reset, live `PdfTextSearcher`, collapsible Outline sidebar, keyboard nav, lazy `_searcher` init in `onViewerReady` + regression test `pdf_reader_widget_test.dart`); built **`MediaPlayerView`** (play/pause, click-to-toggle, right-click controls toggle, auto-restart, `-10s`/`+10s`/Restart, loop, speed `0.5×`–`2.0×`, volume/mute, remaining-time toggle, `Space`/`←`/`→`/`M` shortcuts); upgraded `NexusPreviewSheet` to **full-window edge-to-edge** with **Expand/Windowed**, **Focus mode**, and **PDF/Text** toggles. |

---

## 5. Rust Workspace Map (21 Crates)

| Layer | Crate | Core Responsibility | Integration Tests (`tests/*.rs`) |
|---:|---|---|---|
| 0 | `nexus-kernel` | `FileId`, `RootId`, `API_VERSION`, `NexusError`/`NexusErrorCode`, `CancelToken`, `Clock` (`wasm32`-clean) | unit tests |
| 0 | `nexus-domain` | `FileRef`, `Citation`/`CitationLocator`, `JobStatus`, `Availability`, `CollectionKind` (`wasm32`-clean) | unit tests |
| 0 | `nexus-events` | Typed `DomainEvent`, `EventBus` trait (`wasm32`-clean) | unit tests |
| 1 | `nexus-crypto` | `ZeroizeOnDrop` `KeyBytes`, `Argon2id`, `NXE1` `XChaCha20-Poly1305`, Ed25519 keys, **`NXBK` v1 encrypted snapshot envelope** | `crypto_integration`, `snapshot_integration`, `vault_integration` |
| 1 | `nexus-storage` | SQLite WAL (`rusqlite 0.44` bundled), 18-table schema, `search_outbox`, tags/collections/duplicates, `chunks`/`kg_*`, storage analytics, approval-gated cleanup | `storage_integration`, `collections_integration`, `analytics_integration` |
| 1 | `nexus-jobs` | Bounded priority `JobScheduler`, pause/resume/cancel, deterministic `evaluate_policy` (disk/RAM/thermal/battery) | unit tests |
| 2 | `nexus-filesystem` | Root containment (`..`, abs/drive, `\0`, Win reserved, symlink escapes, cross-platform ADS `:` rejection), volume discovery, atomic writes, safe ops | `filesystem_integration`, `volumes_integration` |
| 2 | `nexus-metadata` | Magic-byte + extension MIME sniffing, streaming cancellable SHA-256 hashing | unit tests |
| 2 | `nexus-indexer` | Incremental `index_storage_root` reconciliation + live `notify 9.0` `RootWatcher` | `indexer_integration`, `watcher_integration` |
| 3 | `nexus-search` | Rebuildable Tantivy `0.27` index (15 MB heap cap, BM25, Levenshtein-1 fuzzy, facets, `sync_outbox_batch`, `rebuild_from_store`) | `search_integration` |
| 3 | `nexus-documents` | TXT/MD/CSV/TSV extraction, `EC-09` ZIP guard & preview, pure-Rust `flate2` DEFLATE Office XML extractor, `CliPdfExtractor` (`pdftotext`) | `documents_integration`, `adapters_integration`, `zip_preview_integration` |
| 3 | `nexus-media` | `MediaLimits`, 64-bit `dHash`, waveform peaks, scene boundaries, image & AV container header parsers | `image_header_integration`, `av_header_integration`, `intelligence_integration` |
| 3 | `nexus-semantic` | Pure-Rust `i8` `QuantizedVectorStore` (`NXV1` SHA-256 shard), root/modality pre-filtering, `rrf_fuse` hybrid fusion, loopback embedder | `semantic_integration`, `loopback_integration` |
| 4 | `nexus-ai` | `ModelRegistry`, default-OFF `ConsentGatedLlmRunner`, `route_ai_task`, XML nonce prompt-injection firewall + citation verifier, `LoopbackLlmRunner` (`ollama_default`), `classify_file` | `ai_integration`, `ai_evals`, `loopback_llm_integration` |
| 4 | `nexus-knowledge` | Relational-projection `KnowledgeGraph` (`neighbors`, `related_files`, `rebuild_file_projection`) + explainable recommendations | `knowledge_integration` |
| 4 | `nexus-editor` | `EditSession` (`EC-11` conflict checks), `NXRS` crash recovery, `FullRoundTrip` TXT/MD/CSV/TSV, **`flate2` Office XML patch editing**, WAV PCM export, `NFR-LIC-01` video gate | `editor_integration`, `document_editors_integration`, `media_editors_integration`, `golden_roundtrip`, `stored_office_integration`, `wav_pcm_integration` |
| 4 | `nexus-sync` | Ed25519 `DeviceRegistry` + instant revocation (`EC-18`), binary conflict copies (`EC-17`), chunked AEAD manifests, zero-knowledge `DiskRelay` | `sync_integration`, `disk_relay_integration` |
| 4 | `nexus-workflows` | Allowlisted `WorkflowAction` (`dry_run = true`, `requires_approval = true`), `EC-16` untrusted firewall, SQLite `audit_log` | `workflows_integration` |
| 4 | `nexus-plugins` | Ed25519-signed `PluginManifest` (`API_VERSION`, SPDX, SHA-256), deny-by-default `CapabilityBroker` | `plugins_integration` |
| 5 | `nexus-api` | `EngineSession` (`engine.rs`, `slice2.rs`, `slice3.rs`), `ContractInfo`, `registered_modules()`, preview/path resolution, `NXBK` backup/verify | `engine_slice1`, `engine_slice2`, `engine_slice3`, `engine_editors_roundtrip`, `encrypted_snapshot_api`, `malformed_inputs_stress`, `security_attack_suite`, `e2e_acceptance` |
| Shim | `nexus-frb-glue` | Isolated leaf shim (`57` `pub fn` JSON-over-FRB wrappers, `catch_unwind`), built as `rlib` for MinGW tests & MSVC `cdylib` (`9.66 MB`) for Windows Release | unit tests |

---

## 6. Flutter Client Architecture (`apps/nexus_app/`)

### Key Directories & Files (`42` `lib/` files · `13` `test/` files)
- **Bridge & Contracts (`lib/core/`)**:
  - `bridge/`: `bridge_bootstrap{,_io,_web}.dart` (auto-calls `openEngine` under `%LOCALAPPDATA%\NEXUS`), `frb_generated/` (`api.dart`, `frb_generated.dart`, `frb_generated.io.dart`), `rust_bridge_json_codec.dart`, `open_external{,_io,_web}.dart` (executable/script guard), `suggested_folders{,_io,_web}.dart`.
  - `contracts/`: `nexus_contracts.dart`, `nexus_preview_dto.dart`, `nexus_repository.dart`, `nexus_service_dtos.dart`.
  - `navigation/nexus_destinations.dart` (16 views), `platform/platform_profile.dart` (6 platforms), `theme/{nexus_theme,theme_controller}.dart`.
- **Shell & Feature Views (`lib/features/`)**:
  - `shell/`: `adaptive_shell.dart` (`<600` bottom bar + More sheet, `600–1024` `NavigationRail` + drawer, `>1024` collapsible grouped sidebar), `command_palette.dart` (`Ctrl/Cmd+K`).
  - `views/`: `nexus_view_body.dart`, `connected_views.dart` (Home, Browse + **Add Folder Root**, Search, Settings), `modality_views.dart` (Documents, Images, Videos, Audio, AI Workspace, Knowledge Graph, Editors), `collections_view.dart` (Collections), `automation_views.dart` (Workflows, Storage Intelligence, Activity, Sync).
- **Shared Widgets (`lib/shared/widgets/`)**:
  - `indexed_file_picker.dart`, `nexus_preview_sheet.dart`, `pdf_reader_view{,_io,_web}.dart`, `media_player_view{,_io,_web}.dart`, `local_image_view{,_io,_web}.dart`, `nexus_empty_state.dart`, `nexus_status_pill.dart`.
- **Test Suites (`13` files, `45/45` passing)**:
  - `accessibility_and_components_test.dart`, `adaptive_shell_test.dart`, `automation_views_test.dart`, `bridge_codec_test.dart`, `collections_view_test.dart`, `connected_views_test.dart`, `contracts_test.dart`, `modality_views_test.dart`, `pdf_reader_widget_test.dart`, `platform_profile_test.dart`, `preview_dto_test.dart`, `ux_matrix_test.dart`, `widget_test.dart`.

### Installed Flutter Plugins (`apps/nexus_app/pubspec.yaml`)
- `flutter_rust_bridge: 2.13.0` (MIT)
- `pdfrx: ^2.2.24` (MIT + PDFium BSD/Apache-2.0)
- `video_player: ^2.11.1` (BSD-3-Clause)
- `video_player_win: ^3.3.2` (MIT — Windows Media Foundation; zero GPL/AGPL)

---

## 7. Verified Performance & Security Results

### Stage 10 `--release` Benchmarks ([STAGE10_PERF_REPORT.md](benchmarks/STAGE10_PERF_REPORT.md))
Host: Windows 11 `26H2` (`windows-x64`), Intel `i7-9750H`, `x86_64-pc-windows-gnullvm`, `CARGO_TARGET_DIR=C:\nexus-bench\target`.

| Benchmark | Metric | Target Budget | Measured (`S10-P10.1-01`) | Status |
|---|---|---:|---:|---|
| `search_bench` (10k RAM / 2k facet) | Bulk ingest throughput | `> 25k docs/s` | **`80,650.5 docs/s`** (`0.124s`) | PASS |
| `search_bench` | BM25 p50 / p95 / p99 | `p95 < 100 ms` | **`0.577 / 0.767 / 1.163 ms`** | PASS |
| `search_bench` | Fuzzy typo-1 p95 | `< 50 ms` | **`0.118 ms`** | PASS |
| `search_bench` | Rebuild from SQLite (2k) | *(reference)* | **`64.70 ms`** | PASS |
| `search_bench` | Faceted `search_page` p50 / p95 | `p95 < 150 ms` | **`1.776 / 2.331 ms`** | PASS |
| `vector_bench` (`10k × 384-dim i8`) | Ingest throughput | *(reference)* | **`351,992.5 vecs/s`** (`0.028s`) | PASS |
| `vector_bench` | Shard size / save / load+verify | *(reference)* | **`4,091,336 B` · `25.35 / 20.81 ms`** | PASS |
| `vector_bench` | Search p50 / p95 / p99 | `p95 < 100 ms` | **`2.007 / 2.276 / 3.190 ms`** | PASS |
| `vector_bench` | `recall@10` | *(high recall)* | **`0.9750`** | PASS |

### Security & Quality Gates ([STAGE10_AUDIT_AND_STRESS_REPORT.md](security/STAGE10_AUDIT_AND_STRESS_REPORT.md))
- `cargo audit`: **`0` vulnerabilities** (`278` dependencies vs `1,683` advisories at `S10-P10.2-01`).
- `cargo deny check`: exit **`0`** (`advisories ok, bans ok, licenses ok, sources ok`; re-verified after `flate2` in `GA-05`; warn-only notice on transitive `allo-isolate 0.1.27` missing SPDX header).
- `CORE_UNSAFE_HITS=0` across all 20 core crates.
- `malformed_inputs_stress`: `1/1` (`365 × 10` malformed/random inputs with zero panics).
- `security_attack_suite`: `4/4` (path traversal, cross-platform ADS `:`, zip-slip/zip-bomb, macros/XXE, banned codecs, prompt injection, untrusted workflow triggers, SSRF/unauthorized egress, revoked device sync).
- `e2e_acceptance`: `1/1` (full storage → index → search → preview → edit → recover → organize → posture lifecycle).

### Local Windows Release Artifacts (Measured at `HEAD = a5c5fd2`)
- **Executable & DLLs**: `apps/nexus_app/build/windows/x64/runner/Release/`
  - `flutter_windows.dll` (`17.65 MB`), `nexus_frb_glue.dll` (`9.66 MB`), `pdfium.dll` (`5.52 MB`), `video_player_win_plugin.dll` (`0.17 MB`), `url_launcher_windows_plugin.dll` (`0.09 MB`), `dartjni.dll` (`0.06 MB`), plus Release VC++ CRTs (`msvcp140*.dll`, `vcruntime140*.dll`, `concrt140.dll` — zero `*D.dll` debug CRTs).
- **Installer (unsigned local build)**: `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe` (`16,769,512 B` / `15.99 MB`, SHA-256 `91FDBDEA15F2C7C8C99EE037E9A5B0D5BF5853FB29B62EE64E7C21B26A1571F9`).

> **Unmeasured / Provisional**: 500k–1M real-disk corpora, 10 GB / 100 GB media benchmarks (`ENV-01`), formal cold/warm Flutter AOT startup & 60 FPS frame-timing profiling, local LLM tokens/sec, OCR CER, STT WER, and live cross-OS native runs on Linux/macOS/Android/iOS.

---

## 8. Developer Setup, Build, Codegen & Verification Guide

> Always keep `CARGO_TARGET_DIR` off `I:` (`I:` has limited free space; use `C:\nexus-bench\target` for MinGW/dev and `C:\nexus-bench\target-msvc` for MSVC Release DLL builds).

### A. Rust Workspace Checks & Audits
```powershell
$env:CARGO_TARGET_DIR = 'C:\nexus-bench\target'
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo check -p nexus-kernel -p nexus-domain -p nexus-events --target wasm32-unknown-unknown
cargo audit
cargo deny check
```

### B. Regenerating `flutter_rust_bridge` `2.13.0` Bindings (Windows MSVC Recipe)
> **Important:** Passing LLVM-MinGW UCRT `include` breaks `stdlib.h` parsing and `zstd-sys`/`libsqlite3-sys`. Use MSVC + LLVM clang `23` built-in headers so `ffigen` finds `stdbool.h` with **0 warnings** while `cl.exe` ignores `C_INCLUDE_PATH`.

```powershell
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-msvc'
$env:LIBCLANG_PATH    = 'C:\Program Files\LLVM\bin'
$env:C_INCLUDE_PATH   = 'C:\Program Files\LLVM\lib\clang\23\include'
$env:CPATH            = $env:C_INCLUDE_PATH
$env:CARGO_TARGET_DIR = 'C:\nexus-bench\target-msvc'
flutter_rust_bridge_codegen generate
```

### C. Building Native MSVC `nexus_frb_glue.dll` & Windows x64 Release + Installer
> Keep `crates/nexus-frb-glue/Cargo.toml` at `crate-type = ["rlib"]` for MinGW `cargo test` compatibility; build the DLL with `--crate-type cdylib`:

```powershell
# 1. Build Release DLL
$env:CARGO_TARGET_DIR = 'C:\nexus-bench\target-msvc'
cargo +stable-x86_64-pc-windows-msvc rustc --release -p nexus-frb-glue --lib --crate-type cdylib

# 2. Test, analyze & build Flutter Windows Release
Set-Location apps/nexus_app
flutter analyze
flutter test -r expanded
flutter build windows --release

# 3. Copy nexus_frb_glue.dll next to nexus_app.exe
Copy-Item 'C:\nexus-bench\target-msvc\release\nexus_frb_glue.dll' `
          'build\windows\x64\runner\Release\nexus_frb_glue.dll' -Force

# 4. Build local unsigned Inno Setup installer (optional)
& 'C:\Users\daya\AppData\Local\Programs\Inno Setup 6\ISCC.exe' `
  '/O C:\nexus-bench\out' 'windows\installer\nexus.iss'
```

### D. Building Web/PWA Release
```powershell
Set-Location apps/nexus_app
flutter build web --release
```
*(Note: `flutter build web --release` was last verified in `GA-09` prior to the `GA-09b/c` polish; re-run before deploying Web artifacts.)*

### E. Using the Windows Desktop App End-to-End
1. Launch `apps/nexus_app/build/windows/x64/runner/Release/nexus_app.exe` (or install via the local Inno Setup `.exe`). On startup, `bridge_bootstrap_io.dart` automatically initializes `%LOCALAPPDATA%\NEXUS` (SQLite DB + Tantivy index).
2. Open **Browse** → click **Add Folder Root** (or pick a quick-select folder like `Downloads` / `Documents`). NEXUS indexes files in place, flushes the Tantivy outbox, and ingests factual file metadata into the Knowledge Graph.
3. Click any file in **Search**, **Browse**, or **Documents / Images / Videos / Audio** to open the **full-window Preview/Reader**:
   - **PDFs**: Full visual PDFium reader (scroll thumb, jump-to-page, zoom `%`, text search, collapsible Outline, **PDF/Text** toggle).
   - **Images**: Zoomable `InteractiveViewer` (`Image.file`).
   - **Video / Audio**: Windows Media Foundation player (`Space`/`←`/`→`/`M`, loop, speed `0.5×`–`2.0×`, `-10s`/`+10s`/Restart, volume/mute, remaining time, right-click controls toggle).
   - **DOCX / ODT / XLSX / TXT / MD / CSV / TSV**: Safe extracted text preview (via pure-Rust `flate2` or direct UTF-8).
   - Click **Expand/Windowed** or **Focus mode** to maximize viewing area, or **Open externally** (executables/scripts blocked).
4. Use **Knowledge Graph**, **Editors**, and **Workflows** via the indexed-file dropdown pickers (no manual `File ID` typing).

---

## 9. Honest Open Items & Pre-GA Blockers

| ID | Category | Current State / Action Needed |
|---|---|---|
| **Code Signing & Tag** | Release Gate | Windows Authenticode, Apple Developer ID + notarization, and Android release keystore are not configured. No `git tag` or GitHub Release exists (`NO-GO` for GA). |
| **`GA-10` / `ENV-05`** | Local AI & Media CLIs | `ollama`, `ffmpeg`, and `whisper-cli` are not installed locally. `LoopbackLlmRunner::ollama_default` (`http://127.0.0.1:11434`) exists in `nexus-ai`, but **AI Workspace** UI is not yet wired to it. |
| **`DEBT-017`** | Security | Live SQLite page encryption (`SQLCipher`/`sqlite3mc`) remains open ([ADR-006](adr/ADR-006-SQLITE-AT-REST-ENCRYPTION.md)); `NXBK` encrypted snapshot export/verify is implemented (`GA-03`/`GA-04`). |
| **`DEBT-020`** | Sync & Plugins | Self-hosted WAN TLS/QUIC sync relay server (`DiskRelay` is local-only) and WASM plugin sandbox (`wasmtime`) remain open. |
| **`SEC-003`** | Supply Chain | GitHub Actions `uses:` references are tag-pinned rather than 40-char commit SHAs. |
| **`ENV-03`** | Local SDKs | Android `cmdline-tools` / full SDK missing locally (`flutter doctor -v` flags 1 category). |
| **`ENV-04`** | GitHub CLI Auth | `gh` CLI `2.108.0` is installed, not yet logged in (`gh auth login` needed to inspect Actions UI from CLI). |
| **`ENV-01`** | Storage | `I:` has ~15.8 GB free; dedicated storage needed for 10 GB / 100 GB real media fixtures and 1M-file benchmarks. |
| **Other Polish** | Quality / A11y / i18n | Nightly Linux `cargo-fuzz`, full ARB multi-language extraction, OS drag-and-drop root ingestion plugin, manual screen-reader (NVDA/VoiceOver/TalkBack) testing, and re-running `flutter build web --release` after `GA-09b/c`. |

---

## 10. Key Documentation & Governance Index

- **Tracking Registers**: [ROADMAP.md](../ROADMAP.md) · [TODO.md](../TODO.md) · [CHANGELOG.md](../CHANGELOG.md) · [PROJECT_STATUS.md](PROJECT_STATUS.md) · [GAP_ANALYSIS.md](GAP_ANALYSIS.md) · [REQUIREMENT_TRACEABILITY.md](REQUIREMENT_TRACEABILITY.md) · [IMPLEMENTATION_REGISTER.md](IMPLEMENTATION_REGISTER.md) · [TEST_EVIDENCE.md](TEST_EVIDENCE.md) · [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md)
- **Architecture & ADRs**: [SYSTEM_ARCHITECTURE.md](architecture/SYSTEM_ARCHITECTURE.md) · [API_BRIDGE_CONTRACTS.md](architecture/API_BRIDGE_CONTRACTS.md) · [DATABASE_AND_INDEXING_SPEC.md](architecture/DATABASE_AND_INDEXING_SPEC.md) · [SECURITY_PRIVACY_SYNC_SPEC.md](architecture/SECURITY_PRIVACY_SYNC_SPEC.md) · [ADAPTIVE_UI_DESIGN_SPEC.md](architecture/ADAPTIVE_UI_DESIGN_SPEC.md) · [BENCHMARK_BUDGETS.md](architecture/BENCHMARK_BUDGETS.md) · [BRIDGE_SETUP_NOTES.md](architecture/BRIDGE_SETUP_NOTES.md) · [WEB_PWA_DEPLOYMENT.md](architecture/WEB_PWA_DEPLOYMENT.md)
- **Verification & Release**: [STAGE10_PERF_REPORT.md](benchmarks/STAGE10_PERF_REPORT.md) · [STAGE10_AUDIT_AND_STRESS_REPORT.md](security/STAGE10_AUDIT_AND_STRESS_REPORT.md) · [STAGE10_ACCEPTANCE_REPORT.md](STAGE10_ACCEPTANCE_REPORT.md) · [S11_DISTRIBUTION_AUDIT.md](release/S11_DISTRIBUTION_AUDIT.md) · [S11_RELEASE_READINESS.md](release/S11_RELEASE_READINESS.md)
- **Platform Validations**: [DESKTOP_VALIDATION_S9.md](platform/DESKTOP_VALIDATION_S9.md) · [MOBILE_WEB_VALIDATION_S9.md](platform/MOBILE_WEB_VALIDATION_S9.md) · [UX_A11Y_VALIDATION_S9.md](platform/UX_A11Y_VALIDATION_S9.md)
- **Governance & CI**: [README.md](../README.md) · [ONBOARDING.md](ONBOARDING.md) · [LICENSE](../LICENSE) · [deny.toml](../deny.toml) · [CONTRIBUTING.md](../CONTRIBUTING.md) · [SECURITY.md](../SECURITY.md) · [GITHUB_POLICIES.md](engineering/GITHUB_POLICIES.md) · [AGENTS_REGISTRY.md](engineering/AGENTS_REGISTRY.md)
