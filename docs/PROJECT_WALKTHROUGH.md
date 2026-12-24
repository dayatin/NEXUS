# NEXUS — Comprehensive Project Walkthrough

**Document ID**: `NEXUS-WALK-001`  
**Updated**: 2026-12-24  
**Repository**: `https://github.com/dayatin/NEXUS.git` (`main` at commit `d86a41c`, **155 commits**, pushed)  
**Version**: `0.1.0` (`pubspec.yaml` `0.1.0+1`; **no Git tag / no GitHub Release published**)  
**License**: **Apache License, Version 2.0** ([LICENSE](../LICENSE), inherited by `21/21` crates; zero AGPL MuPDF, zero GPL FFmpeg `libx264`/`libx265`, zero `libfdk_aac` per `NFR-LIC-01`; `blessing` + `WTFPL` permitted for SQLite/LibTomCrypt inside `sqlcipher-src`)  
**Transformation Tracker**: **`72 / 73`** subphases **`[x] VALIDATED`** across **Stages 1–17** (remaining: `17.1.2` implemented & pushed — awaiting final CI matrix confirmation)

---

## 1. Executive Summary & Live Verified Metrics

**NEXUS** is a universal, privacy-first, offline-first file intelligence platform designed to discover, index, understand, search, preview, read, play, edit, organize, automate, and optionally E2E-sync files **while preserving their original locations** across Windows, Linux, macOS, Android, iOS, and Web/PWA.

Starting from the **Master Recovery Roadmap v2 (Stages 0–11)** and **pre-GA hardening (`GA-01`–`GA-09`)**, NEXUS has since completed **Stages 1–17** of [TRANSFORMATION_STATUS.md](TRANSFORMATION_STATUS.md), adding:
- **Adaptive Gallery-First Shell** (slide-out 6-space drawer, zero distracting pinned tabs on launch, mobile decluttering, consolidated **Files** view)
- **Universal Multimodal Spotlight Search (`Ctrl/Cmd+K`)** fusing Tantivy BM25/fuzzy + 3 `i8` quantized `NXV1` vector shards (`text_semantic`, `visual_semantic`, `audio_event`) + SQLite substring fallback + quick presets (**Invoices**, **WhatsApp**, **Offline Drives**)
- **Pure-Rust EXIF Parser & `<50 ms` Gallery Timeline** (SQLite v3 `media_metadata` cache, single-query `LEFT JOIN` delivering **`5.00 ms` / 2,000 rows** in `--release`)
- **Real Offline On-Device Android AI** (bundled ML Kit OCR + image labeling, default-OFF, persisted as `untrusted: true` chunks with `On-Device Label` / `OCR Text` badges)
- **Zero-GPL Cross-Platform Video Posters & 4-Keyframe Storyboards** (Android `MediaMetadataRetriever`, Windows `IMFSourceReader` + WIC, macOS `AVAssetImageGenerator`)
- **Actionable Smart Cleanup (`Free Up Space`)** (pure-Rust Laplacian-variance blur & screenshot heuristics, `>500 MiB` videos, exact SHA-256 + `dHash` duplicates, approval-gated `RecycleBin` cleanup, `Bin` tab & lossless restore)
- **Zero-Move Privacy** (`.nomedia` + user-hidden folders, plus migration v4 **`locked_folders`** using salted Argon2id + constant-time compare + Android `BiometricPrompt` — zero file moves)
- **Live SQLCipher At-Rest Encryption (`DEBT-017`)** (`rusqlite/bundled-sqlcipher-vendored-openssl`, atomic `sqlcipher_export` plaintext→encrypted migration with `.plaintext.bak` rollback, honest `SecurityPostureDto.sqlite_at_rest_encrypted`)

### Live Repository Metrics (`HEAD = d86a41c`)

