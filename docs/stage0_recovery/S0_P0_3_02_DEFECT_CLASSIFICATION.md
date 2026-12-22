# S0-P0.3-02 — Reproduced & Classified Defect Register (`BUG-*`, `DEBT-*`, `SEC-*`)

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.3 (`Verification and Planning`) → `S0-P0.3-02`
- **Owner:** QA (consolidation & severity classification)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Totals:** **`33` unique findings** — **`10` `BUG-*`**, **`20` `DEBT-*`**, **`3` `SEC-*`** (all deduplicated and grounded in `P0.1`–`P0.2` source/tool output)
- **By Severity:** `2` Critical · `7` High · `14` Medium · `8` Low · `2` Info (Pass)

---

## 1. Functional & Integration Defects (`BUG-001`–`BUG-010`)

| ID | Severity | Source Audit | Summary & Reproduction Evidence | Impacted Reqs | Target Fix |
|---|---|---|---|---|---|
| `BUG-002` | **Critical** | `P0.1-02`, `P0.2-09` | `crates/nexus-api/src/lib.rs` exports only 2 functions (`registered_modules`, `get_contract_info`); `0` domain service calls across 19 core deps. | `FR-ARCH-02`, all domain `FR-*` | `S2-P2.2-01`–`03` |
| `BUG-004` | **Critical** | `P0.1-03` | `flutter_rust_bridge.yaml` points to missing `crate::api` & wrong `io_directory`; `pubspec.yaml` lacks `flutter_rust_bridge`; `lib/core/bridge/` absent. | `FR-ARCH-02` | `S2-P2.1-01`–`02` |
| `BUG-001` | **High** | `P0.1-01`, `P0.1-03` | `apps/nexus_app/lib/main.dart:10` hardcodes `const UnlinkedEngineRepository()`. | `FR-ARCH-02`, `FR-UI-03` | `S2-P2.3-01` |
| `BUG-003` | **High** | `P0.1-02`, `P0.2-05/06/07/09` | `7` `Unavailable*` backend structs — missing native PDF/Office/OCR, image/audio/video decoders/STT, LLM/embedding/reranker, media exporters, & TLS relay. | `FR-CI-01..06`, `FR-AI-02`, `FR-ED-02`, `FR-SYNC-02` | Stages 4–8 |
| `BUG-005` | **High** | `P0.1-03`, `P0.2-02` | `14/16` Flutter views render static `NexusEmptyState(planned)` cards; Settings privacy tiles non-interactive. | `FR-UI-03`, `FR-UI-04` | Stages 2–9 |
| `BUG-007` | **High** | `P0.2-03` | `nexus-filesystem` lacks OS volume/drive enumeration, OS Trash/restore, undo execution, and paginated `list_dir`; `nexus-metadata` lacks EXIF/ID3/doc props. | `FR-FM-01`, `FR-FM-03`, `FR-FM-04` | Stage 3 (`P3.1`/`P3.3`) |
| `BUG-008` | **High** | `P0.2-04` | `nexus-search/src/lib.rs:146,178` index empty `""` body on outbox sync/rebuild (losing full-text content!); `nexus-indexer/src/lib.rs:70-77` resets `volume_uuid=None` & `sync_enabled=false` on re-index. | `FR-SRCH-01`, `FR-SRCH-02`, `FR-FM-01` | Stage 3 (`P3.2`) & Stage 4 (`P4.1`) |
| `BUG-006` | Medium | `P0.1-03` | `NexusEngineRepository` exposes only 2 members; `FileRef.toJson()` hardcodes `'content_hash': null` (lossy mirror). | `FR-ARCH-02` | `S2-P2.1-03` |
| `BUG-009` | Medium | `P0.2-04` | `sync_outbox_batch` passes `now_ms=0`; `search()` reloads reader every call, lacks `CancelToken`/offset/snippets/facets/date filters; single-term `display_name` fuzzy only; writer allocated per doc. | `FR-SRCH-01`, `NFR-PERF-02` | Stage 4 (`P4.1`) |
| `BUG-010` | Medium | `P0.2-04` | `RootWatcher` swallows `notify` errors, drops bursts on full queue without overflow flag, no async multi-root daemon; `index_storage_root` lacks rename reconciliation & extraction trigger. | `FR-FM-02`, `FR-SRCH-02` | Stage 3 (`P3.2`) |

---

## 2. Technical Debt & Infrastructure Gaps (`DEBT-001`–`DEBT-020`)

