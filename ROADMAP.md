# NEXUS — Roadmap

Master recovery & production roadmap (**Stages 0–11**) plus preserved historical **Stages 0–9 foundation** baseline below.

**Status enum (Master Roadmap v2):** `NOT_STARTED` · `READY` · `IN_PROGRESS` · `BLOCKED` · `IMPLEMENTED` · `TESTING` · `FAILED` · `PASSED` · `VALIDATED` · `APPROVED` · `DEFERRED` · `CANCELLED`.

**Governance:** Execute **exactly ONE subphase at a time**. Obtain explicit user approval before starting each subphase, closing each phase, entering each stage, and before release or irreversible actions. Prior Stages 0–9 foundation records are preserved verbatim below for full audit history; *code-written ≠ feature-complete*.

---

## Master Recovery & Production Roadmap (Stages 0–11)

### STAGE 0 — Audit and Gap Analysis
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P0.1 | `S0-P0.1-01` | Repository and Git history audit (57 commits, tracked inventory, secrets/artifacts, version drift) — [Report](docs/stage0_recovery/S0_P0_1_01_REPO_AND_GIT_AUDIT.md) | — | Principal Architect | `VALIDATED` *(user approved)* |
| P0.1 | `S0-P0.1-02` | Rust architecture, 21-crate DAG, `Cargo.toml`/`Cargo.lock`, licenses & dependency audit — [Report](docs/stage0_recovery/S0_P0_1_02_RUST_ARCH_AND_DEPS_AUDIT.md) | `S0-P0.1-01` | Rust Core + Security | `VALIDATED` *(user approved)* |
| P0.1 | `S0-P0.1-03` | Flutter app, UI, 16-view navigation, contracts & `UnlinkedEngineRepository` audit — [Report](docs/stage0_recovery/S0_P0_1_03_FLUTTER_UI_AND_CONTRACTS_AUDIT.md) | `S0-P0.1-01` | Flutter UI | `VALIDATED` *(user approved)* |
| P0.1 | `S0-P0.1-04` | Antigravity agents, rules, skills (20) & workflow definitions audit — [Report](docs/stage0_recovery/S0_P0_1_04_ANTIGRAVITY_SYSTEM_AUDIT.md) | `S0-P0.1-01` | Principal Architect | `VALIDATED` *(user approved)* |
| P0.1 | `S0-P0.1-05` | GitHub repo, 5 CI workflows, packaging, security policies & release gates audit — [Report](docs/stage0_recovery/S0_P0_1_05_GITHUB_CI_AND_RELEASE_AUDIT.md) | `S0-P0.1-01` | DevOps | `VALIDATED` *(user approved)* |
| P0.1 | `S0-P0.1-06` | SDKs, toolchains (`flutter doctor`, Rust targets, native libs), disk & environment audit — [Report](docs/stage0_recovery/S0_P0_1_06_ENV_AND_TOOLCHAINS_AUDIT.md) | `S0-P0.1-01` | Platform + DevOps | `VALIDATED` *(Phase `P0.1` closed)* |
| P0.2 | `S0-P0.2-01` | Requirements traceability audit (current `FR-*`/`NFR-*`/`REQ-*` vs actual code) — [Report](docs/stage0_recovery/S0_P0_2_01_REQUIREMENTS_TRACEABILITY_AUDIT.md) | P0.1 | Principal Architect | `VALIDATED` *(user approved)* |
| P0.2 | `S0-P0.2-02` | Functional audit: all 16 UI views, interactions, states & controls — [Report](docs/stage0_recovery/S0_P0_2_02_UI_VIEWS_FUNCTIONAL_AUDIT.md) | `S0-P0.1-03` | Flutter UI + QA | `VALIDATED` *(user approved)* |
| P0.2 | `S0-P0.2-03` | Functional audit: filesystem, volumes, storage & safe ops — [Report](docs/stage0_recovery/S0_P0_2_03_FILESYSTEM_AND_STORAGE_AUDIT.md) | `S0-P0.1-02` | Filesystem | `VALIDATED` *(user approved)* |
| P0.2 | `S0-P0.2-04` | Functional audit: indexing, watchers & Tantivy search — [Report](docs/stage0_recovery/S0_P0_2_04_INDEXING_AND_SEARCH_AUDIT.md) | `S0-P0.1-02` | Search | `VALIDATED` *(user approved)* |
| P0.2 | `S0-P0.2-05` | Functional audit: previews, extraction, OCR, audio & video media — [Report](docs/stage0_recovery/S0_P0_2_05_DOCUMENTS_AND_MEDIA_AUDIT.md) | `S0-P0.1-02` | Media + Doc Editing | `VALIDATED` *(user approved)* |
| P0.2 | `S0-P0.2-06` | Functional audit: AI, embeddings, RAG, citations & knowledge graph — [Report](docs/stage0_recovery/S0_P0_2_06_AI_AND_KNOWLEDGE_AUDIT.md) | `S0-P0.1-02` | AI | `VALIDATED` *(user approved)* |
| P0.2 | `S0-P0.2-07` | Functional audit: format-specific editors, undo/redo & crash recovery — [Report](docs/stage0_recovery/S0_P0_2_07_EDITORS_AND_RECOVERY_AUDIT.md) | `S0-P0.1-02` | Document Editing | `VALIDATED` *(user approved)* |
| P0.2 | `S0-P0.2-08` | Functional audit: organization, workflows, plugins, sync, crypto & security — [Report](docs/stage0_recovery/S0_P0_2_08_ORG_SYNC_CRYPTO_SECURITY_AUDIT.md) | `S0-P0.1-02` | Security + Rust Core | `VALIDATED` *(user approved)* |
| P0.2 | `S0-P0.2-09` | Mocks, stubs, dead code, placeholders & disconnected services sweep — [Report](docs/stage0_recovery/S0_P0_2_09_MOCKS_STUBS_DEADCODE_SWEEP.md) | `S0-P0.2-02`–`08` | QA + Architect | `VALIDATED` *(Phase `P0.2` closed)* |
| P0.3 | `S0-P0.3-01` | Baseline verification runs (Rust tests/clippy/deny/audit, Flutter analyze/test/build) — [Report](docs/stage0_recovery/S0_P0_3_01_BASELINE_VERIFICATION.md) | P0.2 | QA | `VALIDATED` *(user approved)* |
| P0.3 | `S0-P0.3-02` | Reproduce and classify defects (`BUG-*`, `DEBT-*`, `SEC-*`) — [Report](docs/stage0_recovery/S0_P0_3_02_DEFECT_CLASSIFICATION.md) | `S0-P0.3-01` | QA | `VALIDATED` *(user approved)* |
| P0.3 | `S0-P0.3-03` | Build master requirement–feature–module–API–UI–test matrix ([Traceability](docs/REQUIREMENT_TRACEABILITY.md), [Impl](docs/IMPLEMENTATION_REGISTER.md), [Evidence](docs/TEST_EVIDENCE.md)) | `S0-P0.3-02` | Principal Architect | `VALIDATED` *(user approved)* |
| P0.3 | `S0-P0.3-04` | Dependencies, native backend gaps & environment blocker register — [Known Limitations](docs/KNOWN_LIMITATIONS.md) | `S0-P0.3-03` | Principal Architect | `VALIDATED` *(user approved)* |
| P0.3 | `S0-P0.3-05` | Severity prioritization & gap analysis report — [Gap Analysis](docs/GAP_ANALYSIS.md), [Project Status](docs/PROJECT_STATUS.md) | `S0-P0.3-04` | Principal Architect | `VALIDATED` *(user approved)* |
| P0.3 | `S0-P0.3-06` | Recovery roadmap, estimates, token ceilings & acceptance criteria (Stage 0 gate) — [Stage 0 Gate](docs/stage0_recovery/S0_P0_3_06_RECOVERY_PLAN_AND_STAGE0_GATE.md) | `S0-P0.3-05` | Principal Architect | `VALIDATED` *(Stage 0 closed)* |

