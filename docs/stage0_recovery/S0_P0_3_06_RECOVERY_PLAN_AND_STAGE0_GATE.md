# S0-P0.3-06 — Recovery Plan, Estimates, Token Ceilings & Stage 0 Exit Gate

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.3 (`Verification and Planning`) → `S0-P0.3-06` *(final subphase of Stage 0)*
- **Owner:** Principal Architect
- **Status:** `VALIDATED` *(Phase `P0.3` & **Stage 0** closed with explicit user approval)*
- **Date:** 2026-12-22
- **Note on Estimates:** All hour and token figures below are **planning ceilings / provisional estimates**, not measured actuals. Machine build/test time is separate from model token usage.

---

## 1. Per-Stage Recovery Estimates & Token Ceilings (Stages 1–11)

| Stage | Name | Subphases | Complexity Tier | Est. Eng. Hours | Token Ceiling / Subphase | Key Entry Prerequisite |
|---:|---|---:|---|---:|---:|---|
| **1** | Engineering Foundation | 6 | Small–Moderate | `8–16 h` | `2k–8k` | Stage 0 approved |
| **2** | Rust–Flutter Integration | 8 | Complex–Major | `36–64 h` | `8k–18k` | `ENV-02`/`ENV-03` or CI + `frb_codegen =2.13.0` |
| **3** | Filesystem and Storage | 6 | Moderate–Complex | `18–34 h` | `5k–12k` | Stage 2 live bridge (`BUG-001/002/004`) |
| **4** | Search & Content Intelligence | 6 | Complex–Major | `30–58 h` | `8k–18k` | Stage 3 + `ENV-05` / SPDX-clean libs (`OQ-04`) |
| **5** | Semantic Search & AI | 6 | Complex–Major | `30–58 h` | `8k–18k` | Stage 4 + **`OQ-08`** local AI runtime decision |
| **6** | Editing | 5 | Complex–Major | `26–52 h` | `8k–18k` | Stage 5 + `OQ-04` editing libs |
| **7** | Organization & Automation | 3 | Moderate–Complex | `12–24 h` | `5k–12k` | Stage 6 |
| **8** | Security, Privacy & Sync | 3 | Complex–Major | `20–40 h` | `8k–18k` | Stage 7 + self-hosted relay host / keystore specs |
| **9** | Cross-Platform & UX | 4 | Complex | `20–36 h` | `8k–12k` | Stage 8 + CI/device test targets |
| **10** | Quality & Acceptance | 4 | Complex | `18–34 h` | `8k–12k` | Stage 9 + fixtures + `cargo-fuzz` runner |
| **11** | Production Release | 2 | Moderate–Complex | `8–16 h` | `5k–12k` | Stage 10 + signing secrets & release approval |
| **Total** | **Stages 1–11** | **53** | — | **`~226–432 h`** | Per-subphase capped | *(Excludes external cert/review lead times)* |

## 2. Stage 0 Exit Gate Checklist (`21 / 21` Subphases Complete)
- [x] **`P0.1` Repository Audit (`6/6` `VALIDATED`):** Git/history (`57` commits, `350` files, `0` secrets/artifacts), 21-crate acyclic DAG (`cargo deny` & `cargo audit` exit `0`), Flutter 12-file audit, `.agents/` (4 `AGENTS.md`, 12 roles, 20 valid skills), 5 CI workflows, live Windows SDK/disk/RAM audit (`flutter doctor -v`, `rustup show`).
- [x] **`P0.2` Functional Audit (`9/9` `VALIDATED`):** `46` `FR-*` / `12` `NFR-*` / `20` `EC-*` / `9` `OQ-*` traceability, 16-view UI matrix (`2/16` partial, `14/16` static, `0` mocks), filesystem/storage, indexer/Tantivy search, documents/media, semantic/AI/knowledge, editors/recovery, org/sync/crypto/security/jobs, programmatic stubs/mocks/dead-code sweep.
- [x] **`P0.3` Verification & Planning (`6/6` delivered):** Baseline `7/7` pass (`81/81` Rust, `13/13` Flutter, `build web --release`, `93.0s`), `33` unique defects classified (`2` Crit, `7` High, `14` Med, `8` Low, `2` Info), all **6/6 permanent master registers** created (`PROJECT_STATUS.md`, `GAP_ANALYSIS.md`, `REQUIREMENT_TRACEABILITY.md`, `IMPLEMENTATION_REGISTER.md`, `TEST_EVIDENCE.md`, `KNOWN_LIMITATIONS.md`).
- [x] **Final User Approval:** Close `S0-P0.3-06`, Phase `P0.3`, and **Stage 0** *(approved; committed baseline)*.

## 3. Recommended Stage 1 Entry — First Approved Code/Config Subphase
**`S1-P1.1-01` — Config & Repo Hygiene**
- **Scope:** Fix `.gitattributes` (LF enforcement, `DEBT-002`), ignore `*.nxrs` (`DEBT-006`), align `apps/nexus_app/pubspec.yaml` version (`0.1.0+1`) and description (`DEBT-001`), fix stale lines in `README.md`, `TODO.md`, and `GITHUB_POLICIES.md` (`DEBT-003`/`DEBT-014` doc line), update `ACCEPTANCE_MATRIX.md` stale counts (`DEBT-016` doc note), and document persistent `CARGO_TARGET_DIR=C:\nexus-bench\target` helper/env note (`DEBT-015`).
- **Exclusions:** No bridge codegen, no crate API changes, no CI workflow logic edits (reserved for `S1-P1.3`).
- **Acceptance Criteria:** `git diff` clean, `cargo fmt/clippy/test` + `flutter analyze/test` stay green, `pubspec.yaml` matches `Cargo.toml`/`nexus.iss` (`0.1.0`).
- **Est.:** `1–2 h` engineering · **Token ceiling:** `2,000–5,000`.