| Metric | Live Verified Value | Verification Basis |
|---|---|---|
| Git commits on `main` | **155** (`HEAD` = `d86a41c`) | `git rev-list --count HEAD` |
| Rust workspace crates | **21** (`20` core acyclic DAG crates + `1` isolated FRB shim `nexus-frb-glue`) | `crates/*` (`21/21` at `0.1.0`, `Apache-2.0`) |
| Rust `.rs` files / non-empty LOC | **150** files · **42,598** LOC | Live scan of `crates/` |
| Rust integration test suites | **44** `tests/*.rs` files (+ inline unit tests) | Live scan of `crates/*/tests/` |
| Rust workspace test baseline (`16.1.2`) | **`182 / 182` passed** across **`86` harnesses** (`0` failed, `0` ignored) | `cargo test --workspace` *(pre-SQLCipher)* + `nexus-storage` **`10 / 10`** *(with SQLCipher)* |
| SQLite schema version / tables | **v4** · **21 tables** (`0001`–`0004`) | `crates/nexus-storage/migrations/` |
| FRB `2.13.0` exported functions | **98** `pub fn` wrappers (`catch_unwind` panic-contained) | `crates/nexus-frb-glue/src/api.rs` |
| Flutter Dart `lib/` files / LOC | **102** `.dart` files · **36,340** LOC | Live scan of `apps/nexus_app/lib/` |
| Flutter Dart `test/` files / LOC | **58** `.dart` files · **8,567** LOC (**`147 / 147`** passing, `flutter analyze`: **`0`** issues) | `16.1.2` full suite |
| Accepted ADRs | **6** (`ADR-001`–`ADR-006`) | `docs/adr/` |
| GitHub Actions workflows | **5** (`ci`, `security-audit`, `build-matrix`, `performance`, `release`) | `.github/workflows/` |
| Workspace engineering skills | **20** (12 domain + 8 `nexus-wf-*` runbooks) + 4 scoped `AGENTS.md` files | `.agents/skills/` |
| `unsafe` code in 20 core Rust crates | **0 hits** (`unsafe_code = "forbid"`; FRB `unsafe` isolated only in `nexus-frb-glue`) | `16.1.2` static audit |
| `cargo deny check` | **`advisories ok, bans ok, licenses ok, sources ok`** (exit `0`) | Re-verified after SQLCipher + OpenSSL in `17.1.2` |
| Windows MSVC Release DLL (`16.2.1`) | **`11,633,152` B** (`98` exports) · SHA-256 `5CA841DBF0776048DF6CE79783A08DE79A723CB62E8459F87F60F3C529E1FFC7` | `C:\nexus-bench\target-msvc\release\nexus_frb_glue.dll` |
| Local unsigned Windows installer (`16.2.1`) | **`17,417,774` B (`16.61 MiB`)** · SHA-256 `2306962297DD26C336D1D17E8F48512BA17F0D5067E70FDB9CE0699BE3D6C844` | `C:\nexus-bench\out\nexus-windows-x64-0.1.0-local-setup.exe` |

> **Honesty note:** Pre-existing Windows installer was built before `17.1.2` SQLCipher was enabled (`HEAD = 37b14e9`); re-building the Windows DLL/installer with SQLCipher + OpenSSL 3.6.3 happens in CI or after local release rebuild. Live Android/macOS/iOS/Linux builds run on GitHub Actions runners and physical hardware.

---

## 2. System Architecture

NEXUS enforces a **20-module acyclic Rust DAG** (`ADR-001`) behind a single isolated `flutter_rust_bridge` `2.13.0` leaf shim (`nexus-frb-glue`, `ADR-002`).

```mermaid
flowchart TD
    subgraph UI["Flutter Material 3 Adaptive Client (102 lib files · 3 Breakpoints)"]
        SHELL["AdaptiveShell (Slide-out 6-Space Drawer) · GalleryHubView (Landing)"]
        SEARCH_UI["CommandPalette Spotlight (Ctrl+K) · Scope Pills · Split Preview"]
        VIEWERS["NexusPreviewSheet · PdfReaderView · MediaPlayerView · LocalImageView"]
        STUDIO["Storage Studio (Overview · Free Up Space · Duplicates · Size Explorer · Drives · Bin)"]
        AI_UI["AI Workspace (RAG + Citations) · Knowledge Graph · Smart Lenses · Time Machine"]
        PRIV["HiddenFolders (.nomedia) · LockedFolders (PIN / Biometric)"]
    end

    UI -->|"NexusEngineRepository + typed DTOs"| GLUE["nexus-frb-glue (98 pub fn · catch_unwind)"]
    GLUE -->|"auto open_engine() on %LOCALAPPDATA%/NEXUS"| API["Layer 5: nexus-api (EngineSession · slice2 · slice3 · mcp_server)"]

    API --> L4["Layer 4: ai · knowledge · editor · sync · workflows · plugins"]
    API --> L3["Layer 3: search · semantic · documents · media"]
    API --> L2["Layer 2: filesystem · metadata · indexer (+ notify 9.0)"]

    L4 --> L3
    L4 --> L2
    L3 --> L1["Layer 1: crypto (NXE1/NXBK) · storage (SQLCipher WAL, 21 tables) · jobs"]
    L2 --> L1
    L1 --> L0["Layer 0 (wasm32-clean): kernel · domain · events"]

    API --> TANTIVY["Tantivy 0.27 Secondary Index"]
    L3 --> SHARDS["3 NXV1 i8 Vector Shards (text · visual · audio_event)"]
    API --> SQLITE["SQLite / SQLCipher WAL (21 tables · Migrations v1–v4)"]
    UI -.->|"MethodChannel dev.nexus.nexus_app/platform"| NATIVE["Android (ML Kit, BiometricPrompt, MediaMetadataRetriever) · Windows (MF+WIC) · macOS (AVFoundation)"]
```

