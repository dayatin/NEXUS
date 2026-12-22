# S0-P0.2-03 — Functional Audit: Filesystem, Volumes, Storage & Safe Ops

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.2 (`Functional Audit`) → `S0-P0.2-03`
- **Owner:** Filesystem (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Crates Audited:** `crates/nexus-filesystem/` (`672` LOC), `crates/nexus-metadata/` (`236` LOC), `crates/nexus-storage/` (`1,893` LOC)
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: single source-level API/feature inspection *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Capability Audit by Crate

### `nexus-filesystem` (`672` src LOC, `159` `tests/` LOC)
- **Real & implemented:**
  - `path_guard.rs`: `validate_relative_path` (rejects empty, null bytes, leading separators, Windows drive prefixes, `..`) and `resolve_within_root`.
  - `discovery.rs`: `discover_root` (read-only walk, bounds, cancellation, permission resilience, symlink-loop safety, `SkippedEntry` reporting).
  - `atomic_ops.rs`: `file_mtime_ms` and `atomic_write_if_unchanged` (external-change conflict guard).
  - `safe_ops.rs`: `safe_rename`, `safe_copy`, `safe_move` returning `FileOpRecord` (`FileOpKind`).
- **Missing:**
  - **No OS volume/drive enumeration** (no `list_volumes()`, no removable-drive UUID detection on Win/Linux/macOS, no unmount/remount listener).
  - **No OS Trash / Recycle Bin or undo execution** (`safe_ops.rs` lacks `safe_trash()` / `restore_from_trash()` and an undo runner for `FileOpRecord`).
  - **No paginated single-directory listing helper** (`list_dir`) for Browse UI (only recursive `discover_root`).
  - **No `nexus-api` exposure** (`BUG-002`).

### `nexus-metadata` (`236` src LOC, `0` `tests/` LOC)
- **Real & implemented:** Cancellable `sha256_file`, bounded `read_header`, magic-byte + extension `detect_mime`.
- **Missing:** Zero EXIF/IPTC/GPS (images), zero ID3/FLAC/MP4 tags/duration/codec (audio/video), zero PDF/Office document properties, zero standalone `tests/*.rs` (`DEBT-008`).

### `nexus-storage` (`1,893` src LOC, `453` `tests/` LOC)
- **Real & implemented:**
  - `lib.rs`: Bundled `rusqlite` SQLite store in **WAL mode** (`foreign_keys = ON`, `synchronous = NORMAL`, `busy_timeout = 5000`), `PRAGMA integrity_check`.
  - `migrations.rs`: Forward versioned SQLite migrations.
  - `repo.rs`: `StorageRootRecord` (with `volume_uuid` & `availability` column), `UpsertFileInput`, `OutboxEntry`, `AuditEntry`.
  - `collections.rs`: `BrowseSort`, `BrowseFilter`, `SmartCollectionRule`, `CollectionRecord`, `DuplicateGroup`.
  - `analytics.rs`: `RootUsage`, `ExtensionUsage`, `StorageSummary`, `CleanupKind`, `CleanupRecommendation`.
  - `knowledge.rs`: `ChunkRecord`, `KgEntityRecord`, `KgEdgeRecord`, `normalize_entity_key`.
- **Missing:**
  - **No encryption at rest** (plain bundled SQLite; no SQLCipher or field-level encryption for sensitive index/cache metadata per `FR-PRIV-01`).
  - **No backup/export/purge/down-migration API** wired to user controls.
  - **No `nexus-api` exposure** (`BUG-002`).

---

## 2. Findings & Defects Logged (`BUG-*`, `DEBT-*`)

| ID | Severity | Type | Description | Evidence | Target Fix |
|---|---|---|---|---|---|
| `BUG-007` | High | Missing Core Ops | `nexus-filesystem` lacks OS volume/drive enumeration (`list_volumes` + UUID/hot-plug), OS Trash/restore (`safe_trash`), undo execution for `FileOpRecord`, and paginated `list_dir` browsing; `nexus-metadata` lacks EXIF/ID3/container metadata extraction. | `crates/nexus-filesystem/src/`, `crates/nexus-metadata/src/` | Stage 3 (`P3.1`, `P3.3`) & Stage 4 (`P4.3`) |
| `DEBT-017` | Medium | Privacy / Storage | `nexus-storage` uses unencrypted bundled SQLite (no SQLCipher / field-level encryption for sensitive metadata per `FR-PRIV-01`); lacks backup/restore/purge helpers and down-migration tests. | `crates/nexus-storage/src/lib.rs`, `migrations.rs` | Stage 8 (`P8.1`) |

## 3. Acceptance Criteria Verification & Next Step
- [x] Audited public surface and implementation status of `nexus-filesystem`, `nexus-metadata`, and `nexus-storage`.
- [x] Checked path traversal, symlink, atomic-write, WAL, volume, trash, encryption, and metadata gaps.
- [x] Read-only audit: zero source modifications.
- **Next Proposed Subphase (NOT Started):** **`S0-P0.2-04` — Functional Audit: Indexing, Watchers & Tantivy Search** (`READY`, awaiting explicit approval).
