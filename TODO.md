# NEXUS — Action & Prerequisite Ledger

Status labels: `planned` · `in progress` · `blocked` · `implemented` · `tested` · `validated` · `released`.

## Stage 0 — P0.1
- [x] **P0.1/S1**: Inspect workspace/environment and present plan (`validated` via user approval)
- [x] **P0.1/S1**: Author `NEXUS_REQUIREMENTS.md`, `ACCEPTANCE_MATRIX.md`, `ROADMAP.md`, `TODO.md`, `CHANGELOG.md` and run traceability check (`validated` — user sign-off received)
- [x] **P0.1/S2**: Author `PLATFORM_MATRIX.md`, `FORMAT_MATRIX.md`, and `P0_2_RESEARCH_BRIEF.md` (`validated` — Phase P0.1 closed with user approval)

## Stage 0 — P0.2
- [x] **P0.2/S1**: Rust search & vector benchmark harness (SQLite FTS5 vs Tantivy + exact `f32`/`i8`/HNSW across 10k/100k/500k; unit tests & report complete — `validated` with user sign-off)
- [x] **P0.2/S2**: Flutter–Rust bridge prototype (`dart:ffi` ↔ Rust `cdylib`, 10k stress bench, `wasm32` check, `OQ-03` draft ADR — `validated` with user sign-off)
- [x] **P0.2/S3**: Dependency, OCR/media/editing, AI runtime, licensing & security audit (209-crate SPDX scan, `OQ-04`/`OQ-08` draft matrices, `P0_2_STAGE_SUMMARY.md` — `validated`, Phase P0.2 closed with user sign-off)

## Stage 0 — P0.3
- [x] **P0.3/S1**: Final ADRs (`ADR-001`–`ADR-005`), 20-module architecture & typed API/bridge contracts (`validated` with user sign-off)
- [x] **P0.3/S2**: Canonical SQLite DDL, Tantivy outbox, security/privacy/E2E sync spec, adaptive UI & benchmark budgets (`validated` — **Phase P0.3 & Stage 0 closed** with user sign-off)

## Stage 1 — P1.1
- [x] **P1.1/S1**: Git init, monorepo layout, `.gitignore`, 20-module Rust workspace scaffold + tests (`validated` — commit `9b34530`, user sign-off)
- [x] **P1.1/S2**: Flutter app scaffold (6 platforms), typed Dart contracts, bootstrap UI, Web release build & `BRIDGE_SETUP_NOTES.md` (`validated` — commit `8e42b96`, **Phase P1.1 closed** with user sign-off)

## Stage 1 — P1.2
- [x] **P1.2/S1**: Verified Antigravity rules (`AGENTS.md`), 12 specialist agent charters, 12 reusable skills & 8 workflow runbook skills (`validated` — commit `4370db3`, user sign-off)
- [x] **P1.2/S2**: Repository governance docs (`CONTRIBUTING.md`, `SECURITY.md`, `CODE_OF_CONDUCT.md`) & GitHub issue/PR templates (`validated` — commit `9d32762`, **Phase P1.2 closed** with user sign-off)

## Stage 1 — P1.3
- [x] **P1.3/S1**: GitHub Actions workflows (CI, security/audit, perf, selective/all-platform build matrix, release), `deny.toml`, `GITHUB_POLICIES.md` & local validation (`validated` — commit `108e76f`, user sign-off)
- [ ] **P1.3/S2**: GitHub remote repo creation (`https://github.com/dayatin/NEXUS.git`), branch/security policies & live Actions run (`in progress` — `main` pushed; verify live Actions run & branch protection settings on GitHub since `gh` CLI is not installed locally)

## Stage 2 — P2.1
- [x] **P2.1/S1**: Material 3 design tokens, theme switcher, responsive 3-breakpoint shell & 16 honest view routes (`validated` — commit `6040f4b`, user sign-off)
- [x] **P2.1/S2**: Reusable responsive components, `Ctrl/Cmd+K` palette, RTL & 200% text-scale a11y verification (`validated` — commit `456f974`, **Phase P2.1 closed** with user sign-off)