### Core Product & Security Invariants (`AGENTS.md`)
1. **Original file locations preserved**: NEXUS indexes files in place; it never moves, locks on disk, or silently modifies user originals. Even **Hide** and **Lock** are pure metadata gates.
2. **Offline-first & default-OFF egress**: Cloud AI, sync, telemetry, and local model downloads require explicit opt-in (`consent_grants`).
3. **Untrusted content isolation (`FR-AI-07`)**: Files, filenames, OCR text, ML labels, transcripts, and archives are tagged `untrusted: true` — never executed as shell commands, macros, JS, or workflow actions (`EC-16`).
4. **Root containment & path safety**: Rejects `..`, drive/root escapes, `\0`, Windows reserved device names, symlink/junction escapes, zip-slip, zip-bombs (`EC-09`), and cross-platform ADS colons (`:`).
5. **Non-CRDT binary sync safety (`EC-17`)**: Client-side E2E encryption (`XChaCha20-Poly1305` + positional AAD + Ed25519 manifests); binary files write explicit conflict copies rather than attempting CRDT merges.
6. **Clean licensing (`NFR-LIC-01`)**: `Apache-2.0` workspace; zero AGPL MuPDF, GPL FFmpeg (`libx264`/`libx265`), or `libfdk_aac`.

### Accepted ADRs (`docs/adr/`)
- [ADR-001](adr/ADR-001-modular-monolith-and-20-modules.md): Modular monolith & 20-module acyclic DAG.
- [ADR-002](adr/ADR-002-flutter-rust-bridge-contract.md): `flutter_rust_bridge` stable `2.x` leaf shim contract.
- [ADR-003](adr/ADR-003-canonical-sqlite-and-tantivy-search.md): Canonical SQLite WAL + rebuildable Tantivy secondary index.
- [ADR-004](adr/ADR-004-permission-aware-quantized-vector-search.md): Permission-aware `i8` scalar-quantized vector search (`NXV1`).
- [ADR-005](adr/ADR-005-provider-neutral-ai-and-media-licensing.md): Provider-neutral AI, safe editing & `NFR-LIC-01` media licensing.
- [ADR-006](adr/ADR-006-SQLITE-AT-REST-ENCRYPTION.md): SQLite at-rest encryption — Option A (`NXBK` v1 snapshots, `GA-03`/`GA-04`) + Option B (live SQLCipher page encryption, implemented in `17.1.2`).

---

## 3. SQLite Canonical Schema (v4 — 21 Tables)

Migrations in `crates/nexus-storage/migrations/` run idempotently inside per-migration transactions:

| Migration | Tables Added | Purpose |
|---|---|---|
| `0001_initial_schema.sql` | `storage_roots`, `files`, `file_identities`, `file_hashes`, `tags`, `file_tags`, `collections`, `chunks`, `kg_entities`, `kg_edges`, `jobs`, `edit_sessions`, `consent_grants`, `audit_log`, `sync_devices`, `sync_state`, `search_outbox`, `schema_migrations` (`18`) | Core catalog, identity persistence across rename/move, tags/smart collections, multimodal/OCR chunks (`CHECK modality IN ('text','ocr','transcript','image','video_scene')`), knowledge graph projections, persistent opt-in consent, append-only audit log, outbox |
| `0002_hidden_folders.sql` | `hidden_folders` (`19`) | Zero-move user-hidden folders & `.nomedia` exclusion tracking (`Subphase 11.2.1`) |
| `0003_media_metadata.sql` | `media_metadata` (`20`) | Cached image dimensions, video duration, EXIF capture date, camera make/model/lens, orientation, GPS lat/lon — keyed by `(size_bytes, mtime_ms)` freshness (`Subphase 12.1.1`) |
| `0004_locked_folders.sql` | `locked_folders` (`21`) | Zero-move PIN-locked folders storing salted **Argon2id** hash + salt only (never plaintext PINs; `Subphase 15.2.1`) |

**Live Encryption (`17.1.2`):** `crates/nexus-storage/src/encryption.rs` provides `NexusStore::open_encrypted`, `is_plaintext_sqlite_file`, and `migrate_plaintext_to_encrypted` (atomic `sqlcipher_export` with verified `<db>.plaintext.bak` rollback, zeroized key pragmas, wrong-key fail-closed check).

