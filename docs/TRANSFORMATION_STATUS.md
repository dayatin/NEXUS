# NEXUS — Transformation Execution Status (Stages 1–6)

**Initialized**: 2026-12-22  
**Baseline Commit**: `a5c5fd2` (`main`, 121 commits; uncommitted edit in `docs/PROJECT_WALKTHROUGH.md`)  
**Execution Rule**: Exactly **ONE** subphase per turn. Verify Rust + Flutter gates before marking `[x] VALIDATED`, update this file, and **STOP** for explicit user approval (`Proceed` / `Approved`).

**Status Legend**: `[ ] NOT STARTED` · `[~] IN PROGRESS` · `[x] VALIDATED` · `[!] BLOCKED`

> **Count note:** The master specification refers to "31 Subphases" in prose, while explicitly enumerating **32 subphases** across **6 Stages / 14 Phases**. All **32** enumerated subphases are tracked below so none are dropped.

---

## Stage Summary

| Stage | Name | Phases | Subphases | Validated | Status |
|---|---|---:|---:|---:|---|
| 1 | Futuristic Design System, Shell Consolidation & Visual Onboarding | 2 | 5 | 5 / 5 | `[x] VALIDATED` |
| 2 | Universal Instant Spotlight Search & Scoped Storage Filtering | 2 | 4 | 4 / 4 | `[x] VALIDATED` |
| 3 | Visual Media & Document Hub (Photos, Videos, Audio & Docs Organizer) | 2 | 5 | 5 / 5 | `[x] VALIDATED` |
| 4 | Storage Studio — Duplicate Finder, Size Explorer & Cold-Drive Ghost Index | 3 | 6 | 6 / 6 | `[x] VALIDATED` |
| 5 | Local AI Core (`GA-10`), Cited RAG & Interactive Spatial Knowledge Graph | 2 | 5 | 5 / 5 | `[x] VALIDATED` |
| 6 | Futuristic Autonomous Intelligence — Smart Lenses, Multimodal Search, Expiry Radar & Local MCP | 3 | 7 | 7 / 7 | `[x] VALIDATED` |
| **Total** | | **14** | **32** | **32 / 32** | **`[x] VALIDATED`** |

---

## Detailed Subphase Ledger

### STAGE 1: Futuristic Design System, Shell Consolidation & Visual Onboarding

#### Phase 1.1: Atmospheric Design System & De-Jargoning
- `[x] VALIDATED` **1.1.1** — Layered Dark/Glass Theme & Typography (`nexus_theme.dart`, `nexus_glass_card.dart`, `theme_and_glass_test.dart`)
- `[x] VALIDATED` **1.1.2** — Zero Developer Leakage & Friendly Root Labels (`connected_views.dart`, `modality_views.dart`, `automation_views.dart`, `path_formatter.dart`, `path_formatter_test.dart`)
- `[x] VALIDATED` **1.1.3** — Consolidated 6-Space Adaptive Shell (`nexus_destinations.dart`, `adaptive_shell.dart`, `nexus_view_body.dart`, `adaptive_shell_test.dart`)

#### Phase 1.2: Visual Drive/Folder Onboarding & Hero Bento Home
- `[x] VALIDATED` **1.2.1** — Interactive Drive & Folder Onboarding Wizard (expose `list_volumes_json` in `nexus-frb-glue` + FRB codegen + `onboarding_wizard_sheet.dart`)
- `[x] VALIDATED` **1.2.2** — Hero Intent Bar & Dynamic Bento Home Dashboard (`connected_views.dart`)

---

### STAGE 2: Universal Instant Spotlight Search & Scoped Storage Filtering

#### Phase 2.1: Multi-Root & Drive-Scoped Search Pipeline
- `[x] VALIDATED` **2.1.1** — Scoped Search API & FRB Contract (`ScopedSearchQuery`, `scoped_search_json`, DTOs, `engine_slice2.rs` tests)
- `[x] VALIDATED` **2.1.2** — Global Spotlight Overlay (`Ctrl/Cmd+K`) (`command_palette.dart`, `80ms` debounce, keyboard nav)

