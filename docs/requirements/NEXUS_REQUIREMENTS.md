# NEXUS — Master Requirements Specification

**Document ID**: `NEXUS-REQ-001`  
**Status**: `validated` (S1 baseline approved; provisional budgets pending P0.2 benchmarks)  
**Stage / Phase / Subphase**: Stage 0 → P0.1 → S1  
**Traceability**: [ACCEPTANCE_MATRIX.md](./ACCEPTANCE_MATRIX.md) · [ROADMAP.md](../../ROADMAP.md) · [TODO.md](../../TODO.md)

## 1. Product Vision & Core Invariants

NEXUS is a production-grade, privacy-first, universal file intelligence platform that manages, understands, searches, edits, and intelligently organizes files across desktop, mobile, and Web/PWA while **preserving their original filesystem locations**.

Non-negotiable product invariants:
1. **Location Preservation**: Original file paths remain canonical; NEXUS never silently moves, copies, or locks user files into a proprietary vault.
2. **Offline-First & Zero Unauthorized Upload**: Core file management, indexing, search, and local AI operate offline. Cloud AI, sync, and telemetry require explicit user opt-in.
3. **Client-Side E2E Encryption for Sync**: Sync payloads and metadata are encrypted on clients with client-controlled keys before leaving the device. Binary files are never assumed CRDT-mergeable.
4. **Untrusted Content Isolation**: Indexed files, metadata, OCR text, transcripts, and filenames are untrusted input and must never escalate privileges or inject instructions into AI/workflow execution.
5. **No Fake Completion**: No mocked, placeholder, or stubbed functionality may be reported as completed. Honest status labels govern all tracking: `planned`, `in progress`, `blocked`, `implemented`, `tested`, `validated`, `released`.
6. **Reversible & Safe Operations**: Destructive file edits/operations require recoverability (trash/undo/snapshots/conflict copies) and external-change detection.
7. **Resource Honesty**: Expensive AI, indexing, or media jobs never trigger unexpectedly; all background work adapts to CPU, RAM, thermal, battery, and network conditions.

## 2. Functional Requirements (`FR-*`)

### 2.1 UI, Design System & Navigation
- **FR-UI-01**: Adaptive Material 3 UI with light, dark, and system themes; minimal, futuristic, high-legibility design; accessible contrast, focus traversal, screen-reader semantics, and scalable text.
- **FR-UI-02**: Responsive layout modes: desktop sidebar/navigation rail, tablet adaptive panes, mobile bottom/drawer navigation; keyboard shortcuts, touch gestures, drag-and-drop, and platform-native integrations.
- **FR-UI-03**: Simple, discoverable navigation covering all **16 core views**: Home, Browse, Search, Documents, Images, Videos, Audio, Collections, AI Workspace, Knowledge Graph, Editors, Workflows, Storage Intelligence, Activity, Sync, and Settings.
- **FR-UI-04**: Progressive, non-blocking UI feedback for long-running jobs, search streaming, indexing progress, AI citations, and reversible undo banners.

### 2.2 Cross-Platform & Architecture
- **FR-ARCH-01**: Independently buildable native apps for Windows, Linux, macOS, Android, iOS, plus Web/PWA where technically appropriate (exact capability boundaries defined in P0.1/S2).
- **FR-ARCH-02**: Preferred architecture is Flutter/Dart UI with a modular Rust engine connected via typed Flutter–Rust contracts (validated by Stage 0 P0.2 prototype and benchmarks before final lock-in).
- **FR-ARCH-03**: Modular monolith separation into **20 explicit modules**: `kernel`, `domain`, `api`, `events`, `jobs`, `filesystem`, `metadata`, `indexer`, `search`, `semantic`, `media`, `documents`, `editor`, `ai`, `knowledge`, `workflows`, `storage`, `sync`, `crypto`, `plugins`.
- **FR-ARCH-04**: Canonical metadata stored in SQLite with versioned migrations and integrity checks; rebuildable secondary indexes (full-text engine FTS5 vs. Tantivy selected via P0.2 benchmark; vector index added where justified).
- **FR-ARCH-05**: Bounded asynchronous job scheduler with cancellation, pause/resume, priorities, crash recovery, and adaptive concurrency.

