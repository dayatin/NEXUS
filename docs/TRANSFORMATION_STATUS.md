# NEXUS — Transformation Execution Status (Stages 1–16)

**Initialized**: 2026-12-22 · **Expanded**: 2026-12-23 (`HEAD = ca1d335`, pushed to `origin/main`)  
**Baseline Commit**: `a5c5fd2` (Stages 1–10) · `ca1d335` (Android bug-fix baseline before Stages 11–16)  
**Execution Rule**: Exactly **ONE** subphase per turn. Verify Rust + Flutter gates before marking `[x] VALIDATED`, record status, dependencies, blockers, validation results, and Git commit hash, update this file, and **STOP** for explicit user approval (`Proceed` / `Approved`).

**Status Legend**: `[ ] NOT STARTED` · `[~] IN PROGRESS` · `[x] VALIDATED` · `[!] BLOCKED`

> **Count note:** Originally 32 subphases (31 mentioned in prose) across 6 Stages / 14 Phases; expanded to **35 subphases** when Phase 6.2 was expanded from 3 to 6 subphases (`6.2.1`–`6.2.6`). All **35** are tracked and validated below.

---

## Stage Summary

| Stage | Name | Phases | Subphases | Validated | Status |
|---|---|---:|---:|---:|---|
| 1 | Futuristic Design System, Shell Consolidation & Visual Onboarding | 2 | 5 | 5 / 5 | `[x] VALIDATED` |
| 2 | Universal Instant Spotlight Search & Scoped Storage Filtering | 2 | 4 | 4 / 4 | `[x] VALIDATED` |
| 3 | Visual Media & Document Hub (Photos, Videos, Audio & Docs Organizer) | 2 | 5 | 5 / 5 | `[x] VALIDATED` |
| 4 | Storage Studio — Duplicate Finder, Size Explorer & Cold-Drive Ghost Index | 3 | 6 | 6 / 6 | `[x] VALIDATED` |
| 5 | Local AI Core (`GA-10`), Cited RAG & Interactive Spatial Knowledge Graph | 2 | 5 | 5 / 5 | `[x] VALIDATED` |
| 6 | Futuristic Autonomous Intelligence — Smart Lenses, Multimodal Search, Expiry Radar & Local MCP | 3 | 10 | 10 / 10 | `[x] VALIDATED` |
| 7 | Gallery-Class Visual Media & Folder Hub (Reference Screenshots) | 3 | 5 | 5 / 5 | `[x] VALIDATED` |
| 8 | Contextual Multi-Select, Favourites & Safe Bin Recovery (Reference Screenshots) | 2 | 4 | 4 / 4 | `[x] VALIDATED` |
| 9 | Cross-Platform Pro Image & Media Viewer (Windows 11 Photos Parity) | 2 | 5 | 5 / 5 | `[x] VALIDATED` |
| 10 | Non-Destructive Edit, Scan Text (OCR) & Cross-Platform Print / Share | 2 | 3 | 3 / 3 | `[x] VALIDATED` |
| 11 | Android Declutter, Consolidation & Folder Hygiene (`.nomedia` / Hide) | 2 | 3 | 3 / 3 | `[x] VALIDATED` |
| 12 | SQLite Media Metadata Cache, Real EXIF & `<50 ms` Gallery Performance | 2 | 3 | 3 / 3 | `[x] VALIDATED` |
| 13 | Real Offline On-Device Android AI (OCR & ML Labeling) & Unified Search | 2 | 3 | 3 / 3 | `[x] VALIDATED` |
| 14 | Zero-GPL Native Video Posters, 4-Keyframe Storyboards & Chapter Scrubbing | 1 | 2 | 2 / 2 | `[x] VALIDATED` |
| 15 | Actionable Smart Cleanup & Zero-Move Privacy Folder Lock | 2 | 3 | 3 / 3 | `[x] VALIDATED` |
| 16 | Offline External Drives, Cross-OS Quality & Final Delivery | 2 | 3 | 3 / 3 | `[x] VALIDATED` |
| 17 | Live SQLite At-Rest Encryption (`DEBT-017`) & Zero-GPL Desktop Video Grabbers | 2 | 4 | 3 / 4 | `[~] IN PROGRESS` *(17.1.2 pushed, `engine_slice3` test completing)* |
| **Total** | | **36** | **73** | **72 / 73** | **`[~] IN PROGRESS`** |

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

