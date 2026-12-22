# NEXUS — Master Requirement Traceability Register

**Status Enum:** `NOT_STARTED` · `READY` · `IN_PROGRESS` · `BLOCKED` · `IMPLEMENTED` · `TESTING` · `FAILED` · `PASSED` · `VALIDATED` · `APPROVED` · `DEFERRED` · `CANCELLED`  
**Baseline Commit:** `6073bae` · **Last Updated:** 2026-12-22 (`S0-P0.3-03`)  
**Source Spec:** [NEXUS_REQUIREMENTS.md](requirements/NEXUS_REQUIREMENTS.md) (`46` `FR-*`, `12` `NFR-*`, `20` `EC-*`) · **Audit Detail:** [S0_P0_2_01](stage0_recovery/S0_P0_2_01_REQUIREMENTS_TRACEABILITY_AUDIT.md)

> **Honesty Rule:** No requirement is marked `VALIDATED` until its real backend, `nexus-api` endpoint, Flutter UI, tests, and acceptance evidence all pass end-to-end.

## 1. Functional Requirements (`FR-*` → `FEAT-*` → Module → API → UI → Subphase → Test → Status)

| Req ID | Feat ID | Rust Module(s) | `nexus-api` | UI View | Target Subphase(s) | Test ID(s) | Status |
|---|---|---|---|---|---|---|---|
| `FR-UI-01` | `FEAT-UI-THEME` | — | — | All / Settings | `S9-P9.2-02` | `TEST-FL-A11Y` | `IMPLEMENTED` *(in-memory)* |
| `FR-UI-02` | `FEAT-UI-SHELL` | — | — | Shell | `S9-P9.2-01` | `TEST-FL-SHELL` | `IMPLEMENTED` *(no drag/drop/routes)* |
| `FR-UI-03` | `FEAT-UI-16VIEWS` | — | — | All 16 views | `S2-P2.3-02`, `S9-P9.2-01` | `TEST-FL-SHELL` | `BLOCKED` *(`14/16` static, `BUG-005`)* |
| `FR-UI-04` | `FEAT-UI-PROGRESS` | `nexus-jobs` | Missing | Activity / Global | `S2-P2.3-02` | `TEST-E2E-JOBS` | `NOT_STARTED` |
| `FR-ARCH-01` | `FEAT-XPLAT` | All | — | Platform Profile | `S9-P9.1-01/02` | `TEST-CI-MATRIX` | `IN_PROGRESS` *(`6073bae` CI pending)* |
| `FR-ARCH-02` | `FEAT-BRIDGE` | `nexus-api`, `nexus-frb-glue` | 2 fns only | `UnlinkedEngineRepository` | `S2-P2.1-01`–`P2.3-01` | `TEST-FFI-CONTRACT` | `FAILED` *(`BUG-001/002/004`)* |
| `FR-ARCH-03` | `FEAT-DAG` | 20 core + 1 leaf | `registered_modules` | Home | `S0-P0.1-02` | `TEST-RS-DAG` | `PASSED` *(acyclic `21/21`)* |
| `FR-ARCH-04` | `FEAT-STORE-IDX` | `nexus-storage`, `nexus-search` | Missing | — | `S2-P2.2-01/02` | `TEST-RS-STORE`, `TEST-RS-SRCH` | `IMPLEMENTED` *(engine only)* |
| `FR-ARCH-05` | `FEAT-JOBS` | `nexus-jobs` | Missing | Activity | `S2-P2.2-01`, `S3-P3.2-02` | `TEST-RS-JOBS` | `IMPLEMENTED` *(in-memory)* |
| `FR-FM-01` | `FEAT-ROOTS` | `nexus-filesystem`, `nexus-storage` | Missing | Browse / Settings | `S3-P3.1-01`–`02` | `TEST-RS-FS` | `IMPLEMENTED` *(no OS volumes, `BUG-007`)* |
| `FR-FM-02` | `FEAT-WATCH` | `nexus-indexer` | Missing | Activity | `S3-P3.2-01`–`02` | `TEST-RS-WATCH` | `IMPLEMENTED` *(`BUG-010`)* |
| `FR-FM-03` | `FEAT-SAFEOPS` | `nexus-filesystem` | Missing | Browse | `S3-P3.3-01`–`02` | `TEST-RS-FS` | `IMPLEMENTED` *(no Trash/undo runner)* |
| `FR-FM-04` | `FEAT-META-PREV` | `nexus-metadata` | Missing | Browse / Docs / Media | `S4-P4.2-01/02` | `TEST-RS-META` | `BLOCKED` *(`BUG-003/007`)* |
| `FR-FM-05` | `FEAT-DUPES` | `nexus-storage`, `nexus-media` | Missing | Storage / Images | `S7-P7.1-01` | `TEST-RS-STORE` | `IMPLEMENTED` *(exact hash only)* |
| `FR-FM-06` | `FEAT-TAGS-COLL` | `nexus-storage` | Missing | Collections | `S7-P7.1-01` | `TEST-RS-STORE` | `IMPLEMENTED` *(engine only)* |
| `FR-SRCH-01` | `FEAT-SEARCH` | `nexus-search` | Missing | Search | `S4-P4.1-01`–`02` | `TEST-RS-SRCH` | `FAILED` *(`BUG-008/009`)* |
| `FR-SRCH-02` | `FEAT-RECONCILE` | `nexus-search`, `nexus-indexer` | Missing | Search / Settings | `S4-P4.1-01` | `TEST-RS-SRCH` | `FAILED` *(`BUG-008` empty body)* |
| `FR-CI-01` | `FEAT-DOC-EXT` | `nexus-documents` | Missing | Documents | `S4-P4.3-01` | `TEST-RS-DOC` | `BLOCKED` *(text only, `BUG-003`)* |
| `FR-CI-02` | `FEAT-OCR` | `nexus-documents` | Missing | Documents | `S4-P4.3-01` | `TEST-EVAL-OCR` | `NOT_STARTED` *(`UnavailableBackend`)* |
| `FR-CI-03` | `FEAT-IMG-INT` | `nexus-media` | Missing | Images | `S4-P4.3-02` | `TEST-RS-MEDIA` | `NOT_STARTED` *(math only)* |
| `FR-CI-04` | `FEAT-AUD-INT` | `nexus-media` | Missing | Audio | `S4-P4.3-02` | `TEST-EVAL-STT` | `NOT_STARTED` *(`UnavailableMediaBackend`)* |
| `FR-CI-05` | `FEAT-VID-INT` | `nexus-media` | Missing | Videos | `S4-P4.3-02` | `TEST-RS-MEDIA` | `NOT_STARTED` *(`UnavailableMediaBackend`)* |
| `FR-CI-06` | `FEAT-HYBRID` | `nexus-semantic` | Missing | Search | `S5-P5.1-01`–`02` | `TEST-RS-SEM` | `BLOCKED` *(no embedder, `OQ-08`)* |
| `FR-AI-01` | `FEAT-AI-TRAITS` | `nexus-ai` | Missing | AI Workspace | `S5-P5.2-01` | `TEST-RS-AI` | `IMPLEMENTED` *(traits only)* |
| `FR-AI-02` | `FEAT-LOCAL-AI` | `nexus-ai` | Missing | AI Workspace / Settings | `S5-P5.2-01` | `TEST-EVAL-AI` | `BLOCKED` *(no runtime, `OQ-08`)* |
| `FR-AI-03` | `FEAT-CLOUD-GATE` | `nexus-ai` | Missing | Settings / AI | `S5-P5.2-02` | `TEST-RS-AI` | `IMPLEMENTED` *(`InMemoryConsentGate`, `DEBT-018`)* |
| `FR-AI-04` | `FEAT-RAG` | `nexus-ai` | Missing | AI Workspace | `S5-P5.2-02` | `TEST-EVAL-RAG` | `IMPLEMENTED` *(no live LLM)* |
| `FR-AI-05` | `FEAT-CLASS-REC` | `nexus-ai`, `nexus-knowledge` | Missing | Collections / KG | `S5-P5.3-02` | `TEST-EVAL-AI` | `IMPLEMENTED` *(deterministic only)* |
| `FR-AI-06` | `FEAT-KG` | `nexus-knowledge`, `nexus-storage` | Missing | Knowledge Graph | `S5-P5.3-01` | `TEST-RS-KG` | `IMPLEMENTED` *(no extractor/UI)* |
| `FR-AI-07` | `FEAT-PROMPT-FW` | `nexus-ai` | Missing | AI Workspace | `S5-P5.2-02` | `TEST-EVAL-INJ` | `IMPLEMENTED` *(corpus tested, no LLM)* |
| `FR-ED-01` | `FEAT-EDIT-CORE` | `nexus-editor` | Missing | Editors | `S6-P6.1-01` | `TEST-RS-EDIT` | `IMPLEMENTED` *(engine only)* |
| `FR-ED-02` | `FEAT-EDIT-FMT` | `nexus-editor` | Missing | Editors | `S6-P6.2-01`–`P6.3-01` | `TEST-RS-EDIT-RT` | `BLOCKED` *(UTF-8 text/CSV only)* |
| `FR-ED-03` | `FEAT-EDIT-RT` | `nexus-editor` | Missing | Editors | `S6-P6.4-01` | `TEST-RS-EDIT-RT` | `IMPLEMENTED` *(UTF-8 text/CSV only)* |
| `FR-SYNC-01` | `FEAT-KEY-ID` | `nexus-crypto`, `nexus-sync` | Missing | Sync / Settings | `S8-P8.1-01` | `TEST-RS-CRYPTO` | `IMPLEMENTED` *(no OS keystore)* |
| `FR-SYNC-02` | `FEAT-E2E-RELAY` | `nexus-sync` | Missing | Sync | `S8-P8.2-01` | `TEST-RS-SYNC` | `BLOCKED` *(`InMemoryRelay`, `DEBT-020`)* |
| `FR-SYNC-03` | `FEAT-SYNC-OPS` | `nexus-sync` | Missing | Sync | `S8-P8.2-02` | `TEST-RS-SYNC` | `IMPLEMENTED` *(push only, no net)* |
| `FR-STOR-01` | `FEAT-STOR-AN` | `nexus-storage` | Missing | Storage Intel | `S7-P7.2-01` | `TEST-RS-STORE` | `IMPLEMENTED` *(engine only)* |
| `FR-STOR-02` | `FEAT-CLEANUP` | `nexus-storage` | Missing | Storage Intel | `S7-P7.2-01` | `TEST-RS-STORE` | `IMPLEMENTED` *(engine only)* |
| `FR-PRIV-01` | `FEAT-PRIVACY` | `nexus-crypto`, `nexus-storage` | Missing | Settings | `S8-P8.1-01` | `TEST-SEC-PRIV` | `BLOCKED` *(SQLite unencrypted, `DEBT-017`)* |
| `FR-WF-01` | `FEAT-WF-ENGINE` | `nexus-workflows` | Missing | Workflows | `S7-P7.3-01` | `TEST-RS-WF` | `IMPLEMENTED` *(no daemon/UI)* |
| `FR-WF-02` | `FEAT-WF-SYNC` | `nexus-workflows`, `nexus-sync` | Missing | Workflows / Sync | `S8-P8.2-02` | `TEST-E2E-WF` | `NOT_STARTED` |
| `FR-PLG-01` | `FEAT-PLUGINS` | `nexus-plugins` | Missing | Settings | `S8-P8.2-02` | `TEST-RS-PLG` | `IMPLEMENTED` *(no WASM sandbox)* |
| `FR-OPS-01` | `FEAT-OPS-REPO` | Docs / `.github` / `.agents` | — | — | `S1-P1.1-01`–`P1.2-02` | `TEST-CI-GOV` | `IMPLEMENTED` *(`DEBT-001..004, 011`)* |
| `FR-OPS-02` | `FEAT-OPS-CI` | `.github/workflows/` | — | — | `S1-P1.3-01` | `TEST-CI-SEC` | `IMPLEMENTED` *(`SEC-003`, `DEBT-013`)* |
| `FR-OPS-03` | `FEAT-OPS-MAT` | `build-matrix.yml` | — | — | `S1-P1.3-02` | `TEST-CI-MATRIX` | `IN_PROGRESS` *(`6073bae` untested live)* |
| `FR-OPS-04` | `FEAT-OPS-REL` | `release.yml`, `nexus.iss` | — | — | `S11-P11.1-01` | `TEST-CI-REL` | `BLOCKED` *(unsigned, `DEBT-014`)* |

