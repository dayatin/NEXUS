# NEXUS — System Architecture & 20-Module Dependency DAG

**Document ID**: `NEXUS-ARCH-001`  
**Status**: `validated` (Stage 0 → P0.3/S1 approved)  
**Traces To**: `FR-ARCH-01..05`, [ADR-001](../adr/ADR-001-modular-monolith-and-20-modules.md)–[ADR-005](../adr/ADR-005-provider-neutral-ai-and-media-licensing.md)

## 1. High-Level Architecture

```mermaid
flowchart TD
    UI["Flutter / Dart Adaptive UI (16 Views)"] --> API["api (nexus_api + flutter_rust_bridge 2.x)"]
    API --> L4["Layer 4: ai, knowledge, editor, sync, workflows, plugins"]
    API --> L3["Layer 3: search, semantic, documents, media"]
    API --> L2["Layer 2: filesystem, metadata, indexer"]
    L4 --> L3
    L4 --> L2
    L3 --> L1["Layer 1: crypto, storage (SQLite WAL), jobs"]
    L2 --> L1
    L1 --> L0["Layer 0 (Pure Rust / WASM-clean): kernel, domain, events"]
    L2 -. "Thin OS Adapters" .-> OS["Win / Linux / macOS / Android / iOS / Web"]
    L4 -. "Dynamic / Opt-In" .-> EXT["Models / Cloud AI / Self-Hosted Sync Server"]
```

## 2. The 20 Modules — Responsibilities & Acyclic Dependency Rules

Every arrow points **strictly downward / left-to-right** (verified acyclic). No reverse or circular imports are permitted.

| # | Module | Layer | Coupling | Single Responsibility | Allowed Internal Dependencies |
|---:|---|---:|---|---|---|
| 1 | `kernel` | 0 | `Pure` | Shared IDs, clock/time traits, `NexusError`, `CancelToken`, config/log traits | *(none)* |
| 2 | `domain` | 0 | `Pure` | Canonical entities (File, Root, Tag, Collection, Citation, GraphEdge), invariants, scopes | `kernel` |
| 3 | `events` | 0 | `Pure` | Typed domain event structs, bus trait, subscription cursors | `kernel`, `domain` |
| 4 | `crypto` | 1 | `Pure` | Content hashing (BLAKE3/SHA-256), AEAD, KDF, key wrap, device keypair traits | `kernel` |
| 5 | `storage` | 1 | `OS-Adapter` | Canonical SQLite WAL repo, migrations, `search_outbox`, storage analytics queries | `kernel`, `domain`, `crypto` |
| 6 | `jobs` | 1 | `OS-Adapter` | Bounded async scheduler, priorities, pause/resume/cancel, adaptive CPU/RAM/thermal/battery policy | `kernel`, `domain`, `events` |
| 7 | `filesystem` | 2 | `OS-Adapter` | Storage roots, watchers (`notify`/OS adapters), safe atomic ops, traversal/symlink guards, trash/undo | `kernel`, `domain`, `events` |
| 8 | `metadata` | 2 | `Pure`/`OS-Adapter` | MIME sniffing, EXIF/ID3/doc core props, perceptual/content hash wrappers, safe preview meta | `kernel`, `domain`, `filesystem` |
| 9 | `indexer` | 2 | `OS-Adapter` | Discovery, incremental watch reconciliation, drive remount identity, outbox emitter | `kernel`, `domain`, `events`, `jobs`, `filesystem`, `metadata`, `storage` |
| 10 | `search` | 3 | `OS-Adapter` | Rebuildable Tantivy index + SQLite FTS5 fallback, outbox consumer, multilingual ranking, fuzzy | `kernel`, `domain`, `storage` |
| 11 | `documents` | 3 | `Optional-Native` | Text/structure/PDF table extraction (PDFium/`lopdf`/OOXML/ODF/MD/CSV/XLSX), OCR dispatch | `kernel`, `domain`, `filesystem`, `metadata`, `jobs` |
| 12 | `media` | 3 | `Optional-Native` | Image thumbs/similarity, audio waveform/STT dispatch, video strips/scene detection | `kernel`, `domain`, `filesystem`, `metadata`, `jobs` |
| 13 | `semantic` | 3 | `Pure` | Chunking, `i8` scalar-quantized vector index, permission pre-filtering, hybrid RRF fusion & rerank | `kernel`, `domain`, `storage`, `search` |
| 14 | `ai` | 4 | `Optional-Native` | Model registry, `Embedder`/`Reranker`/`OcrEngine`/`Transcriber`/`LlmRunner` traits, consent-gated cloud, RAG citations, prompt-injection firewall | `kernel`, `domain`, `events`, `jobs`, `semantic`, `search`, `documents`, `media` |
| 15 | `knowledge` | 4 | `Pure` | Relational-projection knowledge graph, entity/relation extraction, provenance & confidence queries | `kernel`, `domain`, `storage`, `ai`, `search` |
| 16 | `editor` | 4 | `Optional-Native` | Edit sessions, undo/redo, autosave, crash recovery, conflict detection, format editing adapters | `kernel`, `domain`, `events`, `filesystem`, `metadata`, `documents`, `media` |
| 17 | `sync` | 4 | `OS-Adapter` | Device identity, E2E encrypted blob/meta client, selective sync, resumable chunks, conflict copies | `kernel`, `domain`, `events`, `jobs`, `crypto`, `storage`, `filesystem` |
| 18 | `workflows` | 4 | `Pure` | Event triggers, deterministic/AI conditions, dry-run, approval gates, audit log, offline queue | `kernel`, `domain`, `events`, `jobs`, `storage`, `filesystem`, `search`, `ai`, `sync` |
| 19 | `plugins` | 4 | `Optional-Native` | Versioned manifest, declared capability permissions, sandboxed host/broker | `kernel`, `domain`, `events`, `jobs`, `crypto` |
| 20 | `api` | 5 | `Bridge` | Thin `nexus_api` facade wired to `flutter_rust_bridge` stable `2.x`; DTO mapping, versioning, error guard | All 19 modules above |