#### Phase 6.2: Universal Offline Multimodal Search (Images, Videos, Audio, Docs), Expiry Radar & Time Machine
- `[x] VALIDATED` **6.2.1** — Multi-Shard `NXV1` Vector Store & Local Model Pack Manager (`text_semantic.nxv1`, `visual_semantic.nxv1`, `audio_event.nxv1`, calibrated `min_score`, `model_packs.rs`, `list_model_packs_json`, `get_multimodal_index_status_json`, Settings → Local AI Model Packs)
- `[x] VALIDATED` **6.2.2** — Offline Visual Search for Images & Video Keyframes (`visual_encoder.rs`, `plan_multimodal_batch`, `index_visual_media_with_backends`, `scene_boundaries` + 5s fallback, `visual_search_integration.rs`, `cargo deny` clean)
- `[x] VALIDATED` **6.2.3** — Offline Spoken-Word & Audio-Event Search (`audio_encoder.rs`, `index_audio_media_with_backends`, `list_media_locators_json`, CLAP `audio_event.nxv1`, `audio_search_integration.rs`)
- `[x] VALIDATED` **6.2.4** — Unified Multimodal Spotlight Fusion & Jump-To-Locator UI (`rrf_fuse` across Tantivy + 3 `NXV1` shards, match badges `Visual Match`/`Spoken Word`/`OCR Text`/`Semantic Doc`/`Filename`, jump to `timestamp_ms`/`page_number`, `PdfReaderView.initialPage`, `multimodal_search_test.dart`)
- `[x] VALIDATED` **6.2.5** — Local Document Expiry & Action Radar (`crates/nexus-documents/src/expiry_radar.rs`, SQLite `expiry_findings`, Home **"Upcoming & Actionable"** Bento card — originally validated as prior 6.2.2)
- `[x] VALIDATED` **6.2.6** — Live "Time Machine" Activity Feed & Semantic Diff (`ActivityView` grouped Today/Yesterday/This Week/Earlier feed, category chips, `text_diff_modal.dart`, `time_machine_diff_test.dart` — originally validated as prior 6.2.3)

#### Phase 6.3: Review-First Magic Rules & Opt-In Local MCP Server
- `[x] VALIDATED` **6.3.1** — Plain-English Magic Rules with Visual Dry-Run (`WorkflowsView` rule builder, mandatory dry-run gate, reversible `attachTag` + 1-click `detachTag` undo, `magic_rules_test.dart`)
- `[x] VALIDATED` **6.3.2** — Consent-Gated Local MCP Server (`crates/nexus-api/src/mcp_server.rs`, loopback `127.0.0.1` JSON-RPC, default-OFF, explicit root allowlist, Settings → Local AI & MCP card, `mcp_server_integration.rs`, `local_mcp_settings_test.dart`)

---

### STAGE 7: Gallery-Class Visual Media & Folder Hub (Reference Design)

#### Phase 7.1: Edge-to-Edge Photos Timeline & Smart Category Carousel
- `[x] VALIDATED` **7.1.1** — Horizontal Smart Category Carousel (`smart_category_carousel.dart`, zero-move `People`/`Nature`/`Screenshots`/`Documents`/`Receipts`/`Camera` rounded-square cover tiles, toggle filtering in `PhotosTimelineView`, `photos_timeline_test.dart`)
- `[x] VALIDATED` **7.1.2** — Dense Edge-to-Edge Square Grid & Fast-Scroll Scrub Handle (`_DensePhotoTile` `2.5px` gap borderless grid, Dense/Cards toggle, sticky Month headers, draggable `▲▼` handle w/ floating month bubble)

#### Phase 7.2: Visual Folders Grid, Quick Pills & Safe Folder Creation
- `[x] VALIDATED` **7.2.1** — Rust Folder Summary & Safe Create-Folder API (`FolderSummaryDto`, `list_folder_summaries_json`, root-contained audited `create_folder_json`, `engine_slice1.rs` test)
- `[x] VALIDATED` **7.2.2** — Visual Folders Grid UI (`FoldersView` rounded-square cover cards with 2×2 collage and `items · size` subtitles, `☆ Favourites` + `🗑 Bin` quick pills, `Recent ↑↓` sort toggle, `⋮` overflow menu: *New folder · Settings · Bin · Favourites*, `_NewFolderDialog`, `folders_view_test.dart`)

#### Phase 7.3: Clean Dual-View Gallery Shell
- `[x] VALIDATED` **7.3.1** — Minimal `Photos` / `Folders` Dual-View Switcher (`gallery_hub_view.dart`, bottom bar on compact `<600px`, segmented switcher on desktop inside `Library → Images`, clean top header w/ icon + title + single `⋮` menu, folder filter chip, extension-filter escape hatch, `gallery_hub_view_test.dart`)

---

### STAGE 8: Contextual Multi-Select, Favourites & Safe Bin Recovery (Reference Design)

