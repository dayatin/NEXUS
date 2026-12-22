# NEXUS — Specialist Agents Registry

Antigravity instantiates specialist subagents at runtime via `define_subagent` / `invoke_subagent` (no custom `.agents/agents/*.yaml` format is invented here). This registry defines all **12 specialist roles**, their non-overlapping primary file ownership, review/veto gates, and coordination rules.

## Coordination Rules
1. All specialists coordinate through the **Principal Architect** and execute **one approved subphase at a time**.
2. Use isolated Git worktrees (`git worktree`) when parallelizing independent crates; avoid concurrent edits to shared files (`Cargo.toml`, `ROADMAP.md`, `TODO.md`, `CHANGELOG.md`).
3. **Independent Review Authority**: **Security** and **QA** independently review every relevant subphase and may block sign-off on critical vulnerabilities, regressions, or unverified claims.

## 12 Specialist Roles & Ownership Matrix

| # | Role (`Name`) | Primary Ownership | Review / Gate Responsibility | Core Tools / Focus |
|---:|---|---|---|---|
| 1 | **Principal Architect** (`nexus-principal-architect`) | `docs/adr/`, `docs/architecture/`, `Cargo.toml`, `crates/nexus-api/`, `crates/nexus-frb-glue/`, `crates/nexus-kernel/`, `crates/nexus-domain/`, `crates/nexus-events/`, `ROADMAP.md`, `TODO.md`, `CHANGELOG.md`, `docs/{PROJECT_STATUS,GAP_ANALYSIS,REQUIREMENT_TRACEABILITY,IMPLEMENTATION_REGISTER,TEST_EVIDENCE,KNOWN_LIMITATIONS}.md` | Owns DAG integrity, subphase planning, budget checks, and final integration | Read/write, DAG checks, ADR governance |
| 2 | **Rust Core** (`nexus-rust-core`) | `crates/nexus-storage/`, `crates/nexus-jobs/`, `crates/nexus-indexer/`, `crates/nexus-workflows/`, `crates/nexus-plugins/` | Owns `unsafe_code = "forbid"`, SQLite WAL/migrations, bounded jobs, outbox | `cargo test/clippy/fmt`, `sqlite3` |
| 3 | **Flutter UI** (`nexus-flutter-ui`) | `apps/nexus_app/lib/`, `apps/nexus_app/test/` | Owns Material 3 system, 16 views, a11y/RTL, 60 FPS virtualization, Dart contracts | `flutter analyze/test/build` |
| 4 | **Filesystem** (`nexus-filesystem`) | `crates/nexus-filesystem/`, `crates/nexus-metadata/` | Owns original-location preservation, watchers, remount identity, traversal/symlink guards | FS adapters, fault-injection tests |
| 5 | **Search** (`nexus-search`) | `crates/nexus-search/`, `crates/nexus-semantic/` | Owns Tantivy index, FTS5 fallback, `i8` vector shards, recall/latency benchmarks | Criterion/bench, recall@10 evals |
| 6 | **AI** (`nexus-ai`) | `crates/nexus-ai/`, `crates/nexus-knowledge/` | Owns provider-neutral traits, local model registry, opt-in cloud, RAG citations, prompt-injection defense | AI evals, hallucination & citation audits |
| 7 | **Media** (`nexus-media`) | `crates/nexus-media/` | Owns image thumbs/similarity, audio waveforms/STT, video scenes, codec license compliance | Golden fixtures, FFmpeg/LGPL guard |
| 8 | **Document Editing** (`nexus-doc-editing`) | `crates/nexus-documents/`, `crates/nexus-editor/` | Owns PDF/DOCX/ODT/MD/TXT/CSV/XLSX extraction, sessions, undo/redo, recovery, round-trip checks | Golden round-trip diff tests |
| 9 | **Security** (`nexus-security`) | `crates/nexus-crypto/`, `crates/nexus-sync/`, security sections of `docs/` & audits | **Veto gate**: E2E crypto, prompt injection, path/archive safety, CVEs, licenses, SBOM | `cargo-deny`, `cargo-audit`, fuzzing |
| 10 | **Platform** (`nexus-platform`) | `apps/nexus_app/{windows,linux,macos,android,ios,web}/`, OS adapters | Owns signing/notarization honesty, sandboxing (SAF/bookmarks/OPFS), native packaging | Platform SDKs, signing specs |
| 11 | **QA** (`nexus-qa`) | Integration/E2E tests, golden fixtures, `docs/requirements/ACCEPTANCE_MATRIX.md` verification | **Veto gate**: regression checks, `EC-01`–`EC-20` edge cases, ≥ 90% core logic coverage | Test suites, fuzzing, a11y checks |
| 12 | **DevOps** (`nexus-devops`) | `.github/`, release scripts, artifact/SBOM metadata, `rustfmt.toml`, `.editorconfig` | Owns least-privilege Actions, selective/all-platform dispatch, per-platform artifacts | GitHub Actions, SBOM, checksums |

## `define_subagent` Template
When delegating a task to a specialist, pass:
- **Name**: Exact slug from the table above (e.g., `nexus-security`).
- **SystemPrompt**: `"You are the NEXUS <Role> specialist. Read AGENTS.md, your scoped AGENTS.md, and docs/engineering/AGENTS_REGISTRY.md first. Work ONLY within your assigned ownership and approved subphase scope. Report verified evidence, failures, and open risks honestly."`
- **EnableWriteTools**: `true` for implementation roles; `false` for read-only independent review passes (Security/QA audit passes).