| ID | Severity | Source | Summary | Target Fix |
|---|---|---|---|---|
| `DEBT-007` | **High** | `P0.1-02` | `nexus-frb-glue` remains `rlib` (MinGW debug `cdylib` hits PE 65,535-symbol cap). | `S2-P2.1-02` |
| `DEBT-020` | **High** | `P0.2-08` | Missing OS keystores, self-hosted relay/TLS + pull sync, WASM plugin sandbox, persistent workflow daemon + cross-device sync, OS thermal/battery/RAM probes & SQLite job queue. | Stages 3, 7, 8 |
| `DEBT-001` | Medium | `P0.1-01` | `pubspec.yaml` version `1.0.0+1` / `"A new Flutter project."` drifts from `Cargo.toml`/`nexus.iss`/`build-matrix.yml` (`0.1.0`). | `S1-P1.1-01` |
| `DEBT-004` | Medium | `P0.1-01` | 6 requested master governance docs missing (`PROJECT_STATUS.md`, `GAP_ANALYSIS.md`, etc.). | `S0-P0.3-03`–`05` |
| `DEBT-005` | Medium | `P0.1-01` | `6073bae` (Windows `data/` fix) not yet re-run live on GitHub Actions. | `S1-P1.3-02` |
| `DEBT-008` | Medium | `P0.1-02` | 8 crates lack standalone `tests/*.rs` integration harnesses. | `S1-P1.1-02` / domain stages |
| `DEBT-010` | Medium | `P0.1-03` | No router/deep links, no persisted theme/view state, no `l10n`/ARB, no drag/drop, missing 7/8 shortcuts, hardcoded Home badge, legacy `targetPhase` labels, fallback `ThemeController` in `build()`. | Stages 2 & 9 |
| `DEBT-013` | Medium | `P0.1-05` | Floating `dtolnay/rust-toolchain@stable` in CI; uncached `cargo install cargo-deny cargo-audit`. | `S1-P1.3-01` |
| `DEBT-014` | Medium | `P0.1-05` | `release.yml` lacks signing wiring, CI gate, `concurrency`, and re-zips `*-setup.exe`; `ci.yml` grep narrower than audit; `GITHUB_POLICIES.md:3` stale. | `S1-P1.3-01` / `S11-P11.1-01` |
| `DEBT-016` | Medium | `P0.2-01` | All `46/46` `FR-*`, `12/12` `NFR-*`, `20/20` `EC-*` rows in `ACCEPTANCE_MATRIX.md` still `planned`; historical count `56` vs actual `58`. | `S0-P0.3-03` |
| `DEBT-017` | Medium | `P0.2-03` | Plain unencrypted SQLite in `nexus-storage` (no SQLCipher / field encryption); no backup/restore/purge/down-migration API. | `S8-P8.1-01` |
| `DEBT-018` | Medium | `P0.2-06` | `InMemoryConsentGate` only (no SQLite `consent_grants` persistence); no live LLM evals; no automatic KG entity extractor. | Stage 5 (`P5.2`/`P5.3`) |
| `DEBT-002` | Low | `P0.1-01` | No `.gitattributes`; `core.autocrlf=true` conflicts with `.editorconfig` (`lf`). | `S1-P1.1-01` |
| `DEBT-003` | Low | `P0.1-01` | Stale wording in `README.md:5` (`implemented` vs `validated`) and `TODO.md:102,106`. | `S1-P1.1-01` |
| `DEBT-006` | Low | `P0.1-01` | `*.nxrs` crash-recovery files missing from `.gitignore`. | `S1-P1.1-01` |
| `DEBT-009` | Low | `P0.1-02` | 2 `#[allow(clippy::too_many_arguments)]`, 6 transitive duplicate crates, unused `Unicode-DFS-2016` in `deny.toml:24`. | `S1-P1.1-02` |
| `DEBT-011` | Low | `P0.1-04` | Legacy lowercase status labels / `Stage 9` ref in `AGENTS.md` & skills; `nexus-frb-glue` missing from `AGENTS_REGISTRY.md` ownership. | `S1-P1.2-01`–`02` |
| `DEBT-012` | Low | `P0.1-04` | All 20 `SKILL.md` files are concise 15-line checklists without concrete CLI runbooks. | `S1-P1.2-02` |
| `DEBT-015` | Low | `P0.1-06` | `CARGO_TARGET_DIR` unset in default shell (risks filling `I:`). | `S1-P1.1-01` |
| `DEBT-019` | Low | `P0.2-07` | `UnavailableFormatEditor` returns `ModelUnavailable` instead of format-unsupported; `NXRS` unencrypted; UTF-16/Latin-1 unsupported. | Stage 6 (`P6.2`) |

---

## 3. Security Findings (`SEC-001`–`SEC-003`)

| ID | Severity | Status | Summary | Target Fix |
|---|---|---|---|---|
| `SEC-003` | Medium | Open | All `24/24` GitHub Actions `uses:` refs are tag-pinned instead of 40-char commit SHAs. | `S1-P1.3-01` |
| `SEC-001` | Info | Pass | `0` tracked secrets, keys, DBs, or build artifacts in `HEAD` (350 tracked files). History-wide scan deferred to Stage 10. | `S10-P10.2-01` |
| `SEC-002` | Info | Pass | `0` real `unsafe` blocks, `0` RustSec CVEs (`231` deps vs `1,673` advisories), `0` GPL/AGPL/`mupdf` deps. | Ongoing CI |

---

## 4. Verification & Next Step
- [x] Every unique `BUG-*` (`10`), `DEBT-*` (`20`), and `SEC-*` (`3`) ID from `P0.1`–`P0.2` accounted for (**`33/33`**, zero orphans, zero duplicates).
- [x] Severity totals reconciled (`2+7+14+8+2 = 33`).
- **Next Proposed Subphase (NOT Started):** **`S0-P0.3-03` — Build Master Registers (`docs/REQUIREMENT_TRACEABILITY.md`, `docs/IMPLEMENTATION_REGISTER.md`, `docs/TEST_EVIDENCE.md`)** (`READY`, awaiting explicit approval).
