# S0-P0.2-02 — Functional Audit: All 16 UI Views, Interactions, States & Controls

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.2 (`Functional Audit`) → `S0-P0.2-02`
- **Owner:** Flutter UI + QA (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Reference Spec:** [ADAPTIVE_UI_DESIGN_SPEC.md](../architecture/ADAPTIVE_UI_DESIGN_SPEC.md) vs [nexus_view_body.dart](../../apps/nexus_app/lib/features/views/nexus_view_body.dart) & [adaptive_shell.dart](../../apps/nexus_app/lib/features/shell/adaptive_shell.dart)
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: single spec-vs-code functional audit *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Shell & Global Input Controls Audit

| Spec Feature | Actual Implementation | Status | Gap |
|---|---|---|---|
| 3 breakpoints (`<600`, `600–1024`, `>1024`) | `adaptive_shell.dart:140-322` (bottom bar + More sheet, rail + drawer, collapsible sidebar) | `SHELL_REAL` | Two-pane/three-pane content layouts absent |
| Reach all 16 views ≤ 2 interactions | Sidebar / Drawer / More sheet / Home grid / `Ctrl/Cmd+K` | `SHELL_REAL` | Verified by `adaptive_shell_test.dart` |
| Theme switcher (`System`/`Light`/`Dark`) | AppBar cycle icon, Settings `ChoiceChip`s, palette | `PARTIAL` | In-memory only; resets on restart |
| `Ctrl/Cmd+K` command palette | `command_palette.dart` | `PARTIAL` | Navigates views/themes only; no file search, no arrow-key traversal |
| `Ctrl/Cmd+Z/Y`, `Space`, `Enter`, `F2`, `Del`, `Esc` | Only `Ctrl/Cmd+K` bound in `adaptive_shell.dart:120-126` | `NOT_MET` | 7/8 desktop shortcuts missing |
| Touch (swipe, long-press multi-select, pull-to-refresh, pinch zoom) | None implemented | `NOT_MET` | No file lists/previews yet |
| Drag-and-drop | None implemented | `NOT_MET` | Missing |
| Localization / RTL | Hardcoded English strings (RTL layout tested at shell level only) | `PARTIAL` | No ARB / `flutter_localizations` |
| Virtualization (`ListView.builder` / `SliverGrid`) | Only palette uses `ListView.builder` | `NOT_MET` | No data views built yet |

---

## 2. View-by-View Functional Matrix (`16/16` Views)

| # | View | Implemented Today | Spec Controls Missing | Required Honest States Missing | Required `nexus-api` Endpoints (Stage 2) | True Status |
|---:|---|---|---|---|---|---|
| 1 | **Home** | Title card, 3 status pills, contract handshake card, 15-view quick-nav grid | Recent files, active job strip, storage/sync health chips, root onboarding CTA | Empty-root onboarding, offline banner | `get_contract_info`, `list_roots`, `list_recent_files`, `list_jobs`, `get_storage_summary` | `PARTIAL` |
| 2 | **Browse** | Static `NexusEmptyState(planned)` card | Root tree/grid/list, sort/filter, multi-select, drag/drop, rename/copy/move/trash+undo, inspector | Missing drive, revoked perm, symlink badge, loading/error | `list_volumes`, `register_root`, `remove_root`, `list_dir`, `get_file_info`, `rename`/`copy`/`move`/`trash`/`undo_op` | `STATIC_PLACEHOLDER` |
| 3 | **Search** | Static `NexusEmptyState(planned)` card | Search input, `Exact`/`FTS`/`Semantic`/`Hybrid` toggle, facets, snippet highlights, virtualized hits | Streaming partial, cancel, engine-fallback banner | `search_files` (stream/cancel), `list_facets`, `rebuild_index` | `STATIC_PLACEHOLDER` |
| 4 | **Documents** | Static `NexusEmptyState(planned)` card | Filtered library, OCR badge, PDF/table/outline preview, quick edit | Corrupt/unsupported preview fallback | `query_files(modality=document)`, `preview_document`, `extract_document`, `run_ocr` | `STATIC_PLACEHOLDER` |
| 5 | **Images** | Static `NexusEmptyState(planned)` card | Virtualized grid, EXIF inspector, similarity search, perceptual dupe review | Thumbnail shimmer, decoder error card | `query_files(modality=image)`, `get_thumbnail`, `find_similar_images`, `find_duplicates` | `STATIC_PLACEHOLDER` |
| 6 | **Videos** | Static `NexusEmptyState(planned)` card | Duration/codec grid, thumbnail strips, scene timeline, transcript jump | Unsupported codec / HW decode warning | `query_files(modality=video)`, `get_video_scenes`, `get_transcript`, `get_media_preview` | `STATIC_PLACEHOLDER` |
| 7 | **Audio** | Static `NexusEmptyState(planned)` card | Waveform preview, tags, timestamped transcript search, opt-in STT button | No-transcript CTA (never auto-run!) | `query_files(modality=audio)`, `get_waveform`, `transcribe_audio` | `STATIC_PLACEHOLDER` |
| 8 | **Collections** | Static `NexusEmptyState(planned)` card | Manual collections CRUD, smart-collection rule builder, live preview | Empty match, offline-drive count | `list_collections`, `create_collection`, `update_rules`, `list_tags`, `tag_file` | `STATIC_PLACEHOLDER` |
| 9 | **AI Workspace** | Static `NexusEmptyState(planned)` card | RAG chat, clickable file/page/timestamp citations, model picker, cloud consent badge | `ModelUnavailable` (`EC-19`), outbound indicator | `list_models`, `ask_rag`, `verify_citations`, `get_consent`, `set_consent` | `STATIC_PLACEHOLDER` |
| 10 | **Knowledge Graph** | Static `NexusEmptyState(planned)` card | Interactive graph canvas, entity/confidence filters, edge → source citation | Empty graph prompt, large-graph depth cap | `kg_search_entities`, `kg_neighbors`, `kg_related_files`, `kg_rebuild` | `STATIC_PLACEHOLDER` |
| 11 | **Editors** | Static `NexusEmptyState(planned)` card | Tabs, undo/redo, autosave status, fidelity warning, recovery drafts, conflict diff | `Read-Only` badge, external-edit conflict | `open_edit_session`, `apply_edit`, `undo`/`redo`, `save_session`, `list_recovery_drafts`, `resolve_conflict` | `STATIC_PLACEHOLDER` |
| 12 | **Workflows** | Static `NexusEmptyState(planned)` card | Trigger→condition→action builder, `dry_run` preview, approval queue, run history | Pending-approval badge, offline queue | `list_workflows`, `save_workflow`, `dry_run_workflow`, `approve_action`, `list_audit_log` | `STATIC_PLACEHOLDER` |
| 13 | **Storage Intelligence** | Static `NexusEmptyState(planned)` card | Root/type/age/dupe/cache charts, reversible cleanup staging | Accurate scan timestamp, confirm gate | `get_storage_summary`, `list_large_files`, `list_stale_files`, `get_cleanup_recs`, `stage_cleanup` | `STATIC_PLACEHOLDER` |
| 14 | **Activity** | Static `NexusEmptyState(planned)` card | Live/past jobs (pause/resume/cancel), undo history, privacy/audit stream | Throttle reason (`battery`/`thermal`/`RAM`) | `list_jobs`, `pause_job`, `resume_job`, `cancel_job`, `list_audit_log`, `get_throttle_state` | `STATIC_PLACEHOLDER` |
| 15 | **Sync** | Static `NexusEmptyState(planned)` card | Server URL setup, pairing/revocation, selective toggles, conflict copies, recovery key | Offline/paused/metered, conflict copy action | `sync_status`, `pair_device`, `revoke_device`, `set_selective_roots`, `list_conflicts`, `resolve_sync_conflict` | `STATIC_PLACEHOLDER` |
| 16 | **Settings** | Working `ThemeMode` chips + static Platform Capabilities + Contract Card | Root mgmt, a11y/l10n, CPU/RAM/cache caps, model registry, **interactive** cloud consent/sync/telemetry switches, purge/export | Persisted toggles defaulting OFF | `get_settings`, `update_settings`, `get_consent`, `set_consent`, `export_nexus_data`, `purge_nexus_data` | `PARTIAL` |

---

## 3. Summary Metrics
- **Views with functional interactive UI:** **`2 / 16`** (`Home` partial, `Settings` partial — theme switcher only).
- **Views rendering static `NexusEmptyState(planned)`:** **`14 / 16`** (`87.5%`).
- **Views connected to live Rust engine:** **`0 / 16`** (`BUG-001` / `BUG-002`).
- **Views fabricating mock/fake data:** **`0 / 16`** (honesty invariant strictly preserved).
- **Missing global keyboard shortcuts:** `7 / 8` (`Ctrl+Z/Y`, `Space`, `Enter`, `F2`, `Del`, `Esc`, arrows).

## 4. Acceptance Criteria Verification & Next Step
- [x] Audited all `16/16` views 1:1 against `ADAPTIVE_UI_DESIGN_SPEC.md`.
- [x] Documented every missing control, honest state, keyboard/touch action, and required Stage 2 `nexus-api` endpoint.
- [x] Confirmed zero fake/mocked data.
- [x] Read-only audit: zero source/test modifications.
- **No new duplicate bug IDs needed** — directly refines `BUG-001`, `BUG-002`, `BUG-005`, `DEBT-010`.
- **Next Proposed Subphase (NOT Started):** **`S0-P0.2-03` — Functional Audit: Filesystem, Volumes, Storage & Safe Ops** (`READY`, awaiting explicit approval).
