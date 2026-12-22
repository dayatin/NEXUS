# S0-P0.2-04 — Functional Audit: Indexing, Watchers & Tantivy Search

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.2 (`Functional Audit`) → `S0-P0.2-04`
- **Owner:** Search (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Files Audited:** `crates/nexus-indexer/src/{lib,watcher}.rs`, `crates/nexus-search/src/lib.rs`
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: full read of indexer, watcher, and search engine sources *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Real Implemented Strengths
- **`index_storage_root` (`nexus-indexer/src/lib.rs`):** Incremental reconciliation skips unchanged `(size_bytes, mtime_ms)` files, respects `CancelToken`, **never** marks unseen files deleted on `cancelled` or `truncated` scans, streams SHA-256 hashes, and emits `DomainEvent::{FileIndexed, FileRemoved}`.
- **`RootWatcher` (`nexus-indexer/src/watcher.rs`):** Uses real `notify 9.0.1` `RecommendedWatcher` with recursive mode, bounded `sync_channel` (`DEFAULT_WATCH_QUEUE_CAP = 1_024`), and burst debouncing.
- **`NexusSearchIndex` (`nexus-search/src/lib.rs`):** Real Tantivy `0.27` with bounded 15 MB writer heap, `exact_path_lookup` avoiding `_` tokenization pitfalls, BM25 `QueryParser`, Levenshtein-1 `FuzzyTermQuery`, `root_id`/`ext`/`tags`/`min_size_bytes` filters, `sync_outbox_batch`, and `rebuild_from_store`.

---

## 2. Real Bugs & Gaps Found (`BUG-008`, `BUG-009`, `BUG-010`)

| ID | Severity | Type | Description | Evidence | Target Fix |
|---|---|---|---|---|---|
| `BUG-008` | **High** | Data Loss in Index | `sync_outbox_batch` and `rebuild_from_store` both pass **`""`** (empty body!) to `write_doc`, losing **all full-text file content** on outbox sync or index rebuild! Additionally, `index_storage_root` hardcodes `volume_uuid: None` and `sync_enabled: false` in `store.upsert_root(...)`, silently overwriting prior root sync/volume state on every re-index! | `nexus-search/src/lib.rs:146,178`; `nexus-indexer/src/lib.rs:70-77` | Stage 3 (`P3.2`) & Stage 4 (`P4.1`) |
| `BUG-009` | Medium | Search API Gaps | `sync_outbox_batch` hardcodes `now_ms = 0` in `mark_outbox_processed(&seqs, 0)` (line 158); `search()` reloads reader synchronously on every call, has no `CancelToken`, no pagination/offset, no snippet highlights, no facet counts, no date/max-size filters, and `fuzzy` only supports single-term queries on `display_name` (not `body`). `upsert_document` creates/commits a fresh `IndexWriter` per file (inefficient for bulk). | `nexus-search/src/lib.rs:116-123,158,213-290` | Stage 4 (`P4.1`) |
| `BUG-010` | Medium | Watcher & Identity Gaps | `RootWatcher` silently swallows `notify` errors (`if let Ok(event) = res` hides permission revocation, `inotify` limits, drive unmounts), breaks silently on `TrySendError::Full` with no overflow flag, and provides no async background multi-root daemon loop. `index_storage_root` does not detect renames/moves (treats as delete+insert, risking lost tags/links) and does not trigger content extraction (`chunks`). | `nexus-indexer/src/watcher.rs:39-47`; `nexus-indexer/src/lib.rs` | Stage 3 (`P3.2`) |

*(Also note: `nexus-indexer` holds both workspace `#[allow(clippy::too_many_arguments)]` attributes logged in `DEBT-009`, and neither crate is exposed in `nexus-api` per `BUG-002`.)*

## 3. Acceptance Criteria Verification & Next Step
- [x] Read full source of `nexus-indexer/src/{lib,watcher}.rs` and `nexus-search/src/lib.rs`.
- [x] Verified incremental reconciliation, watcher safety, outbox sync, rebuild parity, and Tantivy query surface.
- [x] Logged exact file-and-line bugs (`BUG-008`, `BUG-009`, `BUG-010`).
- [x] Read-only audit: zero source modifications.
- **Next Proposed Subphase (NOT Started):** **`S0-P0.2-05` — Functional Audit: Previews, Extraction, OCR, Audio & Video Media** (`READY`, awaiting explicit approval).