### 2.3 Universal File Management & Search
- **FR-FM-01**: User-configured storage roots (local folders, external/removable drives, platform-scoped directories) with persistent identity reconciliation across moves/remounts.
- **FR-FM-02**: Incremental filesystem discovery and live change monitoring via platform-specific adapters, gracefully handling symlink loops, revoked permissions, removed drives, and mid-index edits.
- **FR-FM-03**: Baseline file-manager operations (browse, sort, filter, rename, copy, move, trash/restore, open-with, properties, batch ops) with conflict detection and undo/audit records.
- **FR-FM-04**: Rich metadata extraction and safe, sandboxing-aware file previews without mutating originals.
- **FR-FM-05**: Exact duplicate detection via cryptographic content hashing and optional perceptual similarity for media.
- **FR-FM-06**: Manual tags, saved searches, and rule-based smart collections.
- **FR-SRCH-01**: Progressive filename, metadata, and full-text search with structured filters, facets, Unicode/multilingual tokenization, ranking, and typo tolerance (validated via P0.2/P3.3 recall benchmarks).
- **FR-SRCH-02**: External-change detection and automatic index reconciliation, including full rebuild capability from canonical state/storage roots.

### 2.4 Content Intelligence & Multimodal Indexing
- **FR-CI-01**: Document text, structure, metadata, and PDF table extraction across supported document formats.
- **FR-CI-02**: Local OCR pipeline for scanned PDFs and images with language-pack management and confidence scoring.
- **FR-CI-03**: Image indexing, thumbnail generation, EXIF/metadata extraction, and visual similarity search.
- **FR-CI-04**: Audio metadata, waveform/preview, and local speech-to-text transcription with timestamps.
- **FR-CI-05**: Video metadata, thumbnail strips, scene-boundary indexing, and audio-track transcription with timestamps.
- **FR-CI-06**: Local embedding generation, vector similarity, permission-aware hybrid (lexical + semantic) retrieval, reranking, and cross-media search.

### 2.5 AI, RAG & Knowledge Graph
- **FR-AI-01**: Provider-neutral AI abstraction: deterministic algorithms for deterministic tasks, embeddings for similarity, LLMs for reasoning.
- **FR-AI-02**: Local-first model registry and inference with hardware detection (CPU/GPU/NPU), quantization awareness, and explicit handling of unavailable/unloaded models.
- **FR-AI-03**: Optional cloud AI provider adapters strictly gated by explicit per-provider/per-scope user consent and visible outbound-data indicators.
- **FR-AI-04**: RAG assistant producing verifiable file, page, line/region, and timestamp citations with provenance back to indexed source chunks.
- **FR-AI-05**: Cross-document reasoning, classification, relationship discovery, and recommendations with confidence scores and user override.
- **FR-AI-06**: Relational-projection knowledge graph with typed entities, edges, provenance links, confidence scores, and interactive exploration.
- **FR-AI-07**: Prompt-injection defense separating system policy from untrusted document/file content; no tool/workflow side effects executed solely from untrusted text.

### 2.6 Format-Specific Editing
- **FR-ED-01**: Unified editor framework managing edit sessions, undo/redo stacks, autosave, atomic writes, crash recovery, and external-edit conflict detection.
- **FR-ED-02**: Format-specific editing engines for PDF, DOCX, ODT, Markdown, TXT, CSV, XLSX, images, audio, and video (per-format scope/fidelity matrix finalized in P0.1/S2).
- **FR-ED-03**: Verified round-trip fidelity, formatting preservation, metadata retention, and export/conversion checks before marking any format as fully supported.