## 2. Non-Functional Requirements (`NFR-*`)

| Req ID | Current Evidence | Status | Target Gate |
|---|---|---|---|
| `NFR-PERF-01`..`05` | Stage 0 synthetic search/vector/bridge benchmarks only; no connected-app measurement | `NOT_STARTED` | `S10-P10.1-01` |
| `NFR-RES-01` | `nexus-jobs::evaluate_policy` exists; no OS probes | `IMPLEMENTED` | `S10-P10.1-01` |
| `NFR-REL-01` | Fault-injection partial in unit tests; no crash/disk-full E2E | `IMPLEMENTED` | `S10-P10.2-01` |
| `NFR-SEC-01` | `cargo audit` 0 CVEs, `0` `unsafe`, `0` secrets; Actions tag-pinned (`SEC-003`) | `PASSED` *(Rust baseline)* | `S10-P10.2-01` |
| `NFR-QUAL-01` | `81/81` Rust, `13/13` Flutter; coverage (`cargo-llvm-cov`) not yet run | `TESTING` | `S10-P10.3-01` |
| `NFR-A11Y-01` | Shell RTL & 200% text-scale tests pass; full WCAG AA audit pending | `IMPLEMENTED` | `S9-P9.2-02` |
| `NFR-I18N-01` | Unicode paths/search tested in Rust/Dart; no ARB `l10n` | `IMPLEMENTED` | `S9-P9.2-02` |
| `NFR-LIC-01` | Apache-2.0, `cargo deny check` exit `0`, 210 3rd-party SPDX clean | `PASSED` *(baseline)* | `S11-P11.1-01` |


