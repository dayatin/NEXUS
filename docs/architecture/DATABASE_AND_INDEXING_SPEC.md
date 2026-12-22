# NEXUS — Database, Search Outbox & Vector Index Specification

**Document ID**: `NEXUS-DB-001`  
**Status**: `validated` (Stage 0 closed; approved by user)  
**Traces To**: `FR-ARCH-04`, `FR-FM-01/05/06`, `FR-SRCH-01/02`, `FR-AI-06`, `FR-SYNC-01..03`, [ADR-003](../adr/ADR-003-canonical-sqlite-and-tantivy-search.md), [ADR-004](../adr/ADR-004-permission-aware-quantized-vector-search.md)

## 1. Canonical SQLite DDL (`WAL`, `foreign_keys=ON`)

All tables are versioned via `schema_migrations`. Original files stay at their canonical locations; `files` stores relative paths (`rel_path`) anchored to `storage_roots.id`.

```sql
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
PRAGMA synchronous = NORMAL;

CREATE TABLE schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    applied_at_ms INTEGER NOT NULL
);

CREATE TABLE storage_roots (
    id TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    canonical_uri TEXT NOT NULL,       -- OS path, SAF URI, or bookmark token
    volume_uuid TEXT,                  -- For removable drive reconciliation
    availability TEXT NOT NULL CHECK (availability IN ('online','offline','missing','revoked')),
    sync_enabled INTEGER NOT NULL DEFAULT 0,
    created_at_ms INTEGER NOT NULL,
    last_scanned_at_ms INTEGER
);

CREATE TABLE files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    root_id TEXT NOT NULL REFERENCES storage_roots(id) ON DELETE CASCADE,
    rel_path TEXT NOT NULL,
    display_name TEXT NOT NULL,
    display_name_nfc TEXT NOT NULL,    -- Normalized key (EC-01)
    ext TEXT NOT NULL DEFAULT '',
    mime TEXT NOT NULL DEFAULT 'application/octet-stream',
    size_bytes INTEGER NOT NULL,
    mtime_ms INTEGER NOT NULL,
    ctime_ms INTEGER,
    availability TEXT NOT NULL CHECK (availability IN ('online','offline','missing')),
    generation INTEGER NOT NULL DEFAULT 1,
    is_deleted INTEGER NOT NULL DEFAULT 0,
    UNIQUE(root_id, rel_path)
);

CREATE TABLE file_identities (
    file_id INTEGER PRIMARY KEY REFERENCES files(id) ON DELETE CASCADE,
    os_inode_key TEXT,                 -- dev:ino or NTFS FileId
    volume_uuid TEXT,
    last_seen_ms INTEGER NOT NULL
);

CREATE TABLE file_hashes (
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    algo TEXT NOT NULL CHECK (algo IN ('blake3','sha256','phash')),
    digest BLOB NOT NULL,
    computed_at_ms INTEGER NOT NULL,
    PRIMARY KEY(file_id, algo)
);

CREATE TABLE tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    color_token TEXT
);

CREATE TABLE file_tags (
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    tag_id INTEGER NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    source TEXT NOT NULL CHECK (source IN ('manual','rule','ai_suggested')),
    confidence REAL NOT NULL DEFAULT 1.0,
    PRIMARY KEY(file_id, tag_id)
);

CREATE TABLE collections (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    kind TEXT NOT NULL CHECK (kind IN ('manual','smart')),
    rule_json TEXT,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE chunks (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    modality TEXT NOT NULL CHECK (modality IN ('text','ocr','transcript','image','video_scene')),
    locator_json TEXT NOT NULL,        -- page / line_range / timestamp_ms / region
    text_excerpt TEXT,
    span_hash BLOB NOT NULL,           -- Verifiable citation anchor (FR-AI-04)
    generation INTEGER NOT NULL
);

-- Relational-projection Knowledge Graph (provenance + confidence required)
CREATE TABLE kg_entities (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    entity_type TEXT NOT NULL,
    canonical_name TEXT NOT NULL,
    normalized_key TEXT NOT NULL,
    confidence REAL NOT NULL,
    source_chunk_id INTEGER REFERENCES chunks(id) ON DELETE SET NULL,
    UNIQUE(entity_type, normalized_key)
);

CREATE TABLE kg_edges (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    src_entity_id INTEGER NOT NULL REFERENCES kg_entities(id) ON DELETE CASCADE,
    dst_entity_id INTEGER NOT NULL REFERENCES kg_entities(id) ON DELETE CASCADE,
    relation TEXT NOT NULL,
    confidence REAL NOT NULL,
    provenance_file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    provenance_chunk_id INTEGER REFERENCES chunks(id) ON DELETE SET NULL,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE jobs (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL,
    state TEXT NOT NULL CHECK (state IN ('queued','running','paused','completed','failed','cancelled')),
    priority INTEGER NOT NULL DEFAULT 0,
    payload_json TEXT NOT NULL,
    progress REAL NOT NULL DEFAULT 0.0,
    last_error TEXT,
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE edit_sessions (
    id TEXT PRIMARY KEY,
    file_id INTEGER NOT NULL REFERENCES files(id) ON DELETE CASCADE,
    base_hash BLOB,
    base_mtime_ms INTEGER NOT NULL,
    recovery_path TEXT,
    state TEXT NOT NULL CHECK (state IN ('active','saved','conflict','recovered','discarded')),
    updated_at_ms INTEGER NOT NULL
);

CREATE TABLE consent_grants (
    id TEXT PRIMARY KEY,
    provider TEXT NOT NULL,
    scope TEXT NOT NULL,
    granted_at_ms INTEGER NOT NULL,
    revoked_at_ms INTEGER
);

CREATE TABLE audit_log (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    actor TEXT NOT NULL,
    action TEXT NOT NULL,
    target TEXT,
    outcome TEXT NOT NULL,
    meta_json TEXT,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE sync_devices (
    device_id TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    public_key BLOB NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('active','revoked')),
    added_at_ms INTEGER NOT NULL,
    revoked_at_ms INTEGER
);

CREATE TABLE sync_state (
    file_id INTEGER PRIMARY KEY REFERENCES files(id) ON DELETE CASCADE,
    remote_version TEXT,
    last_synced_hash BLOB,
    last_synced_ms INTEGER,
    conflict_copy_of INTEGER REFERENCES files(id) ON DELETE SET NULL
);

-- Transactional Outbox keeping Tantivy synchronized with canonical SQLite
CREATE TABLE search_outbox (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    file_id INTEGER NOT NULL,
    op TEXT NOT NULL CHECK (op IN ('upsert','delete')),
    generation INTEGER NOT NULL,
    enqueued_at_ms INTEGER NOT NULL,
    processed_at_ms INTEGER
);

-- Covering indexes (fixes P0.2/S1 339.6 ms SQLite metadata-sort fallback bottleneck)
CREATE INDEX idx_files_name_nfc ON files(display_name_nfc);
CREATE INDEX idx_files_ext_mtime ON files(ext, mtime_ms DESC, size_bytes) WHERE is_deleted = 0;
CREATE INDEX idx_files_root_avail ON files(root_id, availability) WHERE is_deleted = 0;
CREATE INDEX idx_hashes_digest ON file_hashes(algo, digest);
CREATE INDEX idx_chunks_file ON chunks(file_id);
CREATE INDEX idx_outbox_pending ON search_outbox(seq) WHERE processed_at_ms IS NULL;
```