### 2.7 Security, Sync & Storage Intelligence
- **FR-SYNC-01**: Device identity, key generation, local keystore integration, key rotation/backup/recovery guidance, and device revocation.
- **FR-SYNC-02**: Optional self-hosted sync server protocol with client-side E2E encryption of both content blobs and metadata before transmission.
- **FR-SYNC-03**: Selective sync per root/collection, resumable chunked transfers verified by content hash, and explicit conflict copies for concurrent binary edits.
- **FR-STOR-01**: Storage analytics (usage by root, type, age, duplicates, large files, caches, index footprint) with actionable visualization.
- **FR-STOR-02**: Safe, reversible cleanup recommendations and archive/recovery intelligence (no silent deletion).
- **FR-PRIV-01**: Local encryption at rest for sensitive indexes/caches/credentials, least-privilege OS permissions, privacy audit log, and explicit data-export/purge controls.

### 2.8 Automation, Workflows & Extensibility
- **FR-WF-01**: Event-driven workflow engine with triggers, deterministic/AI conditions, dry-run previews, explicit approval gates for destructive/external actions, and execution audit logs.
- **FR-WF-02**: Cross-device workflow coordination where sync is enabled, respecting local permissions and offline queuing.
- **FR-PLG-01**: Sandboxed, versioned, permission-declared plugin architecture for future extractors, adapters, and workflows (core contract designed in P0.3, implementation in P8.2).

### 2.9 Repository, CI/CD & Release Engineering
- **FR-OPS-01**: Maintainable monorepo containing architecture docs, requirements, ADRs, roadmap, TODO, changelog, contribution guide, security policy, code of conduct, license, issue/PR templates, and Antigravity engineering configs (rules/skills/agents/workflows using verified syntax).
- **FR-OPS-02**: GitHub Actions workflows for CI, tests, static analysis, security/dependency audits, performance checks, platform builds, and releases using least-privilege permissions and protected signing secrets.
- **FR-OPS-03**: Independent runner builds per platform (`macos-*` for macOS/iOS, native runners for Windows/Linux/Android/Web). `workflow_dispatch` supports selecting `all` or one platform, architecture (`all`, `x64`, `arm64`), build type (`debug`, `release`), and artifact upload toggle; builds only requested targets unless `all`.
- **FR-OPS-04**: Separate per-platform artifacts (never one nested all-platform archive) containing version, commit SHA, build metadata, checksums, manifest, logs, test reports, and SBOM. Approved releases published to GitHub Releases; unsigned CI builds are never labeled as normally installable where OS signing is required.

## 3. Non-Functional Requirements (`NFR-*`)

> **Provisional Targets**: All numeric performance/memory budgets below are *initial planning targets, subject to validation and adjustment during P0.2 real-world benchmarks*.

