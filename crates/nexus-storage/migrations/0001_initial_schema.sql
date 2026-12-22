-- NEXUS Migration 0001: Canonical 18-table schema matching DATABASE_AND_INDEXING_SPEC.md

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    applied_at_ms INTEGER NOT NULL
);

CREATE TABLE storage_roots (
    id TEXT PRIMARY KEY,
    label TEXT NOT NULL,
    canonical_uri TEXT NOT NULL,
    volume_uuid TEXT,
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
    display_name_nfc TEXT NOT NULL,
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
    os_inode_key TEXT,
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
    locator_json TEXT NOT NULL,
    text_excerpt TEXT,
    span_hash BLOB NOT NULL,
    generation INTEGER NOT NULL
);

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

CREATE TABLE search_outbox (
    seq INTEGER PRIMARY KEY AUTOINCREMENT,
    file_id INTEGER NOT NULL,
    op TEXT NOT NULL CHECK (op IN ('upsert','delete')),
    generation INTEGER NOT NULL,
    enqueued_at_ms INTEGER NOT NULL,
    processed_at_ms INTEGER
);

CREATE INDEX idx_files_name_nfc ON files(display_name_nfc);
CREATE INDEX idx_files_ext_mtime ON files(ext, mtime_ms DESC, size_bytes) WHERE is_deleted = 0;
CREATE INDEX idx_files_root_avail ON files(root_id, availability) WHERE is_deleted = 0;
CREATE INDEX idx_hashes_digest ON file_hashes(algo, digest);
CREATE INDEX idx_chunks_file ON chunks(file_id);
CREATE INDEX idx_outbox_pending ON search_outbox(seq) WHERE processed_at_ms IS NULL;