### STAGE 1 — Engineering Foundation
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P1.1 | `S1-P1.1-01` | Config & repo hygiene (`.gitattributes`, `*.nxrs`, `pubspec.yaml` version/description sync `DEBT-001/002/006`, stale docs `DEBT-003`) | Stage 0 | DevOps + Rust Core | `VALIDATED` *(user approved)* |
| P1.1 | `S1-P1.1-02` | Dependency fixes, architecture stabilization, dev commands & Rust/Flutter baseline | `S1-P1.1-01` | Rust Core + Flutter UI | `VALIDATED` *(Phase `P1.1` closed)* |
| P1.2 | `S1-P1.2-01` | Global contract, specialist agent charters (12), rules & engineering standards | `S0-P0.1-04` | Principal Architect | `VALIDATED` *(user approved)* |
| P1.2 | `S1-P1.2-02` | Skills, workflows, progress-tracking templates & approval gates | `S1-P1.2-01` | Principal Architect | `VALIDATED` *(Phase `P1.2` closed)* |
| P1.3 | `S1-P1.3-01` | GitHub branch/security policies & live CI + security/dependency audits (`gh` / UI) | `S1-P1.1-02` | DevOps + Security | `VALIDATED` *(user approved; live GH settings pending `gh`)* |
| P1.3 | `S1-P1.3-02` | Selective/all-platform build matrix, flat artifacts, checksums, manifests, SBOM & release gates (verify `6073bae` live) | `S1-P1.3-01` | DevOps | `VALIDATED` *(Stage 1 closed; live GH UI check pending `ENV-04`)* |