---

## 4. Rust Workspace Map (21 Crates · 150 `.rs` Files · 42,598 LOC)

| Layer | Crate | `.rs` Files | Key Responsibilities |
|---:|---|---:|---|
| 0 | `nexus-kernel` | 1 | `FileId`, `RootId`, `API_VERSION`, `NexusError`/`NexusErrorCode`, `CancelToken`, `Clock` (`wasm32`-clean) |
| 0 | `nexus-domain` | 1 | `FileRef`, `Citation`/`CitationLocator`, `JobStatus`, `Availability`, `CollectionKind` (`wasm32`-clean) |
| 0 | `nexus-events` | 1 | Typed `DomainEvent`, `EventBus` trait (`wasm32`-clean) |
| 1 | `nexus-crypto` | 9 | `ZeroizeOnDrop` `KeyBytes`, `Argon2id`, `NXE1` `XChaCha20-Poly1305`, Ed25519 identity, `VaultEnvelope`, `NXBK` v1 snapshot |
| 1 | `nexus-storage` | 13 | SQLite/SQLCipher WAL (`rusqlite 0.44`), v1–v4 migrations (`21` tables), `encryption.rs`, `hidden_folders.rs`, `locked_folders.rs`, `media_meta.rs`, analytics, collections, KG, audit |
| 1 | `nexus-jobs` | 3 | Bounded priority `JobScheduler`, pause/resume/cancel, deterministic `evaluate_policy` (disk/RAM/thermal/battery) & multimodal batch planning |
| 2 | `nexus-filesystem` | 8 | Root containment (`path_guard.rs`), volume discovery, safe atomic ops, trash/restore |
| 2 | `nexus-metadata` | 3 | Magic-byte + extension MIME sniffing, streaming cancellable SHA-256 hashing |
| 2 | `nexus-indexer` | 4 | Incremental `index_storage_root` reconciliation (incl. incremental `media_metadata`), live `notify 9.0` watcher, cold-drive retention |
| 3 | `nexus-search` | 4 | Rebuildable Tantivy `0.27` index (BM25, fuzzy typo-1, facets, snippets, syntax sanitization, `On-Device Label`/`OCR Text` badges) |
| 3 | `nexus-documents` | 11 | TXT/MD/CSV/TSV, `EC-09` ZIP guard & preview, pure-Rust `flate2` Office XML extractor, `CliPdfExtractor` (`pdftotext`), deterministic `expiry_radar.rs` |
| 3 | `nexus-media` | 13 | Pure-Rust TIFF/IFD EXIF parser (`exif.rs`), Laplacian-variance blur & screenshot heuristics (`cleanup_heuristics.rs`), `dHash`, waveforms, scene boundaries, header parsers, thumbnail cache planner |
| 3 | `nexus-semantic` | 12 | 3-shard `i8` `NXV1` vector store (`text_semantic`, `visual_semantic`, `audio_event`), calibrated `min_score`, `rrf_fuse`, visual/audio encoder runners |
| 4 | `nexus-ai` | 13 | `ModelRegistry`, `model_packs.rs`, default-OFF `ConsentGatedLlmRunner`, XML nonce prompt-injection firewall + citation verifier, `LoopbackLlmRunner` (Ollama), `nl_view.rs`, `classify_file` |
| 4 | `nexus-knowledge` | 4 | Relational-projection `KnowledgeGraph`, subgraph export, explainable recommendations |
| 4 | `nexus-editor` | 15 | `EditSession` (`EC-11` conflicts), `NXRS` crash recovery, TXT/MD/CSV/TSV golden round-trips, `flate2` Office XML patching, PCM16 WAV export, `NFR-LIC-01` video gate |
| 4 | `nexus-sync` | 8 | Ed25519 `DeviceRegistry` + instant revocation (`EC-18`), binary conflict copies (`EC-17`), chunked AEAD manifests, zero-knowledge `DiskRelay` |
| 4 | `nexus-workflows` | 4 | Allowlisted `WorkflowAction` (`dry_run` + approval gates), `EC-16` untrusted firewall, SQLite `audit_log` |
| 4 | `nexus-plugins` | 4 | Ed25519-signed `PluginManifest` (`API_VERSION`, SPDX, SHA-256), deny-by-default `CapabilityBroker` |
| 5 | `nexus-api` | 16 | `EngineSession` (`engine.rs`, `slice2.rs`, `slice3.rs`), read-only loopback `mcp_server.rs`, multimodal search fusion, Smart Cleanup, Bin restore, hidden/locked folders, `refresh_root_availability` |
| Shim | `nexus-frb-glue` | 3 | Isolated leaf shim (`98` `pub fn` JSON-over-FRB wrappers, `catch_unwind`), `rlib` for dev/tests & `cdylib` for native bundles |

