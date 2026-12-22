# S0-P0.1-03 — Flutter App, UI, 16-View Navigation, Contracts & `UnlinkedEngineRepository` Audit

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.1 (`Repository Audit`) → `S0-P0.1-03`
- **Owner:** Flutter UI (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Baseline Commit:** `6073bae` (plus `S0-P0.1-01`/`S0-P0.1-02` docs)
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: single full-source audit of all 12 Dart files in `lib/` + config files *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Flutter Codebase Inventory (`apps/nexus_app/`)

- **Total `lib/` files:** **`12`** (**`1,738` LOC**)
- **Total `test/` files:** **`5`** (**`364` LOC**)
  - `accessibility_and_components_test.dart` (116 lines)
  - `adaptive_shell_test.dart` (97 lines)
  - `contracts_test.dart` (87 lines)
  - `platform_profile_test.dart` (33 lines)
  - `widget_test.dart` (31 lines)
- **Runtime dependencies (`pubspec.yaml`):** `flutter` SDK + `cupertino_icons: ^1.0.8` only. **No** `flutter_rust_bridge`, **no** state-management/router packages, **no** `flutter_localizations`/`intl`, **no** persistence/storage plugins, **no** media/PDF viewer plugins.
- **Dev dependencies:** `flutter_test`, `flutter_lints: ^6.0.0`.
- **Analyzer config (`analysis_options.yaml`):** Standard `package:flutter_lints/flutter.yaml` (all extra rules commented out).

### File-by-File Map (`lib/`)
| File | LOC | Responsibility | Honest Finding |
|---|---:|---|---|
| `main.dart` | 46 | App entry & `MaterialApp` | Hardcodes `const UnlinkedEngineRepository()` (line 10); no router/l10n |
| `core/contracts/nexus_contracts.dart` | 178 | Dart mirrors (`NexusError`, `PlatformCap`, `ContractInfo`, `Availability`, `FileRef`) | `FileRef.toJson()` hardcodes `'content_hash': null` (lossy mirror) |
| `core/contracts/nexus_repository.dart` | 31 | `NexusEngineRepository` + `UnlinkedEngineRepository` | Only 2 members (`getContractInfo()`, `isEngineLinked`) |
| `core/navigation/nexus_destinations.dart` | 167 | 16-view enum, 4 nav groups, 3 pinned compact items | Legacy `targetPhase` labels (`P3.1`, `P7.3`, `P8.1`, etc.) |
| `core/platform/platform_profile.dart` | 133 | Static 6-platform capability matrix (`Full`/`Scoped`/`Degraded`/`Unsupported`) | Static hardcoded table; honest OS sandbox notes |
| `core/theme/nexus_theme.dart` | 121 | Material 3 light/dark `ColorScheme.fromSeed`, `NexusSemanticColors`, `NexusTokens` | Clean baseline tokens (`<600`, `600-1024`, `>1024`, `248px` sidebar) |
| `core/theme/theme_controller.dart` | 20 | `ValueNotifier<ThemeMode>` | In-memory only (not persisted across restarts) |
| `features/shell/adaptive_shell.dart` | 369 | 3-breakpoint shell (sidebar / rail+drawer / bottom bar+sheet) + `Ctrl/Cmd+K` | Functional shell; no deep links, no drag/drop, no split pane |
| `features/shell/command_palette.dart` | 161 | Quick-jump dialog (16 views + 3 themes) | Enter runs first match; no arrow-key list traversal |
| `features/views/nexus_view_body.dart` | 340 | View switcher | Only `home` & `settings` rendered; **14/16 views** show `NexusEmptyState` |
| `shared/widgets/nexus_empty_state.dart` | 122 | Honest state card (`empty`, `planned`, `offline`, `error`, `unsupported`) | Clean; zero fake data |
| `shared/widgets/nexus_status_pill.dart` | 50 | Semantic status badge with `Semantics` label | Clean |

---

## 2. Bridge Configuration Audit (`flutter_rust_bridge.yaml`)

| Check | Result | Evidence |
|---|---|---|
| `rust_input: crate::api` exists in `nexus-frb-glue`? | **NO (`False`)** | `crates/nexus-frb-glue/src/lib.rs` has no `pub mod api` |
| `flutter_rust_bridge` in `pubspec.yaml`? | **NO (`False`)** | Only `cupertino_icons` declared |
| `lib/core/bridge/` exists? | **NO (`False`)** | Directory absent |
| `io_directory` matches `CARGO_TARGET_DIR`? | **NO** | Points to `../../crates/nexus-frb-glue/target/release/`, whereas `AGENTS.md` uses `C:\nexus-bench\target` |

---

## 3. UI & Accessibility Assessment

- **Honesty invariant:** **PASS** — Zero mock files, fabricated analytics, placeholder search hits, or fake AI answers across all 12 Dart files.
- **All 16 views reachable?** **YES** — Every `NexusDestination` is reachable via sidebar (`>1024 dp`), drawer/rail (`600-1024 dp`), bottom bar `More` sheet (`<600 dp`), `Home` card grid, and `Ctrl/Cmd+K` command palette.
- **Adaptive breakpoints:** **PASS (shell level)** — Compact `<600`, Medium `600–1024`, Expanded `>1024` (with collapsible sidebar).
- **Theme switching:** **PASS (in-memory)** — System / Light / Dark switcher in AppBar, Settings, and Command Palette; resets to System on restart.
- **Missing UI capabilities:** Deep linking/routing, persistent app state, localization (`l10n`/ARB/`localizationsDelegates`), drag-and-drop, arrow-key palette traversal, virtualized file grids/lists, interactive Settings controls (storage roots, consent grants, sync config, resource caps), split-pane previews/editors.
- **Note on `main.dart:27`:** `NexusApp.build()` instantiates `ThemeController()` as fallback when omitted; `main.dart:11` passes one, so runtime is fine, though creating a `ChangeNotifier` inside a `StatelessWidget.build()` risks resetting state if reused directly without passing a controller.

---

## 4. Findings & Defects Logged (`BUG-*`, `DEBT-*`)

| ID | Severity | Type | Description | Evidence | Target Fix |
|---|---|---|---|---|---|
| `BUG-004` | **Critical** | Broken Bridge Config | `flutter_rust_bridge.yaml` targets missing `crate::api` module and wrong `io_directory` (`../../crates/nexus-frb-glue/target/release/`); `pubspec.yaml` lacks `flutter_rust_bridge`; `lib/core/bridge/` does not exist. | `flutter_rust_bridge.yaml`, `nexus-frb-glue/src/lib.rs`, `pubspec.yaml` | Stage 2 (`P2.1`) |
| `BUG-005` | **High** | Unimplemented Views | 14 of 16 views (`browse`, `search`, `documents`, `images`, `videos`, `audio`, `collections`, `aiWorkspace`, `knowledgeGraph`, `editors`, `workflows`, `storageIntelligence`, `activity`, `sync`) render a single static `NexusEmptyState(planned)` card; only `home` and `settings` render view-specific layouts (and `settings` privacy tiles are non-interactive). | `nexus_view_body.dart:31-37,187-205` | Stages 2–9 |
| `BUG-006` | Medium | Contract Drift | `NexusEngineRepository` exposes only 2 members (`getContractInfo`, `isEngineLinked`); `FileRef` omits `contentHash` field while hardcoding `'content_hash': null` in `toJson()`, losing round-trip fidelity. | `nexus_repository.dart`, `nexus_contracts.dart:140-176` | Stage 2 (`P2.1`–`P2.2`) |
| `DEBT-010` | Medium | UX / Infra Gaps | No router/URL deep linking (`MaterialApp.home` only), no state persistence (theme/view reset on restart), no `l10n`/ARB localization, no drag/drop, no arrow-key navigation in command palette, hardcoded `"Stage 2 P2.1 Shell"` badge (`nexus_view_body.dart:74`), legacy `targetPhase` strings in `nexus_destinations.dart`, and `ThemeController()` fallback created inside `NexusApp.build()`. | Section 1 & 3 | Stages 2 & 9 |

*(Cross-referenced existing ID: `BUG-001` — `UnlinkedEngineRepository` confirmed at `main.dart:10`.)*

---

## 5. Acceptance Criteria Verification
- [x] Read all 12 Dart source files (`1,738` LOC), `flutter_rust_bridge.yaml`, `analysis_options.yaml`, and `pubspec.yaml`.
- [x] Audited `NexusEngineRepository` / `UnlinkedEngineRepository`, all 16 view routes, breakpoints, themes, keyboard palette, and contract parity with `nexus-api`.
- [x] Verified zero mock/fake data in UI code.
- [x] Logged exact mismatches (`BUG-004`, `BUG-005`, `BUG-006`, `DEBT-010`) with file paths and line numbers.
- [x] Read-only audit: zero source/config/test modifications.

## 6. Limitations & Next Step
- **Limitations:** Did not re-run `flutter analyze` / `flutter test` / `flutter build` in this subphase (scheduled in `S0-P0.3-01` baseline verification); did not inspect native platform runner folders (`android/`, `ios/`, `linux/`, `macos/`, `windows/`, `web/`) in detail beyond `Runner.rc`/`nexus.iss` from `S0-P0.1-01` (covered in `S0-P0.1-05` / `S0-P0.1-06` and Stage 9).
- **Next Proposed Subphase:** **`S0-P0.1-04` — Antigravity Agents, Rules, Skills (20) & Workflow Definitions Audit** (`READY`, **not started** — awaiting explicit user approval).