### STAGE 2 — Rust–Flutter Integration
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P2.1 | `S2-P2.1-01` | Validate bridge architecture, toolchain (`flutter_rust_bridge_codegen 2.13.0`, MSVC/Android SDKs) & symbol export plan — [Plan](docs/architecture/STAGE2_API_SURFACE_PLAN.md) | Stage 1 | Rust Core + Platform | `VALIDATED` *(user approved)* |
| P2.1 | `S2-P2.1-02` | Generate pinned `flutter_rust_bridge` 2.13.0 bindings & resolve `cdylib` linking/exports (fix 65,535-symbol MinGW limit) | `S2-P2.1-01` | Rust Core | `VALIDATED` *(Phase `P2.1` closed; FRB `2.13.0` bindings green; native `cdylib` link awaits MSVC/`.def` `DEBT-007`)* |
| P2.1 | `S2-P2.1-03` | Typed contracts/errors, engine lifecycle, cancellation tokens & event streaming | `S2-P2.1-02` | Rust Core + Flutter UI | `VALIDATED` *(user approved; Dart DTOs, `BUG-006` fix & expanded `NexusEngineRepository`; live streaming awaits `S2-P2.1-02`)* |
| P2.2 | `S2-P2.2-01` | Connect storage, filesystem, metadata, indexing, watchers, browse & safe-op APIs | `S2-P2.1-03` | Rust Core + Filesystem | `VALIDATED` *(user approved; pure-Rust `EngineSession` Slice 1)* |
| P2.2 | `S2-P2.2-02` | Connect search, collections, tags, duplicates, previews & media APIs | `S2-P2.2-01` | Rust Core + Search + Media | `VALIDATED` *(user approved; pure-Rust `EngineSession` Slice 2)* |
| P2.2 | `S2-P2.2-03` | Connect AI, semantic, knowledge, editing, workflows, sync & settings APIs | `S2-P2.2-02` | Rust Core + AI + Security | `VALIDATED` *(Phase `P2.2` closed — pure-Rust `nexus-api` complete)* |
| P2.3 | `S2-P2.3-01` | Replace `UnlinkedEngineRepository` (`BUG-001`) with live `NexusEngineRepository` wiring | `S2-P2.2-03` | Flutter UI | `VALIDATED` *(user approved; `RustBridgeEngineRepository` + safe Web/native fallback wired; live native DLL execution awaits `DEBT-007` `cdylib`)* |
| P2.3 | `S2-P2.3-02` | Implement real loading/success/empty/error/permission/offline/unsupported states, progress, cancellation & navigation | `S2-P2.3-01` | Flutter UI + QA | `VALIDATED` *(Phase `P2.3` & **Stage 2 closed** with user approval; `Browse`/`Search`/`Storage`/`Sync` wired; `23/23` Flutter tests & Web build green)* |

### STAGE 3 — Filesystem and Storage
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P3.1 | `S3-P3.1-01` | Platform volume/drive detection, root registration & OS permission flows | Stage 2 | Filesystem + Platform | `VALIDATED` *(user approved; safe `std` `volumes.rs` + `nexus-api` helpers; `14/14` tests green)* |
| P3.1 | `S3-P3.1-02` | Recursive scanning, removable drives, symlink/loop & inaccessible-path safety | `S3-P3.1-01` | Filesystem | `VALIDATED` *(Phase `P3.1` closed with user approval; hardened junction/symlink ancestor escape, ADS colon, file-root, `max_entries`; `10/10` fs tests green)* |
| P3.2 | `S3-P3.2-01` | Stable file identity, incremental indexing & live OS watcher reconciliation (`notify`) | `S3-P3.1-02` | Filesystem + Search | `VALIDATED` *(user approved; `BUG-010` fixed: `WatchHealth`, `WatchBatch`, overflow/rescan/`notify::Error`; `5/5` indexer tests green)* |
| P3.2 | `S3-P3.2-02` | Rename/move/delete/external-change handling & interrupted-scan recovery | `S3-P3.2-01` | Filesystem | `VALIDATED` *(Phase `P3.2` closed with user approval; 1-to-1 SHA-256 rename preserves `file_id`/tags; `19/19` storage+indexer+api tests green)* |
| P3.3 | `S3-P3.3-01` | Real directory navigation, listings, sorting, filtering, pagination & metadata inspector | `S3-P3.2-02` | Flutter UI + Filesystem | `VALIDATED` *(user approved; breadcrumbs, sort/filter chips, page-scoped badge & adaptive side-pane/sheet inspector; `24/24` Flutter tests & Web build green)* |
| P3.3 | `S3-P3.3-02` | Safe operations, multi-select, undo & virtualized large-directory UI | `S3-P3.3-01` | Flutter UI + Filesystem | `VALIDATED` *(Phase `P3.3` & **Stage 3 closed** with user approval; multi-select, safe rename/copy/move, reversible undo, `_DestinationPromptDialog`; `25/25` tests & Web build green)* |