---

## 5. Flutter Client Architecture (`apps/nexus_app/` · 102 `lib/` · 58 `test/`)

### Core Layer (`lib/core/`)
- **`bridge/`**: `bridge_bootstrap{,_io,_web}.dart`, `frb_generated/` (`98` methods), `rust_bridge_json_codec.dart`, `open_external{,_io,_web}.dart` (executable/script guard), `platform_media_actions{,_io,_web}.dart` (print/share), `suggested_folders{,_io,_web}.dart`, `on_device_vision_bridge{,_io,_web}.dart` (Android ML Kit), `biometric_auth_bridge{,_io,_web}.dart` (Android `BiometricPrompt`).
- **`contracts/`**: `nexus_contracts.dart`, `nexus_preview_dto.dart`, `nexus_repository.dart`, `nexus_service_dtos.dart`, `path_formatter.dart`.
- **`navigation/`**: `nexus_destinations.dart` — 6 spaces (**Home**, **Library/Files**, **Storage Studio** w/ **Overview**, **Duplicates**, **Size Explorer**, **Drives**, **Bin**, **Intelligence**, **Automation**, **Settings**).
- **`platform/`**: `platform_profile.dart` — gates desktop-only controls (`Ollama`, `MCP Server`, `Tesseract CLI`) off mobile and moves **Knowledge Graph** / **Workflows** under a collapsible **Advanced** section on compact screens.
- **`theme/`**: `nexus_theme.dart` (layered dark/glass tokens), `theme_controller.dart`.

### Feature Views (`lib/features/`)
- **Shell & Onboarding**: `onboarding/onboarding_wizard_sheet.dart`, `shell/adaptive_shell.dart` (slide-out 6-space drawer, zero permanent rail on launch, `PopScope` back handling), `shell/command_palette.dart` (`Ctrl/Cmd+K` Spotlight with scope pills & split preview).
- **Gallery & Media Hub**: `gallery_hub_view.dart`, `photos_timeline_view.dart` (SQLite EXIF timeline, pull-to-refresh, real `Camera EXIF`/`Has GPS`/`Camera Model` chips, duration pills), `folders_view.dart` (cover collages, long-press **Hide / Ignore** & **Lock folder with PIN**), `favourites_view.dart`, `bin_view.dart`.
- **Storage Studio & Cleanup**: `connected_views.dart` (`NexusStorageView` + Home/Browse/Search/Settings), `duplicate_studio_view.dart`, `size_explorer_view.dart`, `drives_view.dart` (`Offline · Plug in <Drive>` badges + **Refresh Drives** calling `refreshRootAvailability()`).
- **Intelligence & Automation**: `smart_lenses_view.dart`, `knowledge_graph_canvas.dart`, `focus_space_sheet.dart`, `collections_view.dart`, `modality_views.dart`, `automation_views.dart` (**Time Machine** chronological feed + workflows + sync posture), `nexus_view_body.dart`.

### Shared Widgets (`lib/shared/widgets/`)
- **Viewers & Editors**: `nexus_preview_sheet.dart`, `pdf_reader_view{,_io,_web}.dart` (`pdfrx` PDFium + `initialPage` jump), `media_player_view{,_io,_web}.dart` (`video_player` + chapter seeking), `local_image_view{,_io,_web}.dart` (`cacheWidth: 2048`), `media_viewer_overlay.dart` (filmstrip, slideshow, zoom-to-fit, rotate, fullscreen, delete, print, share), `image_edit_studio.dart`, `color_histogram.dart`, `media_info_panel.dart` (EXIF/GPS/Lens), `scan_text_sheet.dart`, `text_diff_modal.dart`.
- **Storyboards & Thumbnails**: `scaled_thumb_image{,_io,_web}.dart`, `thumbnail_cache.dart`, `video_thumb_bridge{,_io,_web}.dart`, `video_storyboard_bridge{,_io,_web}.dart`, `video_storyboard_strip.dart`, `waveform_preview_painter.dart`, `visual_file_card.dart`.
- **Search, Cleanup & Settings Cards**: `search_scope_bar.dart` (**Invoices**, **WhatsApp**, **Offline Drives** presets), `smart_cleanup_card.dart` (**Free Up Space** approval-gated Recycle Bin card), `storage_treemap.dart`, `hidden_folders_settings_card.dart`, `locked_folders_settings_card.dart` (Argon2id PIN modal + biometrics), `on_device_ai_settings_card.dart` (default-OFF batch scanner), `model_packs_settings_card.dart`, `local_mcp_settings_card.dart`, `local_ai_status_button.dart`.