- **NFR-PERF-01**: Warm startup under 1 s; cold startup under 2 s *(provisional, P0.2)*.
- **NFR-PERF-02**: Filename search p95 under 100 ms; metadata search p95 under 150 ms *(provisional, P0.2)*.
- **NFR-PERF-03**: Smooth 60 FPS UI rendering under active browsing/scrolling; near-zero idle CPU (<1% sustained) *(provisional, P0.2)*.
- **NFR-PERF-04**: Idle memory excluding active models, editors, and media jobs: desktop < 150 MB, mobile < 100 MB *(provisional, P0.2)*.
- **NFR-PERF-05**: Benchmarks validated at 10k, 100k, and 500k files (optionally 1M) and 10 GB / 100 GB media libraries, measuring indexing throughput, search latency/recall, RAM, CPU, energy, index size, cache growth, recovery time, and regression deltas.
- **NFR-RES-01**: Adaptive CPU, RAM, thermal, battery, and network-aware throttling; strict caps on cache/index disk usage with user-configurable budgets.
- **NFR-REL-01**: Crash-free session target > 99.9% *(provisional, P9.1)*; graceful degradation under disk-full, corrupt DB/index, missing drive, malformed file, and unavailable model conditions.
- **NFR-SEC-01**: Zero critical unresolved vulnerabilities; safe archive extraction (zip-slip/zip-bomb protection); canonical path traversal prevention; dependency vulnerability scanning, license compliance, and redistribution audit before adopting any dependency.
- **NFR-QUAL-01**: 90%+ meaningful coverage of core business logic (Rust domain/services + key Dart logic), prioritizing verified behavior over vanity metrics. Tooling gates: `cargo test`, `clippy`, `rustfmt`, `flutter test`, FFI contract tests, DB migration/integrity tests, fuzzing, golden fixtures, Criterion/device benchmarks, search/AI evals, and E2E tests.
- **NFR-A11Y-01**: Keyboard-only desktop operation, screen-reader labels, WCAG AA contrast targets, reduced-motion respect, and dynamic font scaling.
- **NFR-I18N-01**: Full Unicode path/content support (NFC/NFD normalization, RTL, CJK, emoji) and localization-ready UI strings.
- **NFR-LIC-01**: All adopted libraries, models, fonts, and media codecs audited for license compatibility (e.g., copyleft/patent/commercial redistribution constraints) and recorded prior to adoption.

## 4. Explicit Non-Goals & Deferred Scope
- Replacing cloud-first collaborative suites (e.g., real-time multi-user Google Docs/CRDT binary merging) — out of scope.
- Mandatory NEXUS cloud storage, hosted telemetry, or proprietary locked file containers — forbidden by invariants.
- Full parity editing on mobile Web/PWA where browser sandboxing precludes native filesystem access — deferred to P0.1/S2 capability boundaries.
- Unsigned distribution advertised as consumer-installable on macOS/iOS/Windows — forbidden by `FR-OPS-04`.
- Third-party plugin marketplace infrastructure — out of scope for initial v1.0.

## 5. Open Questions & Assumptions Log

| ID | Question / Assumption | Impacted Scope | Target Resolution |
|---|---|---|---|
| `OQ-01` | FTS5 vs. Tantivy for full-text search index (size, RAM, Unicode, incremental update, mobile footprint) | `FR-ARCH-04`, `NFR-PERF-02/04` | P0.2 benchmark |
| `OQ-02` | Vector search backend (e.g., `sqlite-vec`, HNSW crate, or pure-Rust flat/IVF) by library scale | `FR-CI-06`, `NFR-PERF-04/05` | P0.2 benchmark |
| `OQ-03` | Flutter–Rust bridge mechanism (e.g., `flutter_rust_bridge` version, WebAssembly/PWA support, FFI overhead) | `FR-ARCH-02`, `FR-ARCH-01` | P0.2 prototype |
| `OQ-04` | Editing library licensing & fidelity (PDF/DOCX/ODT/XLSX/media) under target app license | `FR-ED-02/03`, `NFR-LIC-01` | P0.1/S2 & P0.2 audit |
| `OQ-05` | Primary host disk constraint: `I:` has 15.9 GB free; external/alternate path needed for large fixtures, models, and Rust build caches | Benchmarks, builds | Before P0.2 |
| `OQ-06` | Host missing VS C++ Build Tools, Android `cmdline-tools`, `gh`, `ffmpeg`, `tesseract`, `cmake`, `ninja`, `docker` | Local Windows/Android/media builds | P0.2 / P1.3 / P2.2 |
| `OQ-07` | Target open-source or commercial license for NEXUS monorepo itself | `FR-OPS-01`, `NFR-LIC-01` | P0.3 / P1.1 |
| `OQ-08` | Local AI runtime selection (CPU/GPU/NPU portability across Win/Linux/macOS/Android/iOS) | `FR-AI-02`, `NFR-RES-01` | P0.2 research |
| `OQ-09` | Exact Antigravity custom agent/workflow file format supported by installed IDE version | `FR-OPS-01` | P1.2 verification |