### STAGE 4 — Search and Content Intelligence
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P4.1 | `S4-P4.1-01` | Filename/path, metadata & Tantivy full-text search with filters, facets & fuzzy matching | Stage 3 | Search | `VALIDATED` *(user approved; `BUG-009` resolved: snippets, `ext`/`root` facets, offset pagination, outbox coalescing, bulk writer & cancel; `12/12` search+api tests green)* |
| P4.1 | `S4-P4.1-02` | Ranking tuning, progressive/cancellable UI results & reproducible benchmarks | `S4-P4.1-01` | Search + QA | `VALIDATED` *(Phase `P4.1` closed with user approval; `3.0×` filename boost, hydrated Search UI, `search_bench` measured; `7/7` Rust + `25/25` Flutter green)* |
| P4.2 | `S4-P4.2-01` | Text, Markdown, PDF & image previews with safe bounds | `S4-P4.1-02` | Media + Flutter UI | `VALIDATED` *(user approved; pure-safe `image_header.rs`, `pdf_header.rs`, unified `preview_file`; `17/17` tests green)* |
| P4.2 | `S4-P4.2-02` | Audio, video & secure archive previews; unsupported/malformed/oversized handling | `S4-P4.2-01` | Media + Security | `VALIDATED` *(Phase `P4.2` closed with user approval; pure-safe `av_header.rs`, `zip_preview.rs`, extended `preview_file`; `19/19` tests green)* |
| P4.3 | `S4-P4.3-01` | Native document/PDF structure & table extraction + OCR backend integration (SPDX-clean) | `S4-P4.2-02` | Document Editing + Platform | `VALIDATED` *(user approved; `CliPdfExtractor`/`CliOcrEngine` safe probes + `StoredOfficeExtractor`, zero new deps; `10/10` docs tests green)* |
| P4.3 | `S4-P4.3-02` | Native image features/similarity, audio STT transcription, video scenes/timestamps & provenance | `S4-P4.3-01` | Media + AI | `VALIDATED` *(Phase `P4.3` & **Stage 4 closed** with user approval; `find_similar_images`, `build_scene_index`, `CliWhisperTranscriber`; `9/9` media tests green)* |

### STAGE 5 — Semantic Search and AI
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P5.1 | `S5-P5.1-01` | Real embedding providers, vector persistence/indexing & semantic/hybrid search | Stage 4 | AI + Search | `VALIDATED` *(user approved; `LoopbackEmbeddingProvider` + `NXV1` shard & `hybrid_search` API; `14/14` semantic+api tests green)* |
| P5.1 | `S5-P5.1-02` | Permission/modality filtering, recall/latency quality & scalability benchmarks | `S5-P5.1-01` | AI + QA | `VALIDATED` *(Phase `P5.1` closed with user approval; `hybrid_search_filtered` + `vector_bench` `recall@10=0.9750`, `p95=1.878 ms`; `14/14` tests green)* |
| P5.2 | `S5-P5.2-01` | Model registry, native local inference backend & resource-aware routing | `S5-P5.1-02` | AI + Platform | `VALIDATED` *(user approved; `LoopbackLlmRunner` + `smallest_available_for` throttled routing; `12/12` ai tests green)* |
| P5.2 | `S5-P5.2-02` | Consent-gated cloud AI, RAG, citation verifier, AI Workspace UI & privacy/hallucination/prompt-injection tests | `S5-P5.2-01` | AI + Security + Flutter UI | `VALIDATED` *(Phase `P5.2` closed with user approval; `DEBT-018` SQLite `consent_grants` + honest `NexusAiWorkspaceView`; `12/12` Rust + `26/26` Flutter green)* |
| P5.3 | `S5-P5.3-01` | Knowledge graph ingestion/provenance & interactive relationship exploration UI | `S5-P5.2-02` | AI + Flutter UI | `VALIDATED` *(user approved; deterministic metadata KG `ingest.rs` + `kg_ingest_file` + honest `NexusKnowledgeGraphView`; `10/10` Rust + `27/27` Flutter + Web OK)* |
| P5.3 | `S5-P5.3-02` | Explainable recommendations, classification, AI organization & confidence/approval controls | `S5-P5.3-01` | AI + QA | `VALIDATED` *(Phase `P5.3` & **Stage 5 closed** with user approval; `recommend_related_files`, bounded excerpt classify, dry-run tag plan & Approve/Reject UI; `10/10` Rust + `28/28` Flutter + Web OK)* |

