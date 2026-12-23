//! Persistent SQLite media metadata & EXIF cache (`Subphase 12.1.1`).

use crate::{NexusStore, map_sqlite_err};
use nexus_kernel::{FileId, NexusResult};
use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Cached dimensions, duration, and real EXIF metadata for one indexed file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MediaMetadataRecord {
    /// Owning canonical file ID.
    pub file_id: u64,
    /// Pixel width when known.
    pub width: Option<u32>,
    /// Pixel height when known.
    pub height: Option<u32>,
    /// Audio/video duration in milliseconds when known.
    pub duration_ms: Option<u64>,
    /// Real capture timestamp (EXIF UTC ms) when known.
    pub captured_at_ms: Option<i64>,
    /// Camera manufacturer (`Make`).
    pub camera_make: Option<String>,
    /// Camera model (`Model`).
    pub camera_model: Option<String>,
    /// Lens model (`LensModel`).
    pub lens_model: Option<String>,
    /// Signed decimal GPS latitude.
    pub gps_lat: Option<f64>,
    /// Signed decimal GPS longitude.
    pub gps_lon: Option<f64>,
    /// EXIF orientation (`1..=8`).
    pub orientation: Option<u16>,
    /// Provenance of the effective display date (`"exif"` or `"mtime"`).
    pub date_source: String,
    /// File byte size when this cache entry was computed.
    pub updated_size_bytes: u64,
    /// File `mtime_ms` when this cache entry was computed.
    pub updated_mtime_ms: i64,
}

impl NexusStore {
    /// Insert or update cached media metadata for `record.file_id`.
    pub fn upsert_media_metadata(&mut self, record: &MediaMetadataRecord) -> NexusResult<()> {
        let date_source = if record.date_source.trim().is_empty() {
            if record.captured_at_ms.is_some() {
                "exif"
            } else {
                "mtime"
            }
        } else {
            record.date_source.trim()
        };
        self.conn
            .execute(
                "INSERT INTO media_metadata (
                    file_id, width, height, duration_ms, captured_at_ms,
                    camera_make, camera_model, lens_model, gps_lat, gps_lon,
                    orientation, date_source, updated_size_bytes, updated_mtime_ms
                ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
                ON CONFLICT(file_id) DO UPDATE SET
                    width = excluded.width,
                    height = excluded.height,
                    duration_ms = excluded.duration_ms,
                    captured_at_ms = excluded.captured_at_ms,
                    camera_make = excluded.camera_make,
                    camera_model = excluded.camera_model,
                    lens_model = excluded.lens_model,
                    gps_lat = excluded.gps_lat,
                    gps_lon = excluded.gps_lon,
                    orientation = excluded.orientation,
                    date_source = excluded.date_source,
                    updated_size_bytes = excluded.updated_size_bytes,
                    updated_mtime_ms = excluded.updated_mtime_ms",
                params![
                    record.file_id as i64,
                    record.width.map(i64::from),
                    record.height.map(i64::from),
                    record.duration_ms.map(|d| d as i64),
                    record.captured_at_ms,
                    record.camera_make,
                    record.camera_model,
                    record.lens_model,
                    record.gps_lat,
                    record.gps_lon,
                    record.orientation.map(i64::from),
                    date_source,
                    record.updated_size_bytes as i64,
                    record.updated_mtime_ms,
                ],
            )
            .map_err(map_sqlite_err)?;
        Ok(())
    }

    /// Fetch cached media metadata for a single file ID.
    pub fn get_media_metadata(&self, file_id: FileId) -> NexusResult<Option<MediaMetadataRecord>> {
        self.conn
            .query_row(
                "SELECT file_id, width, height, duration_ms, captured_at_ms,
                        camera_make, camera_model, lens_model, gps_lat, gps_lon,
                        orientation, date_source, updated_size_bytes, updated_mtime_ms
                 FROM media_metadata
                 WHERE file_id = ?1",
                params![file_id.0 as i64],
                row_to_media_meta,
            )
            .optional()
            .map_err(map_sqlite_err)
    }

    /// Batch-load all cached `media_metadata` rows in one SQL query for `<50 ms` timeline opens.
    pub fn list_media_metadata_map(&self) -> NexusResult<HashMap<u64, MediaMetadataRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT file_id, width, height, duration_ms, captured_at_ms,
                        camera_make, camera_model, lens_model, gps_lat, gps_lon,
                        orientation, date_source, updated_size_bytes, updated_mtime_ms
                 FROM media_metadata",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map([], row_to_media_meta)
            .map_err(map_sqlite_err)?;
        let mut map = HashMap::new();
        for row in rows {
            let rec = row.map_err(map_sqlite_err)?;
            map.insert(rec.file_id, rec);
        }
        Ok(map)
    }

    /// Return `true` when `file_id` has no cached row or its `(size_bytes, mtime_ms)` changed.
    pub fn needs_media_metadata_refresh(
        &self,
        file_id: FileId,
        size_bytes: u64,
        mtime_ms: i64,
    ) -> NexusResult<bool> {
        let cached: Option<(i64, i64)> = self
            .conn
            .query_row(
                "SELECT updated_size_bytes, updated_mtime_ms
                 FROM media_metadata
                 WHERE file_id = ?1",
                params![file_id.0 as i64],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()
            .map_err(map_sqlite_err)?;
        Ok(cached != Some((size_bytes as i64, mtime_ms)))
    }
}

fn row_to_media_meta(r: &rusqlite::Row<'_>) -> rusqlite::Result<MediaMetadataRecord> {
    let fid: i64 = r.get(0)?;
    let w: Option<i64> = r.get(1)?;
    let h: Option<i64> = r.get(2)?;
    let dur: Option<i64> = r.get(3)?;
    let cap: Option<i64> = r.get(4)?;
    let make: Option<String> = r.get(5)?;
    let model: Option<String> = r.get(6)?;
    let lens: Option<String> = r.get(7)?;
    let lat: Option<f64> = r.get(8)?;
    let lon: Option<f64> = r.get(9)?;
    let orient: Option<i64> = r.get(10)?;
    let source: String = r.get(11)?;
    let sz: i64 = r.get(12)?;
    let mt: i64 = r.get(13)?;
    Ok(MediaMetadataRecord {
        file_id: fid.max(0) as u64,
        width: w.map(|v| v.max(0) as u32),
        height: h.map(|v| v.max(0) as u32),
        duration_ms: dur.map(|v| v.max(0) as u64),
        captured_at_ms: cap,
        camera_make: make,
        camera_model: model,
        lens_model: lens,
        gps_lat: lat,
        gps_lon: lon,
        orientation: orient.map(|v| v.clamp(1, 8) as u16),
        date_source: source,
        updated_size_bytes: sz.max(0) as u64,
        updated_mtime_ms: mt,
    })
}
