# NEXUS — Roadmap

Honest status labels: `planned` · `in progress` · `blocked` · `implemented` · `tested` · `validated` · `released`.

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