## Stage 2 — P2.2
- [x] **P2.2/S1**: 6-platform shell metadata/branding hardening, PWA manifest & runtime platform capability detector (`validated` — commit `f67d566`, **Phase P2.2 closed** with user sign-off)

## Stage 2 — P2.3
- [x] **P2.3/S1**: Canonical SQLite storage (`nexus-storage`), 18-table migrations, integrity checks & `search_outbox` (`validated` — commit `ccefdf0`, user sign-off)
- [x] **P2.3/S2**: Bounded job scheduler (`nexus-jobs`), adaptive resource throttling hooks & diagnostics (`validated` — commit `7684218`, **Phase P2.3 & Stage 2 closed** with user sign-off)

## Stage 3 — P3.1
- [x] **P3.1/S1**: Safe path guards, symlink-loop-safe discovery & atomic write primitives (`nexus-filesystem`) (`validated` — commit `a3ff879`, user sign-off)
- [x] **P3.1/S2**: Metadata sniffing/SHA-256 (`nexus-metadata`), duplicate hash query (`nexus-storage`), & incremental indexer reconciliation (`nexus-indexer`) (`validated` — commit `3c0b0c4`, **Phase P3.1 closed**; live `notify` watcher tracked below)
- [x] **P3.1-follow-up**: Live OS watcher adapter (`notify 9.0.1`) feeding `index_storage_root` (`validated` — `RootWatcher` w/ bounded queue & debounce, integration test green)

## Stage 3 — P3.2
- [x] **P3.2/S1**: Tags, manual/smart collections, browse/sort filters, duplicate reclaimable-bytes report & safe rename/copy/move helpers (`validated` — commit `821760e`, **Phase P3.2 closed**)

## Stage 3 — P3.3
- [x] **P3.3/S1**: Rebuildable Tantivy `0.27` search engine, `search_outbox` consumer, BM25/fuzzy/facet filters & rebuild-from-SQLite (`validated` — commit `92d6688`, **Phase P3.3 & Stage 3 closed**)

## Stage 4 — P4.1
- [x] **P4.1/S1**: Safe bounded text/Markdown/CSV/TSV extraction & citation-anchored chunking (`nexus-documents`) (`validated` — commit `1a8f24e`, user sign-off)
- [x] **P4.1/S2**: PDF/DOCX/ODT/XLSX/OCR provider traits & safe archive extraction guard (`EC-09`) (`validated` — commit `944e15e`, **Phase P4.1 closed**)

## Stage 4 — P4.2
- [x] **P4.2/S1**: Media safety caps, perceptual dHash, audio waveforms, scene boundaries & STT/decoder traits (`nexus-media`) (`validated` — commit `9e853e6`, **Phase P4.2 closed**)

## Stage 4 — P4.3
- [x] **P4.3/S1**: Permission-aware `i8` quantized vector store (`NXV1` w/ SHA-256), compaction, `EmbeddingProvider` trait & RRF hybrid fusion (`nexus-semantic`) (`validated` — commit `0cc9879`, **Phase P4.3 & Stage 4 closed**)

## Stage 5 — P5.1
- [x] **P5.1/S1**: Model registry (SPDX + SHA-256 validation), unified 5 ADR-005 provider traits, default-OFF cloud consent gate & resource-aware router (`nexus-ai`) (`validated` — commit `63abdd1`, **Phase P5.1 closed**)

## Stage 5 — P5.2
- [x] **P5.2/S1**: Prompt-injection firewall & verifiable RAG citation grounding (`nexus-ai`) + SQLite `chunks`/`kg_*` repo (`nexus-storage`) & relational-projection graph (`nexus-knowledge`) (`validated` — commit `49170fc`, **Phase P5.2 closed**)

## Stage 5 — P5.3
- [x] **P5.3/S1**: Deterministic classification (`nexus-ai`), explainable cross-doc recommendations (`nexus-knowledge`) & `ai_evals` suite (`FR-AI-03`, `EC-15/16/19`) (`validated` — commit `9c4ec84`, **Phase P5.3 & Stage 5 closed**)

## Stage 6 — P6.1
- [x] **P6.1/S1**: Edit sessions, bounded undo/redo, `NXRS` autosave/crash recovery & external-edit conflict copies (`nexus-editor`) (`validated` — commit `5eef124`, **Phase P6.1 closed**)