## 3. Core Cross-Cutting Flows
1. **Location-Preserving Indexing**: OS watcher (`filesystem`) → normalized event → bounded job (`jobs`) → hash/meta (`metadata`) → atomic SQLite write + `search_outbox` row (`storage`) → async Tantivy index update (`search`). Original file is **never moved or modified**.
2. **Permission-Aware Hybrid RAG**: User query (`api`) → query analysis (`search` + `semantic`) → root/permission pre-filter applied to both Tantivy filter & `i8` vector scan → hybrid fusion + rerank → untrusted-content delimiter wrapping (`ai`) → LLM synthesis with verifiable `(file_id, page/line/time_ms, span_hash)` citations (`FR-AI-04`).
3. **Safe Editing Round-Trip**: Open session (`editor`) → snapshot original `(hash, mtime)` → edit in memory/WAL autosave → pre-save external-change check (`EC-11`) → temp-file write + `fsync` + verify → atomic rename + undo record.
4. **E2E Encrypted Sync**: Local change (`storage`/`filesystem`) → encrypt content & metadata with client keys (`crypto`) → chunk/hash upload (`sync`) → server sees ciphertext only → concurrent binary edit always creates explicit conflict copy (`FR-SYNC-03`).

## 4. Platform-Subsetting Rules
- **Desktop (Win/Linux/macOS)**: Full 20 modules (optional native AI packs & PDFium/LGPL FFmpeg).
- **Mobile (Android/iOS)**: All core modules with scoped OS adapters, capped job concurrency, thermal/jetsam limits, small optional models.
- **Web/PWA**: Layer 0 (`kernel`, `domain`, `events`) + pure-Rust subsets (`crypto`, `metadata`, `semantic`, `documents` MD/TXT/CSV); OS-coupled native adapters gracefully replaced or honestly disabled per [PLATFORM_MATRIX.md](../requirements/PLATFORM_MATRIX.md).
