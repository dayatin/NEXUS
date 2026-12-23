-- Persistent media metadata cache for <50 ms Gallery startup & real EXIF filtering (Subphase 12.1.1).
CREATE TABLE IF NOT EXISTS media_metadata (
    file_id INTEGER PRIMARY KEY,
    width INTEGER,
    height INTEGER,
    duration_ms INTEGER,
    captured_at_ms INTEGER,
    camera_make TEXT,
    camera_model TEXT,
    lens_model TEXT,
    gps_lat REAL,
    gps_lon REAL,
    orientation INTEGER,
    date_source TEXT NOT NULL DEFAULT 'mtime',
    updated_size_bytes INTEGER NOT NULL DEFAULT 0,
    updated_mtime_ms INTEGER NOT NULL DEFAULT 0,
    FOREIGN KEY (file_id) REFERENCES files(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_media_meta_captured ON media_metadata(captured_at_ms);
CREATE INDEX IF NOT EXISTS idx_media_meta_camera ON media_metadata(camera_model);
CREATE INDEX IF NOT EXISTS idx_media_meta_gps ON media_metadata(gps_lat);