## Stage 6 — P6.2
- [x] **P6.2/S1**: Pure-Rust TXT/Markdown/CSV/TSV editors (BOM, CRLF, quoting & formula guard) + honest PDF/DOCX/ODT/XLSX traits (`nexus-editor`) (`validated` — commit `59c1d65`, **Phase P6.2 closed**)

## Stage 6 — P6.3
- [x] **P6.3/S1**: Bounded image pixel ops, NaN-safe audio PCM ops, video edit-plan `NFR-LIC-01` codec guards & `MediaExporter` traits (`nexus-editor`) (`validated` — commit `bca87eb`, **Phase P6.3 closed**)

## Stage 6 — P6.4
- [x] **P6.4/S1**: Golden round-trip fidelity, recovery, conflict & 50k-line/20k-row scale validation; UTF-8 `txt`/`md`/`csv`/`tsv` promoted to `FullRoundTrip` (`validated` — commit `005f4d8`, **Phase P6.4 & Stage 6 closed**)

## Stage 7 — P7.1
- [x] **P7.1/S1**: Audited RustCrypto `XChaCha20-Poly1305` AEAD, `Argon2id` KDF, AAD-bound key wrapping, `Zeroize` keys & Ed25519 device identity (`nexus-crypto`, 27/27 permissive SPDX verified) (`validated` — commit `693f80a`, **Phase P7.1 closed**)

## Stage 7 — P7.2
- [x] **P7.2/S1**: Zero-knowledge E2E encrypted sync protocol, selective sync, resumable chunks, Ed25519 device revocation & binary conflict copies (`nexus-sync`) (`validated` — commit `596250c`, **Phase P7.2 closed**)

## Stage 7 — P7.3
- [x] **P7.3/S1**: Read-only storage summary, large/stale/missing queries & approval-gated `dry_run` cleanup recommendations (`nexus-storage`) (`validated` — commit `15489e3`, **Phase P7.3 & Stage 7 closed**)

## Stage 8 — P8.1
- [x] **P8.1/S1**: Safe workflow engine with typed allowlisted actions, default `dry_run`, approval gates, `EC-16` untrusted-content firewall & SQLite `audit_log` (`nexus-workflows`) (`validated` — commit `d32d775`, **Phase P8.1 closed**)

## Stage 8 — P8.2
- [x] **P8.2/S1**: Signed plugin manifests, API/SPDX gates & deny-by-default capability broker (`nexus-plugins` — 20/20 DAG modules implemented) (`validated` — commit `8535de5`, **Phase P8.2 & Stage 8 closed**)

## Stage 9 — P9.1
- [x] **P9.1/S1**: Full Rust (79/79 + `--release` + `wasm32`) & Flutter (13/13 + web release) regression, `cargo-audit` (0 CVEs), `cargo-deny` (0 3rd-party failures; 20 `nexus-*` await `OQ-07`), secrets/unsafe/SPDX audit & `P9_1_VERIFICATION_AND_AUDIT_REPORT.md` (`validated` — commit `ecce5c1`, **Phase P9.1 closed**)

## Stage 9 — P9.2
- [x] **P9.2/S1**: `RELEASE_READINESS_v0.1.0.md`, `docs/ONBOARDING.md` & updated `README.md` (`validated` — commit `147d9d2`, **local Stages 0–9 foundation closed**; `v0.1.0` pre-release — **NOT** tagged/signed/`released`)
- [ ] **P9.2/S2**: Signed cross-OS installers, `git tag v0.1.0` & GitHub Release publication (`blocked` — awaiting native SDKs/runners, live CI checks, release gates & signing secrets; `OQ-07` Apache-2.0 resolved)