### STAGE 6 — Editing
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P6.1 | `S6-P6.1-01` | Edit sessions, autosave, undo/redo, crash recovery & external-change conflict detection wired to UI | Stage 5 | Document Editing + Flutter UI | `VALIDATED` *(Phase `P6.1` closed with user approval; `nexus-api` autosave/recovery/conflict copy + `NexusEditorsView`; `21/21` Rust + `29/29` Flutter + Web OK)* |
| P6.2 | `S6-P6.2-01` | TXT, Markdown, CSV & TSV editing with golden round-trip verification | `S6-P6.1-01` | Document Editing | `VALIDATED` *(user approved; `inspect_text_session`, `set_markdown_frontmatter`, `inspect_tabular_session`, `update_tabular_cell` + `engine_editors_roundtrip.rs`; `22/22` Rust OK)* |
| P6.2 | `S6-P6.2-02` | PDF, DOCX, ODT & XLSX editing backends with honest fidelity tiers & round-trip tests | `S6-P6.2-01` | Document Editing | `VALIDATED` *(Phase `P6.2` closed with user approval; `StoredOfficeEditor` w/ EC-09/macro/XXE/DEFLATE guards + `format_fidelity_report`; `34/34` Rust OK)* |
| P6.3 | `S6-P6.3-01` | Non-destructive image, audio & video editing, export & conversion (codec/licensing `NFR-LIC-01` gate) | `S6-P6.1-01` | Media + Security | `VALIDATED` *(Phase `P6.3` closed with user approval; pure-safe `wav_pcm.rs` + `validate_video_edit_recipe` + `export_wav_edit_non_destructive`; `28/28` Rust OK)* |
| P6.4 | `S6-P6.4-01` | Connect editors to browsing/previews, save/recovery UI, responsive split panes, format tests & limitations | `S6-P6.2-02`, `S6-P6.3-01` | Flutter UI + QA | `VALIDATED` *(Phase `P6.4` & **Stage 6 closed** with user approval; split-pane `NexusEditorsView`, recovery drafts UI, fidelity notes & Browse handoff; `31/31` Flutter + Web OK)* |

### STAGE 7 — Organization and Automation
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P7.1 | `S7-P7.1-01` | Tags, collections, smart collections, duplicate review, batch ops & reversible history (UI + engine) | Stage 6 | Rust Core + Flutter UI | `VALIDATED` *(Phase `P7.1` closed with user approval; `list_collections`/`delete_collection` + `NexusCollectionsView`; `14/14` Rust + `33/33` Flutter + Web OK)* |
| P7.2 | `S7-P7.2-01` | Storage intelligence analytics, root/extension charts, large/duplicate analysis, dry-run cleanup & archive recs | `S7-P7.1-01` | Rust Core + Flutter UI | `VALIDATED` *(Phase `P7.2` closed with user approval; `byRoot`/`byExtension` breakdowns, cleanup filters & Cold-Storage Policy card; `33/33` Flutter + Web OK)* |
| P7.3 | `S7-P7.3-01` | Automation triggers, conditions, allowlisted actions, dry-run previews, approvals, audit & untrusted-content firewall | `S7-P7.2-01` | Security + Rust Core + Flutter UI | `VALIDATED` *(Phase `P7.3` & **Stage 7 closed** with user approval; `preview_workflow_tag_rule` + `NexusWorkflowsView` + `NexusActivityView`; `10/10` Rust + `36/36` Flutter + Web OK)* |

### STAGE 8 — Security, Privacy and Sync
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P8.1 | `S8-P8.1-01` | OS keystores, encryption, key lifecycle, permissions, privacy, revocation, recovery, audit & secure cleanup | Stage 7 | Security + Platform | `VALIDATED` *(Phase `P8.1` closed with user approval; `vault.rs` rotation/revocation + `OsKeystore` trait + `best_effort_wipe_file` + `security_posture`; `14/14` Rust OK)* |
| P8.2 | `S8-P8.2-01` | Device identity/auth, encrypted protocol & self-hosted relay implementation | `S8-P8.1-01` | Security + Rust Core | `VALIDATED` *(user approved; persistent zero-knowledge `DiskRelay` storing opaque `NXE1`/`NXM1` blobs + adversarial tests; `11/11` Rust OK)* |
| P8.2 | `S8-P8.2-02` | Selective/resumable sync, binary conflict copies, remote access, Sync UI & offline/adversarial/recovery tests | `S8-P8.2-01` | Security + Flutter UI + QA | `VALIDATED` *(Phase `P8.2` & **Stage 8 closed** with user approval; Sync UI security posture, consent revocation & conflict-copy policy; `37/37` Flutter + Web OK)* |