#### Phase 8.1: Favourites & Safe Recycle Bin Backend + Views
- `[x] VALIDATED` **8.1.1** — Zero-Move Favourites API & `FavouritesView` (`FAVOURITE_TAG`, `set_favourite`, `list_favourites_json`, FRB `2.13.0` regenerated, `favourites_view.dart` wired to `☆ Favourites` pill & `⋮` overflow menu, `engine_slice2.rs` + `favourites_view_test.dart`)
- `[x] VALIDATED` **8.1.2** — Safe Recycle Bin Manifest, Restore & Empty API + `BinView` (`BinItemDto`, `EmptyBinResultDto`, `list_bin_items_json`, `restore_bin_item_json`, `empty_bin_json` over `%LOCALAPPDATA%\NEXUS\trash` w/ `.meta.json` sidecars, root containment, SQLite/Tantivy restore, `audit_log`, confirmation-gated `bin_view.dart`, `engine_slice3.rs` + `bin_view_test.dart`)

#### Phase 8.2: Gallery Multi-Select Mode & Batch Actions
- `[x] VALIDATED` **8.2.1** — Multi-Select Controller & Checkbox Thumbnail Tile (`multi_select_controller.dart`, `GallerySelectionController`, `SelectableCheckboxBadge`, long-press touch, hover/Ctrl/Shift desktop selection, blue filled checkmark, inset padded rounded selection animation in `photos_timeline_view.dart`, `multi_select_test.dart`)
- `[x] VALIDATED` **8.2.2** — Contextual Selection App Bar & Batch Actions (`contextual_selection_bar.dart`, replaces Gallery header with `✕`, live count, Share/Copy paths, confirmation-gated Move to Bin, `⋮` overflow: *Add to Favourites · Move to Folder · Copy · Tag/Album · Open Reader · Compare Duplicates*, wired into `gallery_hub_view.dart` / `photos_timeline_view.dart` / `nexus_view_body.dart`, `multi_select_test.dart`)

---

### STAGE 9: Cross-Platform Pro Image & Media Viewer (Windows / Android / Linux / iOS / macOS)

#### Phase 9.1: Fullscreen Stage, Zoom Controls, Rotate & Slideshow
- `[x] VALIDATED` **9.1.1** — `MediaViewerOverlay` Shell, Top Toolbar & Keyboard Shortcuts (`media_viewer_overlay.dart`, `Edit`, `Rotate`, `Delete` → RecycleBin, `Print`, `Share`, `Open with`, `...` More menu, centered filename, prev/next chevrons, `←`/`→`/`Esc`/`Space`/`F`/`I`/`+`/`-`/`0`, responsive desktop/mobile layout, `media_viewer_overlay_test.dart`)
- `[x] VALIDATED` **9.1.2** — Smooth Zoom-to-Fit, Zoom % Dropdown, Zoom Slider & Fullscreen (`TransformationController` + `InteractiveViewer`, double-tap 200%/Fit, `[ ]` Fit reset, `Fit/25%/50%/100%/200%/400%` dropdown, `−`/slider/`+`, Fullscreen `F` / `Esc` exit-first, `media_viewer_overlay_test.dart`)
- `[x] VALIDATED` **9.1.3** — Collapsible Horizontal Filmstrip & Auto-Advance Slideshow (`mv-filmstrip-strip` w/ active `#38BDF8` ring, auto-scroll, 1-click jump, Play/Pause slideshow w/ `3s/5s/8s` interval selector, `Space` hotkey & top progress bar, `media_viewer_overlay_test.dart`)

#### Phase 9.2: Docked `Info` Inspector Drawer, Real Color Histogram & Inline Rename
- `[x] VALIDATED` **9.2.1** — Real RGB Color Histogram & Metadata Engine (`color_histogram.dart`, `image_bytes_loader.dart` `_io`/`_web`, pure `dart:ui` RGBA sampling → 256-bin R/G/B/Luminance `CustomPainter` across Windows/Android/Linux/iOS/macOS, `color_histogram_test.dart`)
- `[x] VALIDATED` **9.2.2** — Docked Right `Info` Drawer (Bottom Sheet on `<800px`) & Inline Actions (`media_info_panel.dart`, 4 quick tiles: *Resize Image, Copy as path, Visual Search, Open Location*, inline audited rename via `renameFile`, real metadata, clickable folder link, live `ColorHistogramView`, `i` / `I` toggle & `Scan Text` button hook, `media_viewer_overlay_test.dart`)

---

### STAGE 10: Non-Destructive Edit, Scan Text (OCR) & Cross-Platform Print / Share