## Environment Prerequisites (Flagged from S1 Inspection)
- [ ] **ENV-01** (`active constraint`): `I:` drive has **15.79 GB free**; `C:` has **53.28 GB free** (`C:\nexus-bench` = `8.1 GB`). Keep `CARGO_TARGET_DIR=C:\nexus-bench\target` (consider setting persistently as a user env var — `DEBT-015`).
- [ ] **ENV-02** (`planned` before P0.2/P2.2): Install Visual Studio Build Tools ("Desktop development with C++" workload) for Flutter Windows desktop & Rust MSVC linking.
- [ ] **ENV-03** (`planned` before P0.2/P2.2): Install Android `cmdline-tools` (Flutter doctor currently flags Android toolchain missing; `adb` is present).
- [ ] **ENV-04** (`planned` before P1.3): Install GitHub CLI (`gh`) or confirm web/git-only GitHub management.
- [ ] **ENV-05** (`planned` before P4.1/P4.2): Install/provision `ffmpeg`, `tesseract`, `cmake`, `ninja` (or adopt bundled/pure-Rust alternatives decided in P0.2).
- [x] **ENV-06** (`validated`): Local Git repository initialized (`git init`), Apache-2.0 `LICENSE` added, and all 20 crates inherit `license.workspace = true` (`OQ-07` resolved; `cargo deny check` exits `0`).
- [ ] **ENV-07** (`planned` for P1.2): Verify exact supported Antigravity custom agent/workflow formats (`OQ-09`).