### Native Platform Runners
- **Android** ([MainActivity.kt](../apps/nexus_app/android/app/src/main/kotlin/dev/nexus/nexus_app/MainActivity.kt)): `FlutterFragmentActivity`, `androidx.biometric:biometric:1.1.0` (`authenticateBiometric`), bundled ML Kit (`text-recognition:16.0.1`, `image-labeling:17.0.9` — `analyzeImageOnDevice`), `MediaMetadataRetriever` (`getVideoThumbnail`, `getVideoStoryboard`).
- **Windows** ([video_storyboard_win.cpp](../apps/nexus_app/windows/runner/video_storyboard_win.cpp), [flutter_window.cpp](../apps/nexus_app/windows/runner/flutter_window.cpp)): Built-in Media Foundation (`IMFSourceReader`) + WIC atomic PNG writer (`getVideoThumbnail`, `getVideoStoryboard`), thread-safe `PostMessage` callback queue.
- **macOS** ([MainFlutterWindow.swift](../apps/nexus_app/macos/Runner/MainFlutterWindow.swift)): Built-in Apple `AVAssetImageGenerator` + `NSBitmapImageRep` atomic PNG writer (`getVideoThumbnail`, `getVideoStoryboard`).

---

## 6. Evolution Across Stages 0–17

| Stages | Highlights | Status |
|---|---|---|
| **0–11 (Recovery Baseline)** | Forensic audits, 20-module DAG, SQLite + Tantivy, `NXV1` vectors, safe editors (`flate2` Office XML, WAV PCM), E2E sync (`NXE1`/`DiskRelay`), workflows, plugins, `GA-01`–`GA-09` live Windows Release app (`pdfrx`, `video_player_win`, `NXBK`) | **`VALIDATED`** |
| **1–6 (Transformation)** | Atmospheric glass theme, 6-space shell, onboarding wizard, Spotlight `Ctrl+K`, visual media hub, Duplicate Studio, Size Explorer & treemap, cold-drive ghost catalog, Ollama RAG (`GA-10`), 2D Knowledge Graph, Smart Lenses, NL virtual views, 3-shard multimodal search (`text`/`visual`/`audio_event`), Expiry Radar, Time Machine diff, Opt-in Local MCP | **`35 / 35 VALIDATED`** |
| **7–10 (Gallery & Pro Viewer)** | Gallery-class Photos/Folders Hub, contextual multi-select, Favourites, recoverable Bin, Windows 11 Photos-parity overlay (filmstrip, slideshow, zoom, rotate, delete, print/share, histogram), non-destructive image edit & OCR | **`17 / 17 VALIDATED`** |
| **11 (Android Declutter & Hygiene)** | Mobile gating (`Ollama`/`MCP`/`Tesseract` hidden, `Advanced` group), removed heuristic Smart Categories, renamed mobile `Library` → **Files**, migration v2 `hidden_folders` + `.nomedia` (`22c96bf`, `9a45aa2`, `c11c999`) | **`3 / 3 VALIDATED`** |
| **12 (EXIF & `<50 ms` Gallery)** | Pure-Rust EXIF parser (`exif.rs`), migration v3 `media_metadata`, single-query `LEFT JOIN` (**`5.00 ms` / 2,000 rows** `--release`), pull-to-refresh & real EXIF/GPS/camera filters (`72a0d65`, `966bc9a`, `2ee55b0`) | **`3 / 3 VALIDATED`** |
| **13 (Offline Android AI & Unified Search)** | Bundled ML Kit OCR/labeling (`default-OFF`), `persist_media_annotations_json` (`On-Device Label` / `OCR Text`), **Invoices** / **WhatsApp** / **Offline Drives** Spotlight presets (`d4c73fd`, `0d5276c`, `5d5bdaa`) | **`3 / 3 VALIDATED`** |
| **14 (Zero-GPL Video Storyboards)** | Android `MediaMetadataRetriever` 4-keyframe extractor, `VideoStoryboardStrip` tap-to-seek scrubbing, video duration pills (`ffb8802`, `46f32fd`) | **`2 / 2 VALIDATED`** |
| **15 (Smart Cleanup & Folder Lock)** | Laplacian-variance blur & screenshot heuristics, `>500 MiB` videos, **Free Up Space** approval-gated `RecycleBin` cleanup, Storage Studio **Bin** tab + restore audit, migration v4 Argon2id `locked_folders` + Android `BiometricPrompt` (`19f6cc7`, `0dc7405`, `6fe8cb4`) | **`3 / 3 VALIDATED`** |
| **16 (Cold Drives, Audit & Delivery)** | `refresh_root_availability_json` (`98` FRB exports), `DrivesView` **Refresh Drives**, static audit (`0` `TODO`/`FIXME`/core `unsafe`/mocks), full Rust (`182/182`) & Flutter (`147/147`), release docs + MSVC DLL & installer (`6f7e70f`, `7b2b410`, `37b14e9`) | **`3 / 3 VALIDATED`** |
| **17 (SQLCipher & Desktop Grabbers)** | `DEBT-017` spike (`9444462`), Windows Media Foundation (`185f9f6`), macOS `AVAssetImageGenerator` (`a39f7fc`), live **SQLCipher + vendored OpenSSL** encryption (`96f56de`), Windows CI Perl fix (`080e2ba`), Android NDK `llvm-ranlib` CI fix (`d86a41c`) | **`3 / 4 VALIDATED`** + `17.1.2` `[~] IMPLEMENTED` |