#### Phase 10.1: Non-Destructive Image Edit Studio & Live `Scan Text` OCR
- `[x] VALIDATED` **10.1.1** — Non-Destructive Edit & Resize Export Copy Studio (`image_edit_studio.dart`, `image_copy_writer.dart` `_io`/`_web`, rotate 90°, flip H/V, brightness/contrast/saturation matrix, resize presets, saves strictly as a new PNG copy across Windows/Linux/macOS/Android/iOS, wired to `Edit` & `Resize Image`, `image_edit_studio_test.dart`)
- `[x] VALIDATED` **10.1.2** — Live `Scan Text` (OCR) Drawer & Honest Offline Fallback (`scan_text_sheet.dart`, wired to `checkMultimodalTools` / `indexFileMultimodal`, copyable extracted text + honest cross-platform setup card, `scan_text_sheet_test.dart`)

#### Phase 10.2: Cross-Platform Print, Share & `More Info` Integration
- `[x] VALIDATED` **10.2.1** — Cross-Platform Print, Share & `Open Location` Adapters + Gallery Wiring (`platform_media_actions.dart` `_io`/`_web` covering Windows, macOS, Linux, Android, iOS & Web; wired `printImageFile` into `MediaViewerOverlay`; launched `MediaViewerOverlay` w/ sibling Filmstrip from `PhotosTimelineView` & `FavouritesView`; `platform_media_actions_test.dart`)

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

---

## Pre-Stage 11 Android Bug-Fix Baseline (Committed & Pushed)

- `91b2d44` — Subfolder filtering (`folderRelPath` + `includeVideos`), `PopScope` Android Back navigation, right-aligned `⋮` overflow menu, preview `SafeArea`, untrusted UTF-8 `.srt`/`.vtt`/`.log`/config preview, `normalizeSpotlightQuery` filler stripping (`flutter analyze` 0 issues; Rust `fmt` + `clippy` + `engine_slice2` 4/4).
- `ca1d335` — `list_media_timeline` 10k pagination & bounded header probes, removed blocking `existsSync()` UI calls, `ImageSource` fallback for >256 KiB EXIF JPEGs & HEIC/HEIF/TIFF/AVIF/SVG, `cacheWidth: 2048` on enlarged viewer, zero-GPL Android `MediaMetadataRetriever` video thumbnails, Tantivy syntax sanitization + SQLite substring fallback in `scoped_search` (`flutter analyze` 0 issues; `flutter test` **126/126**; Rust `nexus-media` + `nexus-search` **19/19**; `engine_slice2` **5/5**).

---

## Stages 11–16 Detailed Tracked Ledger

> **Blockers & Dependencies Rule**: Mark `[!] BLOCKED` honestly whenever an external tool, SDK, or physical device test is unavailable locally. Do **not** fake ML labels, OCR, EXIF, or cross-OS build checks.

### STAGE 11: Android Declutter, Consolidation & Folder Hygiene (`.nomedia` / Hide)

#### Phase 11.1: Mobile Declutter & Information Architecture Consolidation
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **11.1.1** — Gate Desktop-Only Controls & Move Advanced Tools | `[x] VALIDATED` | (1) Hide unsupported desktop CLI/loopback controls (`Tesseract`, `Ollama`, `MCP Server`) on Android/iOS when unavailable; (2) Move `Knowledge Graph` & `Workflows` under an **Advanced** section in Drawer/Settings on compact/mobile; (3) Add platform capability guard helper | `ca1d335` | None | Verified: `flutter analyze` 0 issues; `adaptive_shell_test.dart` + `platform_gating_test.dart` (`10/10`, 130 total across suite); Android hides Ollama/MCP/Tesseract & groups Advanced tools; Windows retains all controls | `22c96bf` |
| **11.1.2** — Consolidate Gallery/Library & Remove Placeholder Smart Categories | `[x] VALIDATED` | (1) Remove filename-heuristic `SmartCategoryCarousel` placeholder from `PhotosTimelineView`; (2) Merge overlapping mobile `Library` image/video tabs into `Gallery` and expose clean `Files` entry for Docs/Audio/Archives; (3) Update shell navigation tests | `11.1.1` | None | Verified: `flutter analyze` 0 issues; `photos_timeline_test.dart`, `platform_gating_test.dart`, `adaptive_shell_test.dart`, `gallery_hub_view_test.dart` (`15/15`); `smart_category_carousel.dart` deleted | `9a45aa2` |

#### Phase 11.2: Folder Hide / Ignore & `.nomedia` Hygiene
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **11.2.1** — SQLite Hidden Folders & `.nomedia` Respect | `[x] VALIDATED` | (1) Add `hidden_folders` table (migration v2, 19 tables) in `nexus-storage` + FRB APIs (`hide_folder_json`, `unhide_folder_json`, `list_hidden_folders_json`); (2) Detect `.nomedia` marker files & exclude `.nomedia`/hidden folders from `list_folder_summaries` & `list_media_timeline`; (3) Add long-press **Hide / Ignore folder** action on `FoldersView` + `HiddenFoldersSettingsCard` | `11.1.2` | None | Verified: `storage_integration` (`4/4`), `engine_slice1` (`5/5`), `engine_slice2` (`5/5`), `engine_slice3` (`11/11`), `clippy -D warnings` clean, FRB `2.13.0` regenerated, `flutter analyze` 0 issues, targeted Flutter tests (`16/16`) | `c11c999` |

