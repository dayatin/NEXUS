# NEXUS — Adaptive Material 3 UI & 16-View Design Specification

**Document ID**: `NEXUS-UI-001`  
**Status**: `validated` (Stage 0 closed; approved by user)  
**Traces To**: `FR-UI-01..04`, `NFR-A11Y-01`, `NFR-PERF-03`, `NFR-I18N-01`

## 1. Visual System & Accessibility Baseline
- **Design Language**: Material 3 (`useMaterial3: true`), minimal, calm, high-legibility, futuristic without clutter; generous whitespace, crisp tonal elevation over heavy shadows.
- **Themes**: `Light`, `Dark`, and `System` switchable live without restart (token-driven `ColorScheme.fromSeed` + semantic surface/warning/offline/consent tokens).
- **Accessibility (`NFR-A11Y-01`)**: WCAG AA contrast (≥ 4.5:1 body text, ≥ 3:1 large text/controls), full keyboard focus traversal & visible focus rings, screen-reader `Semantics` labels, reduced-motion respect (`MediaQuery.disableAnimations`), dynamic text scaling up to 200% without overflow.
- **Localization (`NFR-I18N-01`)**: All UI strings externalized (ARB/l10n), RTL layout mirroring tested with Arabic fixtures (`تقرير_المشروع`).

## 2. Responsive Breakpoints & Navigation Shell
| Breakpoint | Width | Navigation Chrome | Content Layout |
|---|---|---|---|
| **Compact (Mobile)** | `< 600 dp` | Bottom nav bar (4 pinned + "More" sheet reaching all 16 views) | Single-column virtualized lists/grids; full-screen sheets |
| **Medium (Tablet)** | `600–1024 dp` | Collapsible `NavigationRail` + drawer for secondary views | Two-pane list + inspector/preview |
| **Expanded (Desktop)** | `> 1024 dp` | Persistent grouped sidebar (`240–260 dp`, collapsible to rail) | Three-pane: nav + main canvas + optional inspector/AI drawer |

**Grouped Discoverable Navigation (all 16 views within ≤ 2 interactions)**:
- **Core**: Home, Browse, Search
- **Library**: Documents, Images, Videos, Audio, Collections
- **Intelligence**: AI Workspace, Knowledge Graph, Editors, Workflows
- **System**: Storage Intelligence, Activity, Sync, Settings

## 3. Specification of All 16 Required Views

| # | View | Primary Purpose & Interactions | Required Honest States |
|---:|---|---|---|
| 1 | **Home** | Recent files, active indexing/job strip, quick search trigger (`Ctrl/Cmd+K`), storage/sync health chips | Empty root onboarding; offline badge; no mock stats |
| 2 | **Browse** | Tree/grid/list root explorer, sort/filter, multi-select, drag/drop, rename/copy/move/trash + undo snackbar, inspector | Missing drive, revoked perm, symlink badge |
| 3 | **Search** | Progressive instant search (`Exact`/`FTS`/`Semantic`/`Hybrid` toggle), facets (type, root, tag, date, size), snippet highlights | Streaming partial hits; fallback banner if Tantivy/vector unavailable |
| 4 | **Documents** | Filtered PDF/DOCX/ODT/MD/TXT/CSV/XLSX library, OCR badge, table/outline preview, quick edit | Corrupt/unsupported preview fallback |
| 5 | **Images** | Virtualized masonry/grid, EXIF inspector, visual similarity search, perceptual duplicate review | Thumbnail loading shimmer; decoder error card |
| 6 | **Videos** | Grid w/ duration/codec, thumbnail strips, scene-boundary timeline, transcript jump | Unsupported codec / HW decode warning |
| 7 | **Audio** | List w/ waveform preview, ID3/tags, timestamped transcript search & jump | No-transcript CTA (explicit user-triggered STT, never auto-run!) |
| 8 | **Collections** | Manual collections & rule-based smart collections builder w/ live match preview | Empty rule match; offline-drive partial count |
| 9 | **AI Workspace** | Local-first RAG chat & cross-doc reasoning, **clickable file/page/timestamp citations**, model picker, explicit cloud consent badge | `ModelUnavailable` guide (`EC-19`); outbound-data indicator |
| 10 | **Knowledge Graph** | Interactive graph view over relational `kg_entities`/`kg_edges`, filter by entity/confidence, click edge → source citation | Empty graph prompt; large-graph depth cap |
| 11 | **Editors** | Unified session tabs, undo/redo, autosave status, format-fidelity warning banner, recovery drafts, external-edit conflict diff | `Read-Only` badge where unsupported; conflict resolution |
| 12 | **Workflows** | Trigger → condition → action builder, `dry_run` preview, approval queue for destructive/outbound steps, run history | Pending-approval badge; paused/offline queue state |
| 13 | **Storage Intelligence** | Root/type/age/duplicate/cache/index footprint charts, safe reversible cleanup staging | Zero-mutation until confirmed; accurate scan timestamp |
| 14 | **Activity** | Live & historical jobs (pause/resume/cancel), file ops undo log, security/privacy audit stream | Throttled reason (`battery`/`thermal`/`RAM`) |
| 15 | **Sync** | Self-hosted server setup, device pairing/revocation, selective sync toggles, conflict copies queue, recovery-key reminder | Offline/paused/metered; explicit binary conflict copy action |
| 16 | **Settings** | Roots & perms, themes/a11y/l10n, resource caps (CPU/RAM/cache), model registry, cloud consent switches, diagnostics/purge | Explicit consent toggles defaulting OFF |

## 4. Input & Interaction Standards
- **Keyboard (Desktop/Web)**: `Ctrl/Cmd+K` global search, `Ctrl/Cmd+Z/Y` undo/redo, arrow navigation, `Space` quick preview, `Enter` open, `F2` rename, `Del` trash (never hard-delete silently), `Esc` cancel/close.
- **Touch (Mobile/Tablet)**: Swipe quick actions, long-press multi-select, pull-to-refresh reconciliation, pinch zoom on images/PDF/graph.
- **60 FPS Rule (`NFR-PERF-03`)**: Virtualize all large lists/grids (`ListView.builder`/`SliverGrid`), decode thumbnails off-UI thread at target DPR, stream search results incrementally.
