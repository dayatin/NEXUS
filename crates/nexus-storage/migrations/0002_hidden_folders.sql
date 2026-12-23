-- Zero-move user-hidden folders & .nomedia exclusion ledger (Subphase 11.2.1).
CREATE TABLE IF NOT EXISTS hidden_folders (
    root_id TEXT NOT NULL,
    rel_path TEXT NOT NULL,
    reason TEXT NOT NULL DEFAULT 'user_hidden',
    created_at_ms INTEGER NOT NULL,
    PRIMARY KEY (root_id, rel_path),
    FOREIGN KEY (root_id) REFERENCES storage_roots(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_hidden_folders_root ON hidden_folders(root_id);