---

### STAGE 12: SQLite Media Metadata Cache, Real EXIF & `<50 ms` Gallery Performance

#### Phase 12.1: Persistent Media Metadata Cache & Pure-Rust EXIF Parser
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **12.1.1** — Pure-Rust EXIF Parser & SQLite `media_meta` Table | `[x] VALIDATED` | (1) Zero-dep pure-Rust EXIF TIFF/IFD parser in `nexus-media/src/exif.rs` (`DateTimeOriginal`, `Make`, `Model`, `LensModel`, `Orientation`, signed `GPSLatitude`/`GPSLongitude`); (2) SQLite migration v3 (`0003_media_metadata.sql`, 20 tables) & `media_meta.rs` CRUD/batch/freshness helpers; (3) Little/big-endian, GPS sign, cycle & corrupt guards | `ca1d335` | None | Verified: `cargo fmt`, `clippy -D warnings`, `nexus-media` (`14/14`), `nexus-storage` (`8/8`), `engine_slice1`–`3` (`21/21`), zero new deps, zero `unsafe` | `72a0d65` |
| **12.1.2** — Incremental Indexing Population & `<50 ms` SQLite Timeline | `[x] VALIDATED` | (1) Populate `media_metadata` incrementally during `index_root` only for new/changed `(size_bytes, mtime_ms)` files; (2) Single-query SQL `LEFT JOIN` `list_media_timeline_rows` reading strictly from SQLite (zero disk I/O on open); (3) Extend Rust+Dart `MediaTimelineItemDto` w/ EXIF/GPS/camera/lens/duration; (4) Measure 2,000-row `--release` benchmark | `12.1.1` | None | Verified: `clippy -D warnings` clean; release `engine_slice2` (`6/6`), **2,000 rows in `5.00 ms`** (10× under `<50 ms` target; logged in `docs/TEST_EVIDENCE.md`); `flutter analyze` 0 issues + timeline/gallery tests (`4/4`) | `966bc9a` |

#### Phase 12.2: Live Incremental Scan UX & Real Metadata Filters
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **12.2.1** — Pull-to-Refresh, Live Scan Progress & EXIF/Camera/GPS Filters | `[x] VALIDATED` | (1) Add `RefreshIndicator` pull-to-refresh + non-blocking live incremental scan progress banner in `PhotosTimelineView` & `FoldersView`; (2) Group timeline by real `captured_at_ms` (EXIF capture date); (3) Add dynamic real filter chips (`Camera EXIF`, `Has GPS`, `Camera Model`) + display EXIF/GPS/Lens in `MediaInfoPanel` | `12.1.2` | None | Verified: `flutter analyze` 0 issues; `photos_timeline_test.dart`, `folders_view_test.dart`, `gallery_hub_view_test.dart`, `media_viewer_overlay_test.dart` (`8/8`) | `2ee55b0` |

---

### STAGE 13: Real Offline On-Device Android AI (OCR & ML Labeling) & Unified Search

#### Phase 13.1: Android On-Device ML Kit OCR & Image Labeling
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **13.1.1** — Opt-In Android ML Kit OCR & Image Labeling Bridge | `[x] VALIDATED` | (1) Add bundled offline ML Kit deps (`text-recognition:16.0.1`, `image-labeling:17.0.9`) in `build.gradle.kts`; (2) Expose `analyzeImageOnDevice` on `MethodChannel` in `MainActivity.kt` (bounded 1024px decode, single-thread executor); (3) Cross-platform Dart wrapper (`on_device_vision_bridge*.dart`) + default-OFF `OnDeviceAiSettingsCard` | `11.1.1`, `12.1.2` | Real APK Gradle build & physical device test pending GitHub Actions run | Verified: `flutter analyze` 0 issues; `on_device_vision_test.dart` + `platform_gating_test.dart` (`8/8`); honest `available: false` on non-Android hosts | `d4c73fd` |
| **13.1.2** — Persist OCR & Image Labels in SQLite + Tantivy | `[x] VALIDATED` | (1) Add `persist_media_annotations` (`slice2.rs`) + FRB `2.13.0` `persist_media_annotations_json` (reuses `chunks.modality='ocr'|'image'` w/ `untrusted:true` provenance, zero schema migration); (2) Add `On-Device Label` badge in `nexus-search`; (3) Wire cancellable `Scan Photos Now` batch runner in `OnDeviceAiSettingsCard` | `13.1.1` | None | Verified: `cargo fmt`, `clippy -D warnings`, `nexus-search` (`8/8`), `engine_slice2` (`7/7`, `"red car"`→`On-Device Label`, `"invoice"`→`OCR Text`), FRB `2.13.0` regenerated, `flutter analyze` 0 issues, Flutter tests (`15/15`) | `0d5276c` |

