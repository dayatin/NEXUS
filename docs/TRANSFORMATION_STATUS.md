# NEXUS — Transformation Execution Status (Stages 1–6)

**Initialized**: 2026-12-22  
**Baseline Commit**: `a5c5fd2` (`main`, 121 commits; uncommitted edit in `docs/PROJECT_WALKTHROUGH.md`)  
**Execution Rule**: Exactly **ONE** subphase per turn. Verify Rust + Flutter gates before marking `[x] VALIDATED`, update this file, and **STOP** for explicit user approval (`Proceed` / `Approved`).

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
| **Total** | | **23** | **52** | **52 / 52** | **`[x] VALIDATED`** |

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