---

## 7. Verified Benchmarks & Test Evidence

| Run | Result | Key Metrics |
|---|---|---|
| `search_bench` (10k RAM / 2k facet, `--release`) | **PASS** | `ingest = 80,650.5 docs/s`, `BM25 p95 = 0.767 ms`, `fuzzy p95 = 0.118 ms`, `rebuild(2k) = 64.70 ms`, `search_page p95 = 2.331 ms` |
| `vector_bench` (`10k × 384-dim i8`, `--release`) | **PASS** | `ingest = 351,992.5 vecs/s`, `shard = 4,091,336 B`, `search p95 = 2.276 ms`, **`recall@10 = 0.9750`** |
| `engine_slice2` 2,000-row timeline (`12.1.2`, `--release`) | **PASS** | **`77.64 ms` → `5.00 ms`** single-query SQL `LEFT JOIN` (**15.5× faster**, **10× under `<50 ms` target**) |
| Full Rust Workspace (`16.1.2`) | **PASS** | `fmt` clean · `clippy --workspace --all-targets -- -D warnings` (`0`) · **`182 / 182`** tests across `86` suites · `cargo deny check` green |
| SQLCipher `nexus-storage` (`17.1.2`) | **PASS** | **`10 / 10`** incl. `encrypted_db_hides_plaintext_rejects_wrong_key_and_migrates` · `cargo deny check` green |
| Full Flutter Suite (`16.1.2`) | **PASS** | `flutter analyze` (`0` issues) · **`147 / 147`** tests |
| Windows MF Storyboard Build (`17.2.1`) | **PASS** | `flutter build windows --release` (`65.9s`), smoke launch `ALIVE=True` loading `MFPlat.DLL`, `MFReadWrite.dll`, `nexus_frb_glue.dll` |

---

## 8. Build, Codegen, CI & Release Recipes

> Keep `CARGO_TARGET_DIR` off `I:` (`I:` has limited free space; use `C:\nexus-bench\target` or `C:\nexus-bench\target-msvc`).

### A. Rust Prerequisites for Live SQLCipher on Windows
- Installed locally: **NASM `3.02`** (`C:\Users\daya\AppData\Local\bin\NASM`) and **Strawberry Perl `5.42.3.2`** (`C:\Strawberry\perl\bin`).
- Always prepend both to `PATH` when compiling `openssl-sys` (or set `OPENSSL_SRC_PERL=C:\Strawberry\perl\bin\perl.exe` so Git MSYS2 Perl is never chosen).

```powershell
$env:PATH = "C:\Users\daya\AppData\Local\bin\NASM;C:\Strawberry\perl\bin;$env:PATH"
$env:OPENSSL_SRC_PERL = "C:\Strawberry\perl\bin\perl.exe"
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-msvc'
$env:CARGO_TARGET_DIR = 'C:\nexus-bench\target-msvc'
cargo test -p nexus-storage
cargo deny check
```

### B. Regenerating `flutter_rust_bridge` `2.13.0` Bindings
```powershell
$env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-msvc'
$env:LIBCLANG_PATH    = 'C:\Program Files\LLVM\bin'
$env:C_INCLUDE_PATH   = 'C:\Program Files\LLVM\lib\clang\23\include'
$env:CARGO_TARGET_DIR = 'C:\nexus-bench\target-msvc'
Set-Location i:\nexus\apps\nexus_app
flutter_rust_bridge_codegen generate
Set-Location i:\nexus
cargo fmt --all
```