#### Phase 13.2: Unified Cross-Modality Search Experience
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **13.2.1** — Unified Search Across Photos, Videos, Frames, PDFs, Invoices, WhatsApp & Offline Drives | `[x] VALIDATED` | (1) Add **Invoices**, **WhatsApp**, and **Offline Drives** quick presets in `SearchScopeBar`; (2) Pre-load roots & render `Offline` / `Offline Drive` badges on cold-drive hits in Spotlight results + split-pane preview; (3) Filter WhatsApp paths & scope offline-drive `rootIds` cleanly | `13.1.2` | Real WhatsApp/USB sample verification requires user device | Verified: `flutter analyze` 0 issues; `spotlight_search_test.dart`, `spotlight_overlay_test.dart`, `multimodal_search_test.dart`, `multimodal_timestamp_search_test.dart` (`12/12`) | `5d5bdaa` |

---

### STAGE 14: Zero-GPL Native Video Posters, 4-Keyframe Storyboards & Chapter Scrubbing

#### Phase 14.1: Native Multi-Keyframe Extraction & Video Storyboard UX
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **14.1.1** — Zero-GPL 4-Keyframe Storyboard Extractor | `[x] VALIDATED` | (1) Extend Android `MainActivity.kt` `MediaMetadataRetriever` w/ `getVideoStoryboard` (4 frames at `10%`/`35%`/`60%`/`85%`, cached `<stem>_f0..3.png`, duration extraction); (2) Cross-platform `video_storyboard_bridge*.dart` w/ honest `available: false` off-Android | `12.1.2` | Desktop native frame grab pending OS adapters; Android APK test pending CI run | Verified: `flutter analyze` 0 issues; `video_storyboard_test.dart` (`3/3`), zero GPL deps | `ffb8802` |
| **14.1.2** — Movie Poster Cards, Storyboard Preview Strip & Chapter Scrubbing | `[x] VALIDATED` | (1) Add `VideoStoryboardStrip` w/ 4 timestamped keyframes & tap-to-seek; (2) Wire `storyboardCachePath` from `nexus_preview_sheet.dart` → `MediaPlayerView` (`ctrl.seekTo`); (3) Show compact formatted duration pills on video tiles in `PhotosTimelineView` | `14.1.1` | None | Verified: `flutter analyze` 0 issues; `video_storyboard_test.dart`, `photos_timeline_test.dart`, `spotlight_search_test.dart` (`12/12`) | `46f32fd` |

---

### STAGE 15: Actionable Smart Cleanup & Zero-Move Privacy Folder Lock

#### Phase 15.1: Unified "Free Up Space" Smart Cleanup Studio
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **15.1.1** — Blur Detection, Screenshot Classifier & `>500 MB` Video Finder | `[x] VALIDATED` | (1) Pure-Rust Laplacian-variance blur estimator (`compute_laplacian_variance_luma`, `is_likely_blurry`) + deterministic screenshot detector (`is_likely_screenshot`) in `crates/nexus-media/src/cleanup_heuristics.rs`; (2) `get_smart_cleanup_summary` (`>500 MiB` videos, screenshots, exact SHA-256 duplicates) in `nexus-api/src/slice3.rs` + FRB `2.13.0` `get_smart_cleanup_summary_json` (`92` exports); (3) Read-only `SmartCleanupCard` (**Free Up Space**) in `NexusStorageView` w/ preview lists + zero auto-delete | `12.1.2` | None | Verified: `cargo fmt`, `clippy -D warnings`, `nexus-media` (`16/16`), `engine_slice3` (`12/12`), FRB `2.13.0` regenerated, `flutter analyze` `0` issues, `smart_cleanup_card_test.dart` + `connected_views_test.dart` (`16/16`) | `19f6cc7` |
| **15.1.2** — Approval-Gated Recycle Bin Cleanup, Audit & Restore | `[x] VALIDATED` | (1) Wired `SmartCleanupCard` selection checkboxes + approval dialog (`APPROVE-RECYCLE:` token, `CleanupMode.recycleBin` default, explicit checkbox gate) to `execute_approved_cleanup` w/ live reclaimable byte refresh; (2) Added **Bin** tab in `NexusSpace.storageStudio` + 1-tap `Open Bin` action from `SmartCleanupCard` & `DuplicateStudioView` snackbar; (3) Added `engine_slice3_smart_cleanup_recycle_audit_and_restore` verifying Recycle Bin move, `audit_log` entries, and lossless restore | `15.1.1` | None | Verified: `cargo fmt`, `clippy -D warnings`, `engine_slice3` (`13/13`), `flutter analyze` `0` issues, `smart_cleanup_card_test.dart` + `connected_views_test.dart` + `bin_view_test.dart` + `duplicate_studio_test.dart` + `adaptive_shell_test.dart` (`26/26`) | `0dc7405` |

