# S0-P0.2-01 — Requirements Traceability Audit (`FR-*` / `NFR-*` / `EC-*` / `OQ-*` vs Actual Code)

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.2 (`Functional Audit`) → `S0-P0.2-01`
- **Owner:** Principal Architect (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Source Specs:** [NEXUS_REQUIREMENTS.md](../requirements/NEXUS_REQUIREMENTS.md) (`46` `FR-*`, `12` `NFR-*`, `9` `OQ-*`) & [ACCEPTANCE_MATRIX.md](../requirements/ACCEPTANCE_MATRIX.md) (`20` `EC-*`)
- **Estimated / Actual Time:** Estimated 2–3h engineering (5–10m agent) · Actual: single traceability cross-check against `P0.1` verified code audits *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Headline Findings
1. **Stale Matrix Status (`DEBT-016`):** **100% of rows in `ACCEPTANCE_MATRIX.md` (`46/46` `FR-*`, `12/12` `NFR-*`, `20/20` `EC-*`) remain marked `planned`**, never updated after historical Stages 0–9!
2. **Count Discrepancy (`DEBT-016`):** Historical `CHANGELOG.md` (`P0.1/S1`) cited `"56/56 requirement parity"`, whereas live count is **`58`** (`46` `FR-*` + `12` `NFR-*`).
3. **End-to-End Integration Gap (`BUG-001` / `BUG-002`):** Because `nexus-api` exports only `2` functions (`registered_modules`, `get_contract_info`) and Flutter uses `UnlinkedEngineRepository`, **zero** domain features are currently `VALIDATED` end-to-end (Rust → bridge → `nexus-api` → Flutter UI).

## 2. Classification Legend (Honest Actual Code State)
- `ENGINE_REAL` — Real pure-Rust/crate logic exists, **not** yet exposed via `nexus-api` / Flutter UI.
- `TRAIT_ONLY` — Safe guard/trait/mock-test boundary exists, **no** native runtime/format/network backend yet (`BUG-003`).
- `UI_SHELL_ONLY` — UI exists, disconnected from Rust engine (`BUG-001`).
- `CI_LOCAL_PARTIAL` — Authored/verified locally, remote or signing incomplete.
- `NOT_MET` — Not yet implemented or unverified.

---

## 3. Functional Requirements (`46` `FR-*`) — Actual State

| Area | Req ID | Actual Rust Crate | `nexus-api` | Flutter UI | True State | Key Gap |
|---|---|---|---|---|---|---|
| UI | `FR-UI-01` | — | — | `nexus_theme.dart` | `UI_SHELL_ONLY` | Themes work in-memory; persistence & full AA audit pending |
| UI | `FR-UI-02` | — | — | `adaptive_shell.dart` | `UI_SHELL_ONLY` | 3 breakpoints work; drag/drop & deep links missing |
| UI | `FR-UI-03` | — | — | `nexus_view_body.dart` | `UI_SHELL_ONLY` | 16 views reachable; **14/16 static `planned` cards** (`BUG-005`) |
| UI | `FR-UI-04` | `nexus-jobs` | None | None | `NOT_MET` | No streaming progress/cancel/undo UI connected |
| Arch | `FR-ARCH-01` | — | — | 6 platform folders | `CI_LOCAL_PARTIAL` | Windows CI `6073bae` untested live; local VS/Android SDKs missing |
| Arch | `FR-ARCH-02` | `nexus-frb-glue` (`rlib`) | 2 fns | `UnlinkedEngineRepository` | `NOT_MET` | FRB `2.13.0` ungenerated (`BUG-004`, `DEBT-007`) |
| Arch | `FR-ARCH-03` | 20 core + 1 leaf | `registered_modules()` | Contract mirror | `ENGINE_REAL` | Acyclic `21/21` verified in `S0-P0.1-02` |
| Arch | `FR-ARCH-04` | `nexus-storage` + `nexus-search` | None | None | `ENGINE_REAL` | SQLite WAL + Tantivy `0.27` real; not exposed via API/UI |
| Arch | `FR-ARCH-05` | `nexus-jobs` | None | None | `ENGINE_REAL` | Pure-Rust scheduler; no `tests/*.rs`, no API/UI |
| FM | `FR-FM-01` | `nexus-filesystem` | None | None | `ENGINE_REAL` | Path guards/roots; no OS volume discovery crate yet |
| FM | `FR-FM-02` | `nexus-indexer` (`notify 9.0.1`) | None | None | `ENGINE_REAL` | Live watcher real; no OS permission UX / API/UI |
| FM | `FR-FM-03` | `nexus-filesystem` + `nexus-storage` | None | None | `ENGINE_REAL` | Safe ops helpers exist; no UI browser/multi-select/undo |
| FM | `FR-FM-04` | `nexus-metadata` | None | None | `TRAIT_ONLY` | Hash/sniff only; no EXIF/ID3/rich previewers |
| FM | `FR-FM-05` | `nexus-storage` + `nexus-media` | None | None | `ENGINE_REAL` | Exact SHA-256 dupes real; perceptual dHash needs image decoder |
| FM | `FR-FM-06` | `nexus-storage` | None | None | `ENGINE_REAL` | Tags/collections/smart collections exist; no API/UI |
| Search | `FR-SRCH-01` | `nexus-search` | None | None | `ENGINE_REAL` | Tantivy `0.27` real; no API/UI |
| Search | `FR-SRCH-02` | `nexus-search` + `nexus-indexer` | None | None | `ENGINE_REAL` | Outbox sync & rebuild real; no API/UI |
| CI | `FR-CI-01` | `nexus-documents` | None | None | `TRAIT_ONLY` | TXT/MD/CSV/TSV real; PDF/DOCX/ODT/XLSX traits only |
| CI | `FR-CI-02` | `nexus-documents` | None | None | `TRAIT_ONLY` | OCR trait only; no `tesseract`/OCR backend |
| CI | `FR-CI-03` | `nexus-media` | None | None | `TRAIT_ONLY` | dHash/limits only; no image decoder/EXIF |
| CI | `FR-CI-04` | `nexus-media` | None | None | `TRAIT_ONLY` | Waveforms on raw PCM only; no audio decoder/STT |
| CI | `FR-CI-05` | `nexus-media` | None | None | `TRAIT_ONLY` | Scene logic only; no video demuxer/decoder/STT |
| CI | `FR-CI-06` | `nexus-semantic` | None | None | `TRAIT_ONLY` | `NXV1` `i8` store & RRF real; **no embedding model backend** |
| AI | `FR-AI-01` | `nexus-ai` | None | None | `ENGINE_REAL` | Traits & router exist; no runtime linked |
| AI | `FR-AI-02` | `nexus-ai` | None | None | `TRAIT_ONLY` | Registry exists; no local LLM/ONNX runtime (`OQ-08`) |
| AI | `FR-AI-03` | `nexus-ai` | None | Static tile | `ENGINE_REAL` | Default-OFF consent gate exists; no HTTP adapter/UI toggle |
| AI | `FR-AI-04` | `nexus-ai` | None | None | `ENGINE_REAL` | Nonce firewall & `[S#]` verifier exist; no LLM/UI |
| AI | `FR-AI-05` | `nexus-ai` + `nexus-knowledge` | None | None | `ENGINE_REAL` | Deterministic classify/recommend exist; no API/UI |
| AI | `FR-AI-06` | `nexus-knowledge` + `nexus-storage` | None | None | `ENGINE_REAL` | SQLite KG projection exists; no graph UI |
| AI | `FR-AI-07` | `nexus-ai` | None | None | `ENGINE_REAL` | Injection firewall & evals exist; not tested on real LLM |
| Edit | `FR-ED-01` | `nexus-editor` | None | None | `ENGINE_REAL` | Sessions/undo/`NXRS`/conflicts exist; no editor UI |
| Edit | `FR-ED-02` | `nexus-editor` | None | None | `TRAIT_ONLY` | TXT/MD/CSV/TSV real; PDF/DOCX/ODT/XLSX/media traits only |
| Edit | `FR-ED-03` | `nexus-editor` | None | None | `ENGINE_REAL` | Golden round-trip verified for UTF-8 text/CSV only |
| Sync | `FR-SYNC-01` | `nexus-crypto` + `nexus-sync` | None | None | `ENGINE_REAL` | Real RustCrypto; **no OS keystore integration** |
| Sync | `FR-SYNC-02` | `nexus-sync` | None | Static tile | `TRAIT_ONLY` | `InMemoryRelay` only; **no self-hosted server / TLS transport** |
| Sync | `FR-SYNC-03` | `nexus-sync` | None | None | `ENGINE_REAL` | Chunked AEAD & binary conflict copies exist; no live net |
| Stor | `FR-STOR-01` | `nexus-storage` | None | None | `ENGINE_REAL` | Read-only analytics exist; no charts/UI |
| Stor | `FR-STOR-02` | `nexus-storage` | None | None | `ENGINE_REAL` | Dry-run approval-gated recs exist; no UI |
| Priv | `FR-PRIV-01` | `nexus-crypto` + `nexus-storage` | None | Static tile | `ENGINE_REAL` | Crypto primitives exist; SQLite at-rest encryption/purge UI pending |
| WF | `FR-WF-01` | `nexus-workflows` | None | None | `ENGINE_REAL` | Allowlisted dry-run + `EC-16` + audit log; no UI |
| WF | `FR-WF-02` | `nexus-workflows` + `nexus-sync` | None | None | `TRAIT_ONLY` | No real networked cross-device sync yet |
| PLG | `FR-PLG-01` | `nexus-plugins` | None | None | `ENGINE_REAL` | Manifest/broker exist; **no WASM sandbox runtime** |
| Ops | `FR-OPS-01` | Docs/`.github`/`.agents` | — | — | `CI_LOCAL_PARTIAL` | Hygiene/docs drift (`DEBT-001`–`004`, `DEBT-011`) |
| Ops | `FR-OPS-02` | `.github/workflows/` | — | — | `CI_LOCAL_PARTIAL` | Tag-pinned actions (`SEC-003`), live branch protection unverified |
| Ops | `FR-OPS-03` | `build-matrix.yml` | — | — | `CI_LOCAL_PARTIAL` | `6073bae` untested live on GitHub Actions (`DEBT-005`) |
| Ops | `FR-OPS-04` | `build-matrix.yml` / `release.yml` | — | — | `CI_LOCAL_PARTIAL` | Unsigned; release gates incomplete (`DEBT-014`) |

---

## 4. Non-Functional Requirements (`12` `NFR-*`) & Open Questions (`9` `OQ-*`)

- **`NFR-PERF-01`–`05`, `NFR-RES-01`, `NFR-REL-01`, `NFR-A11Y-01`, `NFR-I18N-01`, `NFR-QUAL-01`:** Engine-level pieces and Stage 0 synthetic benchmarks exist, **but zero end-to-end connected-app benchmarks, device tests, or coverage measurements (`cargo-llvm-cov`!) have been run against the real integrated app**. Status: `NOT_MET` / `CI_LOCAL_PARTIAL` until Stages 9–10.
- **`NFR-SEC-01` & `NFR-LIC-01`:** Verified **clean** for current Rust workspace (`cargo deny check` = 0, `cargo audit` = 0 CVEs, 0 `unsafe`, Apache-2.0) — ongoing re-checks required as native deps are added.
- **`OQ-01`–`OQ-09` Live Status:**
  - Resolved: `OQ-01` (Tantivy `0.27`), `OQ-02` (`i8` `NXV1`), `OQ-07` (Apache-2.0), `OQ-09` (Antigravity format).
  - Partially resolved / active: `OQ-03` (ADR-002 chosen, codegen missing), `OQ-04` (text/CSV only; binary format libs open), `OQ-05` (`C:\nexus-bench` used, env var unset), `OQ-06` (`ENV-02`–`05` missing), `OQ-08` (**local AI runtime unselected**).

---

## 5. Findings Logged & Next Step
- **`DEBT-016` (Medium — Stale Traceability):** `ACCEPTANCE_MATRIX.md` still shows `planned` on all `46` `FR-*`, `12` `NFR-*`, and `20` `EC-*` rows, and historical `P0.1/S1` changelog cited `56` instead of `58` (`46 + 12`) requirements.
- **Note:** Detailed per-subsystem functional verification follows in `S0-P0.2-02` through `S0-P0.2-09`; baseline test execution follows in `S0-P0.3-01`.
- **Next Proposed Subphase (NOT Started):** **`S0-P0.2-02` — Functional Audit: All 16 UI Views, Interactions, States & Controls** (`READY`, awaiting explicit approval).