## Stage 0 Recovery Audit (Master Roadmap v2 — Stages 0–11)
- [x] **S0-P0.1-01**: Repository and Git history audit (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_1_01_REPO_AND_GIT_AUDIT.md`, baseline `6073bae`, 57 commits, 350 tracked files, 0 secrets/artifacts, logged `BUG-001`, `DEBT-001`–`DEBT-006`, `SEC-001`)
- [x] **S0-P0.1-02**: Rust architecture, 21-crate DAG, dependencies & license audit (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_1_02_RUST_ARCH_AND_DEPS_AUDIT.md`, acyclic `21/21`, `cargo deny` & `cargo audit` exit `0`, 0 `unsafe`, logged `BUG-002`, `BUG-003`, `DEBT-007`–`DEBT-009`, `SEC-002`)
- [x] **S0-P0.1-03**: Flutter app, UI, 16-view navigation, contracts & `UnlinkedEngineRepository` audit (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_1_03_FLUTTER_UI_AND_CONTRACTS_AUDIT.md`, 12 `lib/` files / 1,738 LOC, 5 test files / 364 LOC, 0 mocks, logged `BUG-004`–`BUG-006`, `DEBT-010`)
- [x] **S0-P0.1-04**: Antigravity agents, rules, skills (20) & workflow definitions audit (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_1_04_ANTIGRAVITY_SYSTEM_AUDIT.md`, 4/4 `AGENTS.md`, 12 roles, 20/20 valid `SKILL.md`, logged `DEBT-011`, `DEBT-012`)
- [x] **S0-P0.1-05**: GitHub repo, 5 CI workflows, packaging, security policies & release gates audit (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_1_05_GITHUB_CI_AND_RELEASE_AUDIT.md`, 5/5 YAML valid, least-privilege `contents: read`, logged `SEC-003`, `DEBT-013`, `DEBT-014`)
- [x] **S0-P0.1-06**: SDKs, toolchains (`flutter doctor`, Rust targets, native libs), disk & environment audit (`VALIDATED` — **Phase `P0.1` closed** with user approval; report at `docs/stage0_recovery/S0_P0_1_06_ENV_AND_TOOLCHAINS_AUDIT.md`, `C:\nexus-bench` 8.1 GB, `I:` 15.79 GB free, `RAM_FREE` 1.85 GB, logged `DEBT-015`)
- [x] **S0-P0.2-01**: Requirements traceability audit (`FR-*`/`NFR-*`/`REQ-*` vs actual code) (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_2_01_REQUIREMENTS_TRACEABILITY_AUDIT.md`, `46` `FR-*` + `12` `NFR-*` + `20` `EC-*` + `9` `OQ-*`, logged `DEBT-016`)
- [x] **S0-P0.2-02**: Functional audit: all 16 UI views, interactions, states & controls (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_2_02_UI_VIEWS_FUNCTIONAL_AUDIT.md`, 2/16 partial, 14/16 static `planned`, 0/16 linked, 0 mocks)
- [x] **S0-P0.2-03**: Functional audit: filesystem, volumes, storage & safe ops (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_2_03_FILESYSTEM_AND_STORAGE_AUDIT.md`, logged `BUG-007`, `DEBT-017`)
- [x] **S0-P0.2-04**: Functional audit: indexing, watchers & Tantivy search (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_2_04_INDEXING_AND_SEARCH_AUDIT.md`, logged `BUG-008`–`BUG-010`)
- [x] **S0-P0.2-05**: Functional audit: previews, extraction, OCR, audio & video media (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_2_05_DOCUMENTS_AND_MEDIA_AUDIT.md`, confirmed real text/guards/math vs `Unavailable*` stubs)
- [x] **S0-P0.2-06**: Functional audit: AI, embeddings, RAG, citations & knowledge graph (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_2_06_AI_AND_KNOWLEDGE_AUDIT.md`, logged `DEBT-018`)
- [x] **S0-P0.2-07**: Functional audit: format-specific editors, undo/redo & crash recovery (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_2_07_EDITORS_AND_RECOVERY_AUDIT.md`, logged `DEBT-019`)
- [x] **S0-P0.2-08**: Functional audit: organization, workflows, plugins, sync, crypto & security (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_2_08_ORG_SYNC_CRYPTO_SECURITY_AUDIT.md`, logged `DEBT-020`)
- [x] **S0-P0.2-09**: Mocks, stubs, dead code, placeholders & disconnected services sweep (`VALIDATED` — **Phase `P0.2` closed** with user approval; report at `docs/stage0_recovery/S0_P0_2_09_MOCKS_STUBS_DEADCODE_SWEEP.md`, `7` `Unavailable*`, `2` `InMemory*`, `1` `Unlinked*`, `0` deceptive mocks)
- [x] **S0-P0.3-01**: Baseline verification runs (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_3_01_BASELINE_VERIFICATION.md`, Rust `81/81` + clippy/fmt/wasm32, Flutter `13/13` + analyze + web release, all exit `0`, `93.0s`)
- [x] **S0-P0.3-02**: Reproduce and classify defects (`BUG-*`, `DEBT-*`, `SEC-*`) (`VALIDATED` — user approved; report at `docs/stage0_recovery/S0_P0_3_02_DEFECT_CLASSIFICATION.md`, `33` unique findings: `10` BUG, `20` DEBT, `3` SEC)
- [x] **S0-P0.3-03**: Build master registers (`VALIDATED` — user approved; created `docs/REQUIREMENT_TRACEABILITY.md`, `docs/IMPLEMENTATION_REGISTER.md`, `docs/TEST_EVIDENCE.md`)
- [x] **S0-P0.3-04**: Dependencies, native backend gaps & environment blocker register (`VALIDATED` — user approved; created `docs/KNOWN_LIMITATIONS.md`)
- [x] **S0-P0.3-05**: Severity prioritization & gap analysis report (`VALIDATED` — user approved; created `docs/GAP_ANALYSIS.md` and `docs/PROJECT_STATUS.md` — all 6/6 master registers now exist)
- [x] **S0-P0.3-06**: Recovery roadmap, estimates, token ceilings & Stage 0 exit gate (`VALIDATED` — **Phase `P0.3` & Stage 0 closed** with user approval; report at `docs/stage0_recovery/S0_P0_3_06_RECOVERY_PLAN_AND_STAGE0_GATE.md`)
- [x] **S1-P1.1-01**: Config & repo hygiene (`VALIDATED` — user approved; added `.gitattributes`, ignored `*.nxrs`, synced `pubspec.yaml` to `0.1.0+1`, updated stale lines in `README.md`, `TODO.md`, `GITHUB_POLICIES.md`, `ACCEPTANCE_MATRIX.md`)
- [x] **S1-P1.1-02**: Dependency fixes, architecture stabilization, dev commands & Rust/Flutter baseline (`VALIDATED` — **Phase `P1.1` closed** with user approval; cleaned `deny.toml`, updated `docs/ONBOARDING.md`, verified `cargo deny` 0 license warnings + `cargo audit` 0 CVEs; 0 `.rs`/`.dart` files modified)
- [x] **S1-P1.2-01**: Global contract, specialist agent charters (12), rules & engineering standards (`VALIDATED` — user approved; aligned `AGENTS.md`, `crates/AGENTS.md`, and `AGENTS_REGISTRY.md` to Master Roadmap v2, `21` crates, and `nexus-frb-glue` ownership)
- [x] **S1-P1.2-02**: Skills, workflows, progress-tracking templates & approval gates (`VALIDATED` — **Phase `P1.2` closed** with user approval; updated `nexus-wf-release` & `nexus-wf-subphase-implement`, validated 20/20 `SKILL.md` YAML frontmatters, `DEBT-011` resolved)
- [x] **S1-P1.3-01**: GitHub CI hardening & security policies (`VALIDATED` — user approved; pinned Rust `1.99.1`, cached `cargo-deny`/`cargo-audit`, widened `ci.yml` artifact hygiene grep, added `release.yml` `concurrency` & stopped double-zipping `*-setup.exe`; `SEC-003` SHA pinning & live branch protection remain open until `gh`/network lookup)
- [x] **S1-P1.3-02**: Push & verify live Actions CI/matrix readiness (`VALIDATED` — **Stage 1 closed** with user approval; pushed `d4dcbbe` to `origin/main`; live GitHub UI confirmation pending `ENV-04`)
- [x] **S2-P2.1-01**: Validate bridge architecture, toolchain & symbol export plan (`VALIDATED` — user approved; authored `docs/architecture/STAGE2_API_SURFACE_PLAN.md`, updated `BRIDGE_SETUP_NOTES.md`)
- [x] **S2-P2.1-02**: Generate pinned `flutter_rust_bridge` 2.13.0 bindings (`VALIDATED` — **Phase `P2.1` closed** with user approval; pushed to `origin/main`; native `cdylib` link awaits MSVC/`.def` `DEBT-007`)
- [x] **S2-P2.1-03**: Typed Dart DTOs (`nexus_service_dtos.dart`), `BUG-006` `FileRef.contentHash` fix & expanded honest `NexusEngineRepository` (`VALIDATED` — user approved; pushed to `origin/main`; `15/15` Flutter tests green)
- [x] **S2-P2.2-01**: Pure-Rust `nexus-api` `EngineSession` Slice 1 (`VALIDATED` — user approved; roots, index, safe paginated `list_directory`, browse, stat, rename/copy/move, cancel, jobs, diagnostics, audit log + `engine_slice1.rs`)
- [x] **S2-P2.2-02**: Pure-Rust `nexus-api` Slice 2 — search, collections, tags, duplicates & text previews (`VALIDATED` — user approved; `slice2.rs` + `engine_slice2.rs`)
- [x] **S2-P2.2-03**: Pure-Rust `nexus-api` Slice 3 — AI classify/honest RAG, KG, storage analytics, UTF-8 editor sessions, format registry & honest sync status (`VALIDATED` — **Phase `P2.2` closed** with user approval; `slice3.rs` + `engine_slice3.rs`)
- [x] **S2-P2.3-01**: Wire `RustBridgeEngineRepository` & safe conditional bootstrapper in `main.dart` (`VALIDATED` — user approved; Web/fallback safe, `18/18` Flutter tests & Web build green; native DLL runtime execution awaits `DEBT-007` `cdylib`)
- [x] **S2-P2.3-02**: Live Browse/Search/Storage/Sync honest states in UI (`VALIDATED` — **Phase `P2.3` & Stage 2 closed** with user approval; `23/23` Flutter tests & Web build green)
- [x] **S3-P3.1-01**: Platform volume/drive detection, root registration & OS permission flows (`VALIDATED` — user approved; safe `std` `volumes.rs` + `nexus-api` helpers, `14/14` tests green)
- [x] **S3-P3.1-02**: Recursive scanning, removable drives, symlink/loop & inaccessible-path safety (`VALIDATED` — **Phase `P3.1` closed** with user approval; `10/10` `nexus-filesystem` tests green)
- [x] **S3-P3.2-01**: Stable file identity, incremental indexing & live OS watcher reconciliation (`notify`, `BUG-010`) (`VALIDATED` — user approved; `5/5` `nexus-indexer` tests green)
- [x] **S3-P3.2-02**: Rename/move/delete/external-change handling & interrupted-scan recovery (`VALIDATED` — **Phase `P3.2` closed** with user approval; `19/19` tests green)
- [x] **S3-P3.3-01**: Real directory navigation, listings, sorting, filtering, pagination & metadata inspector (`VALIDATED` — user approved; `24/24` Flutter tests & Web build green)
- [x] **S3-P3.3-02**: Safe operations, multi-select, undo & virtualized large-directory UI (`VALIDATED` — **Phase `P3.3` & Stage 3 closed** with user approval; `25/25` Flutter tests & Web build green)
- [x] **S4-P4.1-01**: Tantivy full-text search snippets, facets, offset pagination, bulk writer & cancel (`BUG-009`) (`VALIDATED` — user approved; `12/12` tests green)
- [x] **S4-P4.1-02**: Filename-boosted ranking, hydrated Search UI & reproducible Tantivy benchmark (`VALIDATED` — **Phase `P4.1` closed** with user approval; `7/7` Rust + `25/25` Flutter green)
- [x] **S4-P4.2-01**: Safe bounded Text/MD/PDF-header/image-header previews (`VALIDATED` — user approved; `17/17` tests green)
- [x] **S4-P4.2-02**: Safe audio/video header & ZIP central-directory archive previews (`VALIDATED` — **Phase `P4.2` closed** with user approval; `19/19` tests green)
- [x] **S4-P4.3-01**: Runtime-probed PDF/OCR CLI adapters & pure-safe Office XML extractor (zero new deps) (`VALIDATED` — user approved; `10/10` tests green)
- [x] **S4-P4.3-02**: Image similarity grouping, scene timestamp provenance & runtime-probed STT adapter (`VALIDATED` — **Phase `P4.3` & Stage 4 closed** with user approval; `9/9` media tests green)
- [x] **S5-P5.1-01**: Loopback-only embedding provider adapter, `NXV1` vector persistence & hybrid RRF API (`VALIDATED` — user approved; `14/14` tests green)
- [x] **S5-P5.1-02**: Modality-isolated hybrid search & `--release` `NXV1` recall@10/latency benchmark (`VALIDATED` — **Phase `P5.1` closed** with user approval; `14/14` tests green)
- [x] **S5-P5.2-01**: Model registry, resource-aware selector & loopback-only local LLM adapter (`VALIDATED` — user approved; `12/12` tests green)
- [x] **S5-P5.2-02**: Persistent SQLite `consent_grants` (`DEBT-018`), RAG verifier API & honest AI Workspace UI (`VALIDATED` — **Phase `P5.2` closed** with user approval; `12/12` Rust + `26/26` Flutter green)
- [x] **S5-P5.3-01**: Deterministic KG metadata ingestion/provenance & honest Knowledge Graph UI (`VALIDATED` — user approved; `10/10` Rust + `27/27` Flutter + Web OK)
- [x] **S5-P5.3-02**: Explainable recommendations, classification & approval-gated AI organization (`VALIDATED` — **Phase `P5.3` & Stage 5 closed** with user approval; `10/10` Rust + `28/28` Flutter + Web OK)
- [x] **S6-P6.1-01**: Edit sessions, autosave, undo/redo, crash recovery & conflict detection wired to `NexusEditorsView` (`VALIDATED` — **Phase `P6.1` closed** with user approval; `21/21` Rust + `29/29` Flutter + Web OK)
- [x] **S6-P6.2-01**: Format-aware TXT/MD/CSV/TSV API helpers & `EngineSession` golden round-trip tests (`VALIDATED` — user approved; `22/22` Rust OK)
- [x] **S6-P6.2-02**: Stored Office XML editor, honest fidelity report & PDF/Office security tests (`VALIDATED` — **Phase `P6.2` closed** with user approval; `34/34` Rust OK)
- [x] **S6-P6.3-01**: Non-destructive PCM16 WAV export & `NFR-LIC-01` video recipe gate (`VALIDATED` — **Phase `P6.3` closed** with user approval; `28/28` Rust OK)
- [x] **S6-P6.4-01**: Responsive split-pane `NexusEditorsView`, recovery drafts UI, fidelity notes & Browse handoff (`VALIDATED` — **Phase `P6.4` & Stage 6 closed** with user approval; `31/31` Flutter + Web OK)
- [x] **S7-P7.1-01**: Tags, collections, smart collections, duplicate review & reversible history (`VALIDATED` — **Phase `P7.1` closed** with user approval; `14/14` Rust + `33/33` Flutter + Web OK)
- [x] **S7-P7.2-01**: Storage Intelligence root/extension breakdown bars & cleanup filters (`VALIDATED` — **Phase `P7.2` closed** with user approval; `33/33` Flutter + Web OK)
- [x] **S7-P7.3-01**: Automation dry-run previews, `EC-16` firewall, `NexusWorkflowsView` & `NexusActivityView` (`VALIDATED` — **Phase `P7.3` & Stage 7 closed** with user approval; `10/10` Rust + `36/36` Flutter + Web OK)
- [x] **S8-P8.1-01**: KeyVault lifecycle, `OsKeystore` trait, secure wipe & honest `security_posture` API (`VALIDATED` — **Phase `P8.1` closed** with user approval; `14/14` Rust OK)
- [x] **S8-P8.2-01**: Persistent zero-knowledge `DiskRelay` & adversarial sync tests (`VALIDATED` — user approved; `11/11` Rust OK)
- [x] **S8-P8.2-02**: Sync UI security posture card, consent revocation & conflict-copy policy (`VALIDATED` — **Phase `P8.2` & Stage 8 closed** with user approval; `37/37` Flutter + Web OK)
- [x] **S9-P9.1-01**: Desktop validation (Windows, Linux, macOS configs, permissions & CI matrix) (`VALIDATED` — user approved; macOS entitlement fixed + `DESKTOP_VALIDATION_S9.md`)
- [x] **S9-P9.1-02**: Mobile & Web validation (Android, iOS, Web/PWA configs, permissions & security) (`VALIDATED` — **Phase `P9.1` closed** with user approval; Android `allowBackup="false"`, Web `no-referrer`/`theme-color`, Web release OK)
- [x] **S9-P9.2-01**: Wire Documents/Images/Videos/Audio via `NexusModalityView` (16/16 live views) (`VALIDATED` — user approved; `40/40` Flutter + Web OK)
- [x] **S9-P9.2-02**: A11y/RTL/200% text-scale matrix, onboarding card & `UX_A11Y_VALIDATION_S9.md` (`VALIDATED` — **Phase `P9.2` & Stage 9 closed** with user approval; `42/42` Flutter + Web OK)
- [x] **S10-P10.1-01**: Reproducible `--release` search/vector benchmarks & full Rust workspace baseline (`VALIDATED` — **Phase `P10.1` closed** with user approval; `126/126` Rust + `STAGE10_PERF_REPORT.md`)
- [x] **S10-P10.2-01**: Dependency audits, `unsafe` verification & malformed-input stress suite (`VALIDATED` — user approved; `cargo deny`/`audit` `0` CVEs, `0` core `unsafe`, stress test OK)
- [x] **S10-P10.2-02**: Cross-module security attack verification suite (`VALIDATED` — **Phase `P10.2` closed** with user approval; `security_attack_suite.rs` `4/4` passed, `0` warnings)
- [x] **S10-P10.3-01**: Consolidated E2E acceptance suite & `STAGE10_ACCEPTANCE_REPORT.md` (`VALIDATED` — **Phase `P10.3` & Stage 10 closed** with user approval; `e2e_acceptance.rs` `1/1` passed, `0` warnings)
- [x] **S11-P11.1-01**: Distribution, packaging, checksums & SBOM audit (`VALIDATED` — **Phase `P11.1` closed** with user approval; `S11_DISTRIBUTION_AUDIT.md`)
- [x] **S11-P11.2-01**: Final release readiness report & master register sync (`VALIDATED` — **Phase `P11.2` & Stage 11 closed** with user approval; **NO-GO for GA**, NO tag/publish)
- [x] **BUG-008 fix (`nexus-search` + `nexus-indexer`)**: Preserve SQLite `chunks.text_excerpt` (1 MiB UTF-8-safe cap) during Tantivy `sync_outbox_batch` and `rebuild_from_store`, use real `now_ms`, and preserve `volume_uuid`/`sync_enabled`/`created_at_ms` during `index_storage_root` (`VALIDATED` — user approved; regression tests green)