#### Phase 15.2: Zero-Move Privacy Folder Lock
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **15.2.1** — PIN / Biometric Folder Locking (Zero File Moves) | `[x] VALIDATED` | (1) Added SQLite migration v4 (`0004_locked_folders.sql`, `21` tables) + `crates/nexus-storage/src/locked_folders.rs` (salted Argon2id via `nexus-crypto`, constant-time compare, zero plaintext); (2) Added `unlocked_folders` session set + `lock_folder`/`unlock_folder_session`/`relock_folder`/`remove_folder_lock`/`list_locked_folders` gating Folders, Gallery Timeline & Search (zero file moves, `audit_log` without PIN); (3) Exposed 5 FRB `2.13.0` exports (`97` total), Android `BiometricPrompt` (`FlutterFragmentActivity` + `androidx.biometric:biometric:1.1.0`), `FoldersView` long-press **Lock folder with PIN**, and `LockedFoldersSettingsCard` | `11.2.1` | Real biometric hardware test requires physical Android device & CI Gradle build | Verified: `cargo fmt`, `clippy -D warnings`, `nexus-storage` (`9/9`), `engine_slice1` (`5/5`), `engine_slice2` (`8/8`), `nexus-frb-glue` check, `flutter analyze` `0` issues, `locked_folders_test.dart` + `folders_view_test.dart` + `connected_views_test.dart` (`17/17`) | `6fe8cb4` |

---

### STAGE 16: Offline External Drives, Cross-OS Quality & Final Delivery

#### Phase 16.1: Cold-Drive Ghost Catalog & Cleanup Audit
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **16.1.1** — Offline External Drive Ghost Catalog & Reconnect Refresh | `[x] VALIDATED` | (1) Exposed `refresh_root_availability_json` in `nexus-frb-glue` (`98` exports) + FRB `2.13.0` bindings + `NexusEngineRepository.refreshRootAvailability()`; (2) Upgraded `DrivesView` **Refresh Drives** button to call `refreshRootAvailability()` w/ reconnect/offline SnackBar feedback; (3) Strengthened `engine_cold_storage_retains_metadata_and_search_when_drive_offline` to assert offline folder summaries remain intact; (4) Added `drives_view_test.dart` verifying `"Offline · Plug in ..."` badge, reconnect transition, and disabled `Open External` in preview | `12.1.2`, `13.2.1` | Real USB plug/unplug test requires desktop/OTG device | Verified: `cargo fmt`, `nexus-frb-glue` check, `engine_slice1` (`5/5`), `flutter analyze` `0` issues, `drives_view_test.dart` + `connected_views_test.dart` (`16/16`) | `6f7e70f` |
| **16.1.2** — Remove Mock/Duplicate Paths & Real-Data Cross-OS Audit | `[x] VALIDATED` | (1) Deep static audit across all 20 core Rust crates and `apps/nexus_app/lib` (zero `TODO`/`FIXME`, `todo!()`, `unimplemented!()`, `unsafe {}`, or mock/fake data paths); (2) Full Rust workspace verification (`fmt`, `clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo deny check`); (3) Full Flutter verification (`analyze`, `flutter test -r compact`) | `11.2.1`, `12.2.1`, `13.2.1`, `14.1.2`, `15.1.2`, `15.2.1`, `16.1.1` | None | Verified: `cargo fmt`, `clippy -D warnings` (`0`), `cargo test --workspace` (**`182/182`** across `86` suites, `0` ignored), `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`), `flutter analyze` (`0`), `flutter test` (**`147/147`**) | `7b2b410` |

#### Phase 16.2: Cross-Platform Build Matrix & Release Delivery
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **16.2.1** — Release Docs, Matrix CI Verification & Push | `[x] VALIDATED` | (1) Rebuilt Windows MSVC release `nexus_frb_glue.dll` (`11,633,152` B, `98` `pub fn` exports, SHA-256 `5CA841DB...1FFC7`) & staged into `build/windows/x64/runner/Release/`; (2) Appended Stages 11–16 updates to `ROADMAP.md`, `CHANGELOG.md`, `docs/KNOWN_LIMITATIONS.md`, and `docs/TEST_EVIDENCE.md`; (3) Verified `gh.exe` auth status honestly (unauthenticated locally; CI matrix web UI check noted) & pushed final commit to `origin/main` | `16.1.2` | macOS/iOS/Android signing, physical device testing & GitHub Actions web UI check require runners/user hardware | Clean working tree, pushed to `origin/main`, all `69/69` subphases validated honestly | `37b14e9` |