#### Phase 2.2: Scope Pills & Split-Pane Instant Preview
- `[x] VALIDATED` **2.2.1** — Interactive Scope & Facet Pills (`search_scope_bar.dart`, mounted in Spotlight & Library)
- `[x] VALIDATED` **2.2.2** — Split-Pane Hover/Keyboard Preview (desktop `>900px` split panel, `spotlight_search_test.dart`)

---

### STAGE 3: Visual Media & Document Hub (Photos, Videos, Audio & Docs Organizer)

#### Phase 3.1: High-Speed Thumbnail & Keyframe Engine
- `[x] VALIDATED` **3.1.1** — Local Thumbnail & Cover Cache Pipeline (`crates/nexus-media/src/thumbs.rs`, `get_or_generate_thumbnail`, `%LOCALAPPDATA%\NEXUS\thumbs\`)
- `[x] VALIDATED` **3.1.2** — Visual Card Grid & Virtualized Scrolling (`visual_file_card.dart`, `GridView.builder` + infinite scroll in `modality_views.dart`)

#### Phase 3.2: Photos, Videos & Audio Organizer
- `[x] VALIDATED` **3.2.1** — Photos Masonry Timeline & EXIF Organizer (`list_media_timeline_json`, `photos_timeline_view.dart`)
- `[x] VALIDATED` **3.2.2** — Video Chapter Strips & Audio Waveform Cards (`get_media_intelligence_json`, `WaveformPreviewPainter`)
- `[x] VALIDATED` **3.2.3** — Virtual Smart Albums & Zero-Move Multi-Tagging (`collections_view.dart`, 4-tile collages, tag/album slide-over)

---

### STAGE 4: Storage Studio — Duplicate Finder, Size Explorer & Cold-Drive Ghost Index

#### Phase 4.1: Exact & Visual Duplicate Studio
- `[x] VALIDATED` **4.1.1** — Unified Exact (SHA-256) + Visual (`dHash`) Duplicate API (`list_duplicate_clusters`, `list_duplicate_clusters_json`)
- `[x] VALIDATED` **4.1.2** — Side-by-Side Duplicate Studio UI (`duplicate_studio_view.dart`, smart selection presets, reclaimable bar)
- `[x] VALIDATED` **4.1.3** — Approval-Gated Safe Cleanup & Audit Trail (`execute_approved_cleanup`, `RecycleBin` / `PermanentDelete`, `audit_log`, `engine_slice3.rs` tests)

#### Phase 4.2: Large / Small Files Finder & Interactive Treemap
- `[x] VALIDATED` **4.2.1** — Smart Size Explorer & Presets (`size_explorer_view.dart`, `>1 GB`, `100 MB–1 GB`, `<10 KB`, `0-Byte`, `Stale >1 Year`)
- `[x] VALIDATED` **4.2.2** — Interactive Drill-Down Storage Treemap (`storage_treemap.dart`, squarified `CustomPainter` + click hit-testing)

#### Phase 4.3: Offline External Drive Ghost Index
- `[x] VALIDATED` **4.3.1** — Persistent Cold-Storage Catalog (`Availability::Offline` retention in `nexus-indexer`, ghost badge & disabled `Open External` in Flutter)

---

### STAGE 5: Local AI Core (`GA-10`), Cited RAG & Interactive Spatial Knowledge Graph

#### Phase 5.1: Local Ollama RAG & Cited Intent Bar (`GA-10`)
- `[x] VALIDATED` **5.1.1** — Wire `LoopbackLlmRunner` + `rrf_fuse` Hybrid RAG (`ask_library_rag_json`, `check_local_ai_health_json`)
- `[x] VALIDATED` **5.1.2** — Streaming Cited AI Workspace & Home Ask Mode (`AiWorkspaceView`, clickable citation pills, Home Ask toggle)
- `[x] VALIDATED` **5.1.3** — Local Model Health & Graceful Offline Fallback (top-bar popover, installed models dropdown, honest offline setup card)

#### Phase 5.2: Interactive 2D Spatial Knowledge Graph & Focus Spaces
- `[x] VALIDATED` **5.2.1** — Force-Directed 2D Graph Canvas (`get_knowledge_graph_subgraph_json`, `knowledge_graph_canvas.dart`)
- `[x] VALIDATED` **5.2.2** — Floating Node Preview & 1-Click Focus Spaces (right glass drawer, split-screen workspace w/ top 5 related files)

---

### STAGE 6: Futuristic Autonomous Intelligence — Smart Lenses, Multimodal Search, Expiry Radar & Local MCP

#### Phase 6.1: Ambient Smart Lenses & Natural-Language Virtual Views
- `[x] VALIDATED` **6.1.1** — Ambient Smart Lenses (`classify_file` auto-tagging, `smart_lenses_view.dart`)
- `[x] VALIDATED` **6.1.2** — Natural-Language Virtual View Builder (`parse_nl_virtual_view`, `save_nl_virtual_view`, `CollectionKind::Smart`, Save button in Spotlight & Smart Lenses, `nl_virtual_view_test.dart`)

#### Phase 6.2: Multimodal Temporal/Visual Search, Expiry Radar & Time Machine
- `[x] VALIDATED` **6.2.1** — Spoken-Word (Audio/Video) & Visual OCR Search (`check_multimodal_tools_json`, `index_file_multimodal_json`, `evaluate_policy` + `JobScheduler`, Tantivy `matched_timestamp_ms`, `MediaPlayerView.initialPosition`, Spotlight jump badge)
- `[x] VALIDATED` **6.2.2** — Local Document Expiry & Action Radar (`crates/nexus-documents/src/expiry_radar.rs`, SQLite `expiry_findings`, `scan_expiry_radar_json`, `list_expiry_findings_json`, Home **"Upcoming & Actionable"** Bento card)
- `[x] VALIDATED` **6.2.3** — Live "Time Machine" Activity Feed & Semantic Diff (`ActivityView` grouped Today/Yesterday/This Week/Earlier feed, category chips, `text_diff_modal.dart`, `time_machine_diff_test.dart`)

#### Phase 6.3: Review-First Magic Rules & Opt-In Local MCP Server
- `[x] VALIDATED` **6.3.1** — Plain-English Magic Rules with Visual Dry-Run (`WorkflowsView` rule builder, mandatory dry-run gate, reversible `attachTag` + 1-click `detachTag` undo, `magic_rules_test.dart`)
- `[x] VALIDATED` **6.3.2** — Consent-Gated Local MCP Server (`crates/nexus-api/src/mcp_server.rs`, loopback `127.0.0.1` JSON-RPC, default-OFF, explicit root allowlist, Settings → Local AI & MCP card, `mcp_server_integration.rs`, `local_mcp_settings_test.dart`)

---

## Repo Readiness Check (2026-12-22)

- **Git**: `HEAD = a5c5fd2` (`main`); 1 uncommitted doc edit (`M docs/PROJECT_WALKTHROUGH.md`).
- **Rust API (`crates/nexus-api/src/`)**: `engine.rs`, `lib.rs`, `slice2.rs`, `slice3.rs`. Note: `EngineSession::list_volumes()` already exists at `engine.rs:310`.
- **FRB Glue (`crates/nexus-frb-glue/src/api.rs`)**: `57` `pub fn` exports. `list_volumes_json` is **not yet exposed** (will be added in Subphase **1.2.1**).
- **Flutter UI (`apps/nexus_app/lib/`)**: `nexus_theme.dart` currently uses flat `ColorScheme.fromSeed` + `outlineVariant` borders; `nexus_destinations.dart` has `16` destinations across `4` groups (ready for Stage 1 refactor).
- **Toolchains on PATH**:
  - `cargo`, `rustc`, `flutter`, `flutter_rust_bridge_codegen`: **OK**
  - `C:\nexus-bench\target`, `C:\nexus-bench\target-msvc`, `C:\Program Files\LLVM\lib\clang\23\include\stdbool.h`: **OK**
  - `pdftotext`, `tesseract`, `gh`: reported `MISSING` in this shell's default `PATH` (check install directories when needed for Stage 6 / CLI checks).
  - `ollama`, `whisper-cli`, `ffmpeg`: **MISSING** locally (relevant for live testing in Stage 5 & 6.2.1; offline fallbacks will be implemented and tested cleanly).