## 2. Tantivy Secondary Index Schema (`ADR-003`)
| Field | Tantivy Type | Purpose & Pitfall Mitigation |
|---|---|---|
| `file_id` | `u64` (`INDEXED \| STORED \| FAST`) | Join key back to SQLite `files.id` |
| `root_id_hash` | `u64` (`INDEXED \| FAST`) | Permission/root pre-filtering |
| `rel_path_exact` | `STRING` | Exact untokenized lookup (avoids `_`-splitting pitfall from P0.2/S1!) |
| `display_name` | `TEXT` (NFC + lowercase + Unicode tokenizer) | Progressive & fuzzy filename search |
| `ext`, `mime`, `tags` | `STRING \| FAST` | Exact facet filters & counts |
| `size_bytes` | `u64` (`FAST \| INDEXED`) | Range filter queries |
| `mtime_ms` | `i64` (`FAST \| INDEXED`) | Fast sort/range queries |
| `body` | `TEXT` (non-`STORED`) | BM25 content search; excerpts fetched from SQLite `chunks` |

**Outbox Sync Protocol**:
1. Every insert/update/delete on `files`/`file_tags`/`chunks` appends a `search_outbox` row inside the **same SQLite transaction**.
2. Background `search` worker drains pending rows in bounded batches, checks `generation` monotonicity, commits Tantivy, and marks `processed_at_ms`.
3. On crash or mismatch (`index_meta.generation != max_committed`), Tantivy rebuilds cleanly from canonical SQLite (`4.56 s` @ 500k synthetic baseline in P0.2/S1).

## 3. Quantized `i8` Vector Shard Format (`ADR-004`)
- Stored per model ID & dimension in `<data_dir>/vectors/<model_id>_d<dim>.nxv`:
  - Header: magic (`NXV1`), `dim: u16`, `count: u64`, `scale: f32`, `generation: u64`, `checksum: blake3`.
  - Parallel arrays: `chunk_ids: [u64; N]`, `root_ids: [u32; N]`, `tombstones: bitset`, `vectors: [i8; N * dim]`.
- Query applies `allowed_root_bitset` **before** dot-product accumulation (exact permission pre-filter, zero leakage!).
- Compaction rewrites shard when tombstones exceed 15%.