---

## 3. Stage 11 Recovery Traceability Delta (`S11-P11.2-01`, 2026-12-22 — Historical Stage 0 Table Above Preserved)

- **Upgraded to `VALIDATED` (pure-Rust engine + connected UI/widget/Web tests; see [STAGE10_ACCEPTANCE_REPORT.md](STAGE10_ACCEPTANCE_REPORT.md) & [TEST_EVIDENCE.md](TEST_EVIDENCE.md)):**
  - `FR-UI-01`, `FR-UI-02`, `FR-UI-03` (`16/16` live-wired views; Light/Dark/RTL/200% scale matrix in `S9-P9.2-02`)
  - `FR-ARCH-03`, `FR-ARCH-04`, `FR-FM-01`..`06`, `FR-SRCH-01`, `FR-SRCH-02` (`e2e_acceptance.rs` + `search_bench`)
  - `FR-AI-03`, `FR-AI-05`, `FR-AI-06`, `FR-AI-07` (`DEBT-018` SQLite `consent_grants`, `security_attack_suite.rs`, `KG` ingestion + approval-gated tag plan)
  - `FR-ED-01`, `FR-ED-03` (UTF-8 text/MD/CSV/TSV, stored method-0 Office, PCM16 WAV non-destructive export, `NXRS` recovery & `EC-11` conflict copies)
  - `FR-STOR-01`, `FR-STOR-02`, `FR-WF-01` (dry-run storage breakdowns, cleanup filters, `EC-16` workflow firewall)
- **Remains `BLOCKED` / `PARTIAL` pending native/infra blockers:**
  - `FR-ARCH-02` (native `cdylib` refresh `DEBT-007`), `FR-CI-01`..`06` & `FR-AI-02` (`BUG-003`/`ENV-05`), `FR-PRIV-01` (`DEBT-017`), `FR-SYNC-02` (`DEBT-020` WAN relay), `FR-OPS-03` (`ENV-04`), `FR-OPS-04` (unsigned CI, `S11_DISTRIBUTION_AUDIT.md`).