### STAGE 9 — Cross-Platform and UX
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P9.1 | `S9-P9.1-01` | Desktop validation: Windows, Linux & macOS builds, runtime, background daemon, native storage permissions & security | Stage 8 | Platform + DevOps | `VALIDATED` *(user approved; audited win/linux/macos/CI + fixed macOS `user-selected.read-write` entitlement + `DESKTOP_VALIDATION_S9.md`)* |
| P9.1 | `S9-P9.1-02` | Mobile & Web validation: Android, iOS & Web/PWA builds, runtime, permissions, sandbox & security | `S9-P9.1-01` | Platform + QA | `VALIDATED` *(Phase `P9.1` closed with user approval; Android `allowBackup="false"`, Web `no-referrer`/`theme-color`, `MOBILE_WEB_VALIDATION_S9.md`, Web release OK)* |
| P9.2 | `S9-P9.2-01` | All 16-view navigation/interactions, discoverability, adaptive layouts, split views, keyboard/touch & drag/drop | `S9-P9.1-02` | Flutter UI | `VALIDATED` *(user approved; **16/16** views wired via `NexusModalityView`, zero `_buildPlannedView` fallbacks, fixed `400dp` pagination overflow; `40/40` Flutter + Web OK)* |
| P9.2 | `S9-P9.2-02` | Accessibility, themes (light/dark/system), localization/RTL, 200% text scaling, onboarding & all UI states | `S9-P9.2-01` | Flutter UI + QA | `VALIDATED` *(Phase `P9.2` & **Stage 9 closed** with user approval; onboarding card, `ux_matrix_test.dart` RTL+200% scale, `UX_A11Y_VALIDATION_S9.md`; `42/42` Flutter + Web OK)* |

### STAGE 10 — Quality and Acceptance
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P10.1 | `S10-P10.1-01` | Startup, memory, scanning, indexing, search, UI, AI, media & editor benchmarks; optimize & remeasure | Stage 9 | QA + Rust Core | `VALIDATED` *(Phase `P10.1` closed with user approval; `126/126` Rust workspace + fresh `--release` search/vector benches + `STAGE10_PERF_REPORT.md`)* |
| P10.2 | `S10-P10.2-01` | Dependency audits, filesystem/archive fuzzing, malformed files & crash/disk-full recovery | `S10-P10.1-01` | Security + QA | `VALIDATED` *(user approved; `cargo deny`/`audit` exit `0`, `0` CVEs, `0` core `unsafe`, `malformed_inputs_stress.rs` green)* |
| P10.2 | `S10-P10.2-02` | Privacy/AI/sync attack testing & critical/high defect resolution | `S10-P10.2-01` | Security + QA | `VALIDATED` *(Phase `P10.2` closed with user approval; `security_attack_suite.rs` `4/4` passed, `0` warnings)* |
| P10.3 | `S10-P10.3-01` | E2E flows (storage→browse, scan→search, search→preview, organize, edit/recover, AI/citations), regression & final acceptance report | `S10-P10.2-02` | QA + Architect | `VALIDATED` *(Phase `P10.3` & **Stage 10 closed** with user approval; `e2e_acceptance.rs` `1/1` + `STAGE10_ACCEPTANCE_REPORT.md`)* |

### STAGE 11 — Production Release
| Phase | Subphase | Scope / Deliverable | Depends On | Owner | Status |
|---|---|---|---|---|---|
| P11.1 | `S11-P11.1-01` | Cross-OS packaging, code signing/notarization, Web/PWA deployment, checksums, manifests & SBOM | Stage 10 | DevOps + Platform | `VALIDATED` *(Phase `P11.1` closed with user approval; `S11_DISTRIBUTION_AUDIT.md` — unsigned CI, no tagging)* |
| P11.2 | `S11-P11.2-01` | Docs, onboarding, changelog, release notes, signing/secrets, independent security/QA, readiness report & explicit release approval | `S11-P11.1-01` | Principal Architect + Security + QA | `VALIDATED` *(Phase `P11.2` & **Stage 11 closed** with user approval; `S11_RELEASE_READINESS.md` — NO-GO for GA, NO tag/publish)* |