### C. Building Windows Release Bundle & Local Unsigned Installer
```powershell
$env:PATH = "C:\Users\daya\AppData\Local\bin\NASM;C:\Strawberry\perl\bin;$env:PATH"
$env:OPENSSL_SRC_PERL = "C:\Strawberry\perl\bin\perl.exe"
$env:CARGO_TARGET_DIR = 'C:\nexus-bench\target-msvc'
cargo +stable-x86_64-pc-windows-msvc rustc --release -p nexus-frb-glue --lib --crate-type cdylib

Set-Location i:\nexus\apps\nexus_app
flutter build windows --release
Copy-Item 'C:\nexus-bench\target-msvc\release\nexus_frb_glue.dll' `
          'build\windows\x64\runner\Release\nexus_frb_glue.dll' -Force

& 'C:\Users\daya\AppData\Local\Programs\Inno Setup 6\ISCC.exe' `
  '/DOutputDir=C:\nexus-bench\out' `
  '/DOutputBaseFilename=nexus-windows-x64-0.1.0-local-setup' `
  'windows\installer\nexus.iss'
```

### D. Cross-Platform CI Notes (`.github/workflows/build-matrix.yml`)
- **Windows (`080e2ba`)**: Pins `OPENSSL_SRC_PERL` & `PERL` to `C:\Strawberry\perl\bin\perl.exe` to bypass Git MSYS2 Perl (which lacks `Locale::Maketext::Simple`), and installs `nasm` / `strawberryperl` via `choco` if absent.
- **Android (`d86a41c`)**: Exports `ANDROID_NDK_ROOT`, prepends `$NDK_BIN` to `PATH`, and sets `RANLIB_<target>=$NDK_BIN/llvm-ranlib` & `RANLIB=$NDK_BIN/llvm-ranlib` so OpenSSL `make install_dev` succeeds under NDK r23+.

---

## 9. Honest Open Items & Next Steps

1. **Re-run GitHub Actions `Platform Build Matrix` on `d86a41c`** to confirm Windows (`080e2ba`), Android `arm64`/`x64` (`d86a41c`), macOS (`17.2.2`), Linux, iOS, and Web all pass with SQLCipher enabled.
2. **Finish `17.1.2` validation**: Run full `cargo test --workspace` with SQLCipher enabled (updating `TRANSFORMATION_STATUS.md` to **`73 / 73`**) and wire passphrase/OS-keystore bootstrap into `openEngine` if enabling encryption by default for new installs.
3. **Physical device verification**: Test Android APK on device for ML Kit OCR/labeling (`13.1.1`), 4-frame video storyboards (`14.1.1`), `BiometricPrompt` (`15.2.1`), real WhatsApp folders (`13.2.1`), and USB/OTG plug-unplug (`16.1.1`).
4. **Windows release refresh**: Rebuild `nexus_frb_glue.dll` + `nexus_app.exe` + Inno Setup installer on `d86a41c` so the local binary picks up `17.2.1` Media Foundation storyboards and `17.1.2` SQLCipher.
5. **GA production prerequisites**: Code signing/notarization/Play keystore, WAN TLS/QUIC sync relay server, WASM plugin sandbox (`wasmtime`), nightly Linux `cargo-fuzz`, full ARB localization, and 40-char SHA-pinned GitHub Actions (`SEC-003`).

---

## 10. Quick Documentation Index

- **Master Trackers**: [TRANSFORMATION_STATUS.md](TRANSFORMATION_STATUS.md) · [ROADMAP.md](../ROADMAP.md) · [CHANGELOG.md](../CHANGELOG.md) · [TODO.md](../TODO.md) · [KNOWN_LIMITATIONS.md](KNOWN_LIMITATIONS.md) · [TEST_EVIDENCE.md](TEST_EVIDENCE.md)
- **Architecture & ADRs**: [SYSTEM_ARCHITECTURE.md](architecture/SYSTEM_ARCHITECTURE.md) · [API_BRIDGE_CONTRACTS.md](architecture/API_BRIDGE_CONTRACTS.md) · [DATABASE_AND_INDEXING_SPEC.md](architecture/DATABASE_AND_INDEXING_SPEC.md) · [ADR-006](adr/ADR-006-SQLITE-AT-REST-ENCRYPTION.md) · [DEBT017_SPIKE.md](stage17/DEBT017_SPIKE.md)
- **Governance & Audits**: [README.md](../README.md) · [LICENSE](../LICENSE) · [deny.toml](../deny.toml) · [STAGE10_ACCEPTANCE_REPORT.md](STAGE10_ACCEPTANCE_REPORT.md) · [S11_RELEASE_READINESS.md](release/S11_RELEASE_READINESS.md)