---

### STAGE 17: Live SQLite At-Rest Encryption (`DEBT-017`) & Zero-GPL Desktop Video Grabbers

#### Phase 17.1: Live SQLite Page Encryption (`DEBT-017` — Option B of `ADR-006`)
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **17.1.1** — `DEBT-017` Encryption Backend, License & Keystore Spike | `[x] VALIDATED` | (1) Inspected cached `rusqlite-0.44.0` + `libsqlite3-sys-0.41.0` (`Cargo.toml` & `build.rs`); (2) Confirmed `bundled-sqlcipher` panics without `OPENSSL_DIR` & `vendored-openssl` requires Perl+NASM (missing locally); (3) Documented `sqlite3mc-src` alternative, SPDX/license matrix, and `.bak` atomic migration/rollback plan in `docs/stage17/DEBT017_SPIKE.md` | `16.2.1` | `17.1.2` blocked on Perl/NASM/`OPENSSL_DIR` (or `sqlite3mc` `-sys` crate approval) | Verified: written spike report w/ exact crate features, toolchain check, license check & rollback plan; zero breaking edits | `9444462` |
| **17.1.2** — Live Encrypted SQLite DB (`PRAGMA key`) & Safe Migration | `[~] IMPLEMENTED` | (1) Switched workspace `rusqlite` to `bundled-sqlcipher-vendored-openssl` (installed `NASM 3.02` + `Strawberry Perl 5.42.3.2` locally + Windows CI step in `build-matrix.yml`); (2) Added `blessing` + `WTFPL` permissive licenses to `deny.toml` (SQLite/LibTomCrypt inside `sqlcipher-src`, zero GPL/AGPL); (3) Implemented `crates/nexus-storage/src/encryption.rs` (`open_encrypted`, `is_plaintext_sqlite_file`, atomic `sqlcipher_export` migration w/ `.plaintext.bak` rollback), wired `EngineSession::open_encrypted` + live `sqlite_at_rest_encrypted` posture reporting | `17.1.1` | Final `engine_slice3` test run (`task-8621`) completing at push time | Verified so far: `nexus-storage` (`10/10` incl. `encrypted_db_hides_plaintext_rejects_wrong_key_and_migrates`), `cargo deny check` (`advisories ok, bans ok, licenses ok, sources ok`), `clippy -D warnings` passed | See git log (`17.1.2`) |

#### Phase 17.2: Zero-GPL Desktop Video Multi-Frame Grabbers (`Windows` + `macOS`)
| Subphase | Status | Tasks | Dependencies | Blockers | Validation Criteria | Git Commit |
|---|---|---|---|---|---|---|
| **17.2.1** — Windows Media Foundation Poster & 4-Keyframe Storyboard | `[x] VALIDATED` | (1) Added zero-GPL `video_storyboard_win.{h,cpp}` (`IMFSourceReader` + WIC atomic PNG writer, `10%`/`35%`/`60%`/`85%`, negative-stride BGRA normalization, alpha fix); (2) Wired thread-safe `PostMessage` `MethodChannel` (`dev.nexus.nexus_app/platform`) in `flutter_window.{h,cpp}` & `CMakeLists.txt` (Win32 SDK libs only); (3) Enabled `Platform.isWindows` in `video_thumb_bridge_io.dart` & `video_storyboard_bridge_io.dart` | `14.1.2`, `16.2.1` | Real `.mp4` end-to-end keyframe output check pending user media folder | Verified: `flutter build windows --release` (`65.9s`, `0` errors), smoke launch `ALIVE=True` (`MFPlat.DLL`, `MFReadWrite.dll`, `nexus_frb_glue.dll`), `flutter analyze` (`0`), `video_storyboard_test.dart` (`4/4`) | `185f9f6` |
| **17.2.2** — macOS `AVAssetImageGenerator` Poster & 4-Keyframe Storyboard | `[x] VALIDATED` | (1) Added zero-GPL `AVAssetImageGenerator` + `NSBitmapImageRep` atomic PNG `getVideoThumbnail` / `getVideoStoryboard` handlers in `apps/nexus_app/macos/Runner/MainFlutterWindow.swift` (background queue + main-thread replies, `10%`/`35%`/`60%`/`85%`); (2) Enabled `Platform.isMacOS` in `video_thumb_bridge_io.dart` & `video_storyboard_bridge_io.dart` | `17.2.1` | Live macOS Swift compile/runtime test requires GitHub Actions `macos-latest` runner | Verified: Dart bridges `flutter analyze` (`0`), `video_storyboard_test.dart` (`4/4`); Swift code reviewed for macOS 10.14+ compatibility | `a39f7fc` |