### TRANSFORMATION STAGES 11–16 — Android Declutter, EXIF `<50 ms`, On-Device AI, Storyboards, Smart Cleanup, Folder Lock & Final Audit
Tracked in detail in [docs/TRANSFORMATION_STATUS.md](docs/TRANSFORMATION_STATUS.md) (`69 / 69` subphases validated, pushed to `origin/main`):
- **Stage 11 (`3/3` `VALIDATED`)**: Android declutter (`Ollama`/`MCP`/`Tesseract` gated off mobile, `Advanced` group), removed placeholder Smart Categories, SQLite migration v2 `hidden_folders` + `.nomedia` respect (`22c96bf`, `9a45aa2`, `c11c999`).
- **Stage 12 (`3/3` `VALIDATED`)**: Zero-dep pure-Rust EXIF parser (`nexus-media/src/exif.rs`), SQLite migration v3 `media_metadata` + single-query `LEFT JOIN` timeline (**`5.00 ms` / 2,000 rows** `--release`), pull-to-refresh & real EXIF/GPS/camera filters (`72a0d65`, `966bc9a`, `2ee55b0`).
- **Stage 13 (`3/3` `VALIDATED`)**: Bundled offline Android ML Kit OCR & Image Labeling (`default-OFF`, zero cloud upload), SQLite+Tantivy annotation persistence (`On-Device Label` / `OCR Text`), **Invoices** / **WhatsApp** / **Offline Drives** Spotlight presets (`d4c73fd`, `0d5276c`, `5d5bdaa`).
- **Stage 14 (`2/2` `VALIDATED`)**: Zero-GPL Android `MediaMetadataRetriever` 4-keyframe storyboard extractor, `VideoStoryboardStrip` tap-to-seek chapter scrubbing, and duration pills (`ffb8802`, `46f32fd`).
- **Stage 15 (`3/3` `VALIDATED`)**: Pure-Rust blur/screenshot heuristics + `>500 MiB` video finder, **Free Up Space** card w/ approval-gated `RecycleBin` cleanup + `Bin` tab + lossless restore audit, and zero-move Argon2id PIN/biometric folder locking (migration v4, `21` tables, `locked_folders`) (`19f6cc7`, `0dc7405`, `6fe8cb4`).
- **Stage 16 (`3/3` `VALIDATED`)**: `refresh_root_availability_json` (`98` FRB exports) + `DrivesView` **Refresh Drives** reconnect feedback, full static/mock/unsafe audit + full Rust (`182/182`, `clippy -D warnings`, `cargo deny check`) & Flutter (`147/147`, `analyze 0`) verification, Windows MSVC release `nexus_frb_glue.dll` rebuilt & staged (`6f7e70f`, `7b2b410`, `16.2.1`).

---

## Historical Baseline — Stages 0–9 Foundation (pre-recovery, preserved verbatim)

Honest status labels (legacy): `planned` · `in progress` · `blocked` · `implemented` · `tested` · `validated` · `released`.

One subphase is executed at a time with explicit user approval before starting and after completing each subphase.

## Stage 0 — Research and Architecture
| Phase | Subphase | Scope | Depends On | Status |
|---|---|---|---|---|
| P0.1 | S1 | Core requirements, NFRs, invariants, master acceptance matrix, tracking baseline | — | `validated` |
| P0.1 | S2 | Platform capability/sandboxing matrix, format editing fidelity matrix, P0.2 research brief | P0.1/S1 | `validated` |
| P0.2 | S1 | Rust benchmark harness: SQLite FTS5 vs Tantivy + vector search (`WS-2`) | P0.1/S2 | `validated` |
| P0.2 | S2 | Flutter–Rust bridge prototype (`WS-1`) | P0.2/S1 | `validated` |
| P0.2 | S3 | Dependency, OCR/media/editing, local AI runtime, licensing & security audit (`WS-3/4/5/6`) | P0.2/S1 | `validated` |
| P0.3 | S1 | Final ADRs (`ADR-001`–`ADR-005`), 20-module dependency architecture & typed API/bridge contracts | P0.2/S3 | `validated` |
| P0.3 | S2 | Canonical SQLite DDL, Tantivy outbox, security/privacy/E2E sync spec, adaptive UI spec & benchmark budgets | P0.3/S1 | `validated` |

*\*Subphase splits defined in each phase's pre-approval plan.*

## Stage 1 — Repository and Engineering Foundation
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P1.1 | S1 | Git init, monorepo layout, `.gitignore`, 20-module Rust workspace scaffold + tests | P0.3/S2 | `validated` |
| P1.1 | S2 | Flutter app scaffold + typed `nexus_api` / `flutter_rust_bridge` wiring + smoke tests | P1.1/S1 | `validated` |
| P1.2 | S1 | Verified Antigravity rules, 12 specialist agents (docs/defs), 12 skills, workflows | P1.1/S2 | `validated` |
| P1.2 | S2 | Repository governance docs & GitHub issue/PR templates (`CONTRIBUTING`, `SECURITY`, `CODE_OF_CONDUCT`) | P1.2/S1 | `validated` |
| P1.3 | S1 | GitHub Actions CI, security/audit, perf, selective/all-platform build matrix, release workflow & `deny.toml` | P1.2/S2 | `validated` |
| P1.3 | S2 | Remote GitHub repo setup (`dayatin/NEXUS`), branch/security policies & live Actions matrix validation *(pushed; live CI run check pending)* | P1.3/S1 | `in progress` |

## Stage 2 — Cross-Platform Application
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P2.1 | S1 | Material 3 design tokens, theme switcher, responsive 3-breakpoint shell & all 16 honest view routes | P1.3/S1 | `validated` |
| P2.1 | S2 | Reusable responsive components, keyboard shortcuts, a11y/RTL/200% text-scale verification | P2.1/S1 | `validated` |
| P2.2 | S1 | 6-platform shell branding/metadata hardening, PWA manifest/WASM note & runtime capability detector | P2.1/S2 | `validated` |
| P2.3 | S1 | Canonical SQLite storage (`nexus-storage`), 18-table migrations, integrity checks & `search_outbox` | P2.2/S1 | `validated` |
| P2.3 | S2 | Bounded job scheduler (`nexus-jobs`), adaptive resource throttling hooks & diagnostics | P2.3/S1 | `validated` |

