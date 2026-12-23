-- Zero-move PIN/biometric locked folders ledger (Subphase 15.2.1).
-- Original files are NEVER moved, modified, or encrypted by this table;
-- only the salted Argon2id PIN hash is persisted (never plaintext).
CREATE TABLE IF NOT EXISTS locked_folders (
    root_id TEXT NOT NULL,
    rel_path TEXT NOT NULL,
    pin_salt_hex TEXT NOT NULL,
    pin_hash_hex TEXT NOT NULL,
    created_at_ms INTEGER NOT NULL,
    PRIMARY KEY (root_id, rel_path),
    FOREIGN KEY (root_id) REFERENCES storage_roots(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_locked_folders_root ON locked_folders(root_id);