## Stage 3 — Universal File Management
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P3.1 | S1 | Safe path guards, symlink-loop-safe discovery & atomic write primitives (`nexus-filesystem`) | P2.3/S2 | `validated` |
| P3.1 | S2 | Live watcher (`notify`), metadata/hashing (`nexus-metadata`) & indexer reconciliation (`nexus-indexer`) | P3.1/S1 | `validated` |
| P3.2 | S1 | Tags, manual/smart collections, browse filters, duplicate summary & safe file-op helpers | P3.1/S2 | `validated` |
| P3.3 | S1 | Rebuildable Tantivy `0.27` search engine, `search_outbox` consumer, fuzzy/facet search & rebuild | P3.2/S1 | `validated` |

## Stage 4 — Content Intelligence
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P4.1 | S1 | Safe bounded text/Markdown/CSV/TSV extraction & citation-anchored chunking (`nexus-documents`) | P3.3/S1 | `validated` |
| P4.1 | S2 | PDF/DOCX/ODT/XLSX/OCR adapter traits & safe archive extraction guard (`EC-09`) | P4.1/S1 | `validated` |
| P4.2 | S1 | Media safety caps, perceptual dHash, audio waveforms, scene boundaries & STT/decoder traits (`nexus-media`) | P4.1/S2 | `validated` |
| P4.3 | S1 | Permission-aware `i8` vector store (`NXV1`), exact pre-filtering, compaction, `EmbeddingProvider` trait & RRF hybrid fusion (`nexus-semantic`) | P4.1, P4.2 | `validated` |

## Stage 5 — AI and Knowledge
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P5.1 | S1 | Model registry, provider-neutral traits, default-OFF cloud consent gate & resource-aware router (`nexus-ai`) | P4.3 | `validated` |
| P5.2 | S1 | Prompt-injection firewall, nonce-delimited RAG citations (`nexus-ai`) & relational-projection knowledge graph (`nexus-storage`/`nexus-knowledge`) | P5.1 | `validated` |
| P5.3 | S1 | Deterministic classification, cross-doc recommendations & privacy/injection/grounding evals (`nexus-ai`/`nexus-knowledge`) | P5.2 | `validated` |

## Stage 6 — Editing
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P6.1 | S1 | Edit sessions, bounded undo/redo, `NXRS` autosave/crash recovery & external-edit conflict copies (`nexus-editor`) | P3.2 | `validated` |
| P6.2 | S1 | Pure-Rust TXT/Markdown/CSV/TSV editors (BOM, CRLF, quoting & formula guard) + honest PDF/DOCX/ODT/XLSX traits (`nexus-editor`) | P6.1 | `validated` |
| P6.3 | S1 | Bounded image/audio/video editing ops, codec license guards (`NFR-LIC-01`) & export traits (`nexus-editor`) | P6.1 | `validated` |
| P6.4 | S1 | Golden round-trip fidelity, recovery, conflict & scale validation (`txt`/`md`/`csv`/`tsv` UTF-8 verified) | P6.2, P6.3 | `validated` |

## Stage 7 — Security, Sync and Storage
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P7.1 | S1 | `XChaCha20-Poly1305` AEAD, `Argon2id` KDF, AAD-bound key wrap, `Zeroize` keys & Ed25519 identity (`nexus-crypto`) | P2.3 | `validated` |
| P7.2 | S1 | Zero-knowledge E2E encrypted sync, Ed25519 device auth/revocation, selective sync & binary conflict copies (`nexus-sync`) | P7.1 | `validated` |
| P7.3 | S1 | Read-only storage analytics & approval-gated cleanup recommendations (`nexus-storage`) | P3.2 | `validated` |

## Stage 8 — Automation and Advanced Features
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P8.1 | S1 | Safe workflow engine, default dry-run, approval gates, `EC-16` untrusted firewall & audit log (`nexus-workflows`) | P5.3, P7.1 | `validated` |
| P8.2 | S1 | Signed versioned plugin manifests, SPDX/API gates & deny-by-default capability broker (`nexus-plugins`) | P7.2, P8.1 | `validated` |

## Stage 9 — Production Readiness
| Phase | Scope | Depends On | Status |
|---|---|---|---|
| P9.1 | S1 | Full Rust/Flutter regression, release build, `cargo-audit`, `cargo-deny`, secrets/unsafe/SPDX audit & gap report | P6.4, P7.3, P8.2 | `validated` |
| P9.2 | S1 | Release-readiness checklist (`v0.1.0` pre-release), onboarding guide & honest README handoff *(signing/tagging/GitHub Release blocked on `OQ-07`, `P1.3/S2`, SDKs/certs)* | P9.1 | `validated` |
