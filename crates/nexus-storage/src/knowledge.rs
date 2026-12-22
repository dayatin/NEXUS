//! Canonical SQLite CRUD for `chunks`, `kg_entities`, and `kg_edges` projections.

use crate::{NexusStore, map_sqlite_err};
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult};
use rusqlite::{OptionalExtension, params};
use unicode_normalization::UnicodeNormalization;

/// Canonical extracted chunk record stored in SQLite `chunks`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkRecord {
    /// Primary key (`chunks.id`).
    pub id: i64,
    /// Owning file ID.
    pub file_id: FileId,
    /// Modality (`text`, `ocr`, `transcript`, `image`, `video_scene`).
    pub modality: String,
    /// Serialized `CitationLocator` JSON.
    pub locator_json: String,
    /// Optional untrusted quoted excerpt.
    pub text_excerpt: Option<String>,
    /// Verifiable span hash anchor.
    pub span_hash: Vec<u8>,
    /// File generation when chunk was extracted.
    pub generation: i64,
}

/// Entity node stored in SQLite `kg_entities`.
#[derive(Clone, Debug, PartialEq)]
pub struct KgEntityRecord {
    /// Primary key (`kg_entities.id`).
    pub id: i64,
    /// Entity type (e.g. `person`, `project`, `topic`, `org`).
    pub entity_type: String,
    /// Display canonical name (Unicode preserved).
    pub canonical_name: String,
    /// NFC-normalized lowercase deduplication key.
    pub normalized_key: String,
    /// Extraction confidence in `[0.0, 1.0]`.
    pub confidence: f64,
    /// Optional provenance chunk ID.
    pub source_chunk_id: Option<i64>,
}

/// Directed edge stored in SQLite `kg_edges` with mandatory file provenance.
#[derive(Clone, Debug, PartialEq)]
pub struct KgEdgeRecord {
    /// Primary key (`kg_edges.id`).
    pub id: i64,
    /// Source entity ID.
    pub src_entity_id: i64,
    /// Target entity ID.
    pub dst_entity_id: i64,
    /// Relation verb (e.g. `authored`, `mentions`, `depends_on`).
    pub relation: String,
    /// Extraction confidence in `[0.0, 1.0]`.
    pub confidence: f64,
    /// Mandatory owning file ID backing this edge.
    pub provenance_file_id: FileId,
    /// Optional backing chunk ID.
    pub provenance_chunk_id: Option<i64>,
    /// Creation Unix timestamp in milliseconds.
    pub created_at_ms: i64,
}

/// Input entity definition for [`NexusStore::replace_file_kg_projection`].
#[derive(Clone, Debug)]
pub struct NewKgEntity<'a> {
    /// Entity type.
    pub entity_type: &'a str,
    /// Canonical display name.
    pub canonical_name: &'a str,
    /// Confidence in `[0.0, 1.0]`.
    pub confidence: f64,
    /// Optional provenance chunk ID.
    pub source_chunk_id: Option<i64>,
}

/// Input edge definition referencing entity indices within the same projection call.
#[derive(Clone, Debug)]
pub struct NewKgEdge<'a> {
    /// Source index into the `entities` slice passed to `replace_file_kg_projection`.
    pub src_idx: usize,
    /// Target index into the `entities` slice passed to `replace_file_kg_projection`.
    pub dst_idx: usize,
    /// Relation verb.
    pub relation: &'a str,
    /// Confidence in `[0.0, 1.0]`.
    pub confidence: f64,
    /// Optional provenance chunk ID.
    pub provenance_chunk_id: Option<i64>,
}

/// Input parameters for [`NexusStore::insert_kg_edge`].
#[derive(Clone, Debug)]
pub struct KgEdgeInput<'a> {
    /// Source entity ID.
    pub src_entity_id: i64,
    /// Target entity ID.
    pub dst_entity_id: i64,
    /// Relation verb.
    pub relation: &'a str,
    /// Extraction confidence in `[0.0, 1.0]`.
    pub confidence: f64,
    /// Mandatory owning file ID backing this edge.
    pub provenance_file_id: FileId,
    /// Optional backing chunk ID.
    pub provenance_chunk_id: Option<i64>,
    /// Creation Unix timestamp in milliseconds.
    pub created_at_ms: i64,
}

/// Normalize an entity key via NFC, trim, and lowercase for stable deduplication.
pub fn normalize_entity_key(name: &str) -> String {
    name.trim().nfc().collect::<String>().to_lowercase()
}

fn validate_confidence(conf: f64) -> NexusResult<()> {
    if !conf.is_finite() || !(0.0..=1.0).contains(&conf) {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("confidence must be finite and in [0.0, 1.0], got {conf}"),
            false,
        ));
    }
    Ok(())
}

impl NexusStore {
    /// Insert an extracted chunk row anchored to `file_id`.
    pub fn insert_chunk(
        &self,
        file_id: FileId,
        modality: &str,
        locator_json: &str,
        text_excerpt: Option<&str>,
        span_hash: &[u8],
        generation: i64,
    ) -> NexusResult<i64> {
        self.conn
            .execute(
                "INSERT INTO chunks (file_id, modality, locator_json, text_excerpt, span_hash, generation)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![file_id.0 as i64, modality, locator_json, text_excerpt, span_hash, generation],
            )
            .map_err(map_sqlite_err)?;
        Ok(self.conn.last_insert_rowid())
    }

    /// Fetch a single chunk by ID.
    pub fn get_chunk(&self, chunk_id: i64) -> NexusResult<Option<ChunkRecord>> {
        self.conn
            .query_row(
                "SELECT id, file_id, modality, locator_json, text_excerpt, span_hash, generation
                 FROM chunks WHERE id = ?1",
                params![chunk_id],
                |r| {
                    Ok(ChunkRecord {
                        id: r.get(0)?,
                        file_id: FileId(r.get::<_, i64>(1)? as u64),
                        modality: r.get(2)?,
                        locator_json: r.get(3)?,
                        text_excerpt: r.get(4)?,
                        span_hash: r.get(5)?,
                        generation: r.get(6)?,
                    })
                },
            )
            .optional()
            .map_err(map_sqlite_err)
    }

    /// List all chunks belonging to `file_id` ordered by ID.
    pub fn list_chunks_for_file(&self, file_id: FileId) -> NexusResult<Vec<ChunkRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, file_id, modality, locator_json, text_excerpt, span_hash, generation
                 FROM chunks WHERE file_id = ?1 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![file_id.0 as i64], |r| {
                Ok(ChunkRecord {
                    id: r.get(0)?,
                    file_id: FileId(r.get::<_, i64>(1)? as u64),
                    modality: r.get(2)?,
                    locator_json: r.get(3)?,
                    text_excerpt: r.get(4)?,
                    span_hash: r.get(5)?,
                    generation: r.get(6)?,
                })
            })
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Upsert a knowledge-graph entity keyed by `(entity_type, normalized_key)`.
    pub fn upsert_kg_entity(
        &self,
        entity_type: &str,
        canonical_name: &str,
        confidence: f64,
        source_chunk_id: Option<i64>,
    ) -> NexusResult<i64> {
        let etype = entity_type.trim();
        let cname = canonical_name.trim();
        if etype.is_empty() || cname.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "entity_type and canonical_name must not be empty",
                false,
            ));
        }
        validate_confidence(confidence)?;
        let norm_key = normalize_entity_key(cname);
        let id: i64 = self
            .conn
            .query_row(
                "INSERT INTO kg_entities (entity_type, canonical_name, normalized_key, confidence, source_chunk_id)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(entity_type, normalized_key) DO UPDATE SET
                     confidence = MAX(kg_entities.confidence, excluded.confidence),
                     source_chunk_id = COALESCE(excluded.source_chunk_id, kg_entities.source_chunk_id)
                 RETURNING id",
                params![etype, cname, norm_key, confidence, source_chunk_id],
                |r| r.get(0),
            )
            .map_err(map_sqlite_err)?;
        Ok(id)
    }

    /// List all knowledge-graph entities ordered by confidence descending then ID.
    pub fn list_kg_entities(&self, limit: usize) -> NexusResult<Vec<KgEntityRecord>> {
        let lim = limit.clamp(1, 500) as i64;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, entity_type, canonical_name, normalized_key, confidence, source_chunk_id
                 FROM kg_entities ORDER BY confidence DESC, id ASC LIMIT ?1",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![lim], |r| {
                Ok(KgEntityRecord {
                    id: r.get(0)?,
                    entity_type: r.get(1)?,
                    canonical_name: r.get(2)?,
                    normalized_key: r.get(3)?,
                    confidence: r.get(4)?,
                    source_chunk_id: r.get(5)?,
                })
            })
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Insert a provenance-backed directed edge into `kg_edges`.
    pub fn insert_kg_edge(&self, edge: &KgEdgeInput<'_>) -> NexusResult<i64> {
        let rel = edge.relation.trim();
        if rel.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "edge relation must not be empty",
                false,
            ));
        }
        validate_confidence(edge.confidence)?;
        self.conn
            .execute(
                "INSERT INTO kg_edges
                    (src_entity_id, dst_entity_id, relation, confidence, provenance_file_id, provenance_chunk_id, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    edge.src_entity_id,
                    edge.dst_entity_id,
                    rel,
                    edge.confidence,
                    edge.provenance_file_id.0 as i64,
                    edge.provenance_chunk_id,
                    edge.created_at_ms
                ],
            )
            .map_err(map_sqlite_err)?;
        Ok(self.conn.last_insert_rowid())
    }

    /// List edges touching `entity_id` meeting `min_confidence`.
    pub fn list_kg_edges_for_entity(
        &self,
        entity_id: i64,
        min_confidence: f64,
        limit: usize,
    ) -> NexusResult<Vec<KgEdgeRecord>> {
        validate_confidence(min_confidence)?;
        let lim = limit.clamp(1, 500) as i64;
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, src_entity_id, dst_entity_id, relation, confidence,
                        provenance_file_id, provenance_chunk_id, created_at_ms
                 FROM kg_edges
                 WHERE (src_entity_id = ?1 OR dst_entity_id = ?1) AND confidence >= ?2
                 ORDER BY confidence DESC, id ASC
                 LIMIT ?3",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![entity_id, min_confidence, lim], map_edge_row)
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// List edges backed by `file_id`.
    pub fn list_kg_edges_for_file(&self, file_id: FileId) -> NexusResult<Vec<KgEdgeRecord>> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, src_entity_id, dst_entity_id, relation, confidence,
                        provenance_file_id, provenance_chunk_id, created_at_ms
                 FROM kg_edges
                 WHERE provenance_file_id = ?1
                 ORDER BY id ASC",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![file_id.0 as i64], map_edge_row)
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Find other files sharing high-confidence entities with `file_id`.
    pub fn list_related_files_via_kg(
        &self,
        file_id: FileId,
        min_confidence: f64,
        limit: usize,
    ) -> NexusResult<Vec<(FileId, usize, f64)>> {
        validate_confidence(min_confidence)?;
        let lim = limit.clamp(1, 200) as i64;
        let fid = file_id.0 as i64;
        let mut stmt = self
            .conn
            .prepare(
                "WITH source_entities AS (
                     SELECT src_entity_id AS eid FROM kg_edges WHERE provenance_file_id = ?1 AND confidence >= ?2
                     UNION
                     SELECT dst_entity_id AS eid FROM kg_edges WHERE provenance_file_id = ?1 AND confidence >= ?2
                 ),
                 other_file_entities AS (
                     SELECT provenance_file_id AS other_fid, src_entity_id AS eid, confidence
                     FROM kg_edges
                     WHERE provenance_file_id != ?1 AND confidence >= ?2
                     UNION
                     SELECT provenance_file_id AS other_fid, dst_entity_id AS eid, confidence
                     FROM kg_edges
                     WHERE provenance_file_id != ?1 AND confidence >= ?2
                 )
                 SELECT o.other_fid, COUNT(DISTINCT o.eid) AS shared_count, MAX(o.confidence) AS max_conf
                 FROM other_file_entities o
                 INNER JOIN source_entities s ON s.eid = o.eid
                 GROUP BY o.other_fid
                 ORDER BY shared_count DESC, max_conf DESC, o.other_fid ASC
                 LIMIT ?3",
            )
            .map_err(map_sqlite_err)?;
        let rows = stmt
            .query_map(params![fid, min_confidence, lim], |r| {
                Ok((
                    FileId(r.get::<_, i64>(0)? as u64),
                    r.get::<_, i64>(1)? as usize,
                    r.get::<_, f64>(2)?,
                ))
            })
            .map_err(map_sqlite_err)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(map_sqlite_err)
    }

    /// Delete all graph edges backed by `file_id`, returning count deleted.
    pub fn delete_kg_edges_for_file(&self, file_id: FileId) -> NexusResult<usize> {
        self.conn
            .execute(
                "DELETE FROM kg_edges WHERE provenance_file_id = ?1",
                params![file_id.0 as i64],
            )
            .map_err(map_sqlite_err)
    }

    /// Atomically replace a file's projected knowledge-graph edges inside a SQLite transaction.
    pub fn replace_file_kg_projection(
        &mut self,
        file_id: FileId,
        entities: &[NewKgEntity<'_>],
        edges: &[NewKgEdge<'_>],
        now_ms: i64,
    ) -> NexusResult<Vec<i64>> {
        let tx = self.conn.transaction().map_err(map_sqlite_err)?;
        tx.execute(
            "DELETE FROM kg_edges WHERE provenance_file_id = ?1",
            params![file_id.0 as i64],
        )
        .map_err(map_sqlite_err)?;

        let mut entity_ids = Vec::with_capacity(entities.len());
        for ent in entities {
            let etype = ent.entity_type.trim();
            let cname = ent.canonical_name.trim();
            if etype.is_empty() || cname.is_empty() {
                return Err(NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    "entity_type and canonical_name must not be empty",
                    false,
                ));
            }
            validate_confidence(ent.confidence)?;
            let norm_key = normalize_entity_key(cname);
            let id: i64 = tx
                .query_row(
                    "INSERT INTO kg_entities (entity_type, canonical_name, normalized_key, confidence, source_chunk_id)
                     VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT(entity_type, normalized_key) DO UPDATE SET
                         confidence = MAX(kg_entities.confidence, excluded.confidence),
                         source_chunk_id = COALESCE(excluded.source_chunk_id, kg_entities.source_chunk_id)
                     RETURNING id",
                    params![etype, cname, norm_key, ent.confidence, ent.source_chunk_id],
                    |r| r.get(0),
                )
                .map_err(map_sqlite_err)?;
            entity_ids.push(id);
        }

        for edge in edges {
            let &src_id = entity_ids.get(edge.src_idx).ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    "edge src_idx out of bounds",
                    false,
                )
            })?;
            let &dst_id = entity_ids.get(edge.dst_idx).ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    "edge dst_idx out of bounds",
                    false,
                )
            })?;
            let rel = edge.relation.trim();
            if rel.is_empty() {
                return Err(NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    "edge relation must not be empty",
                    false,
                ));
            }
            validate_confidence(edge.confidence)?;
            tx.execute(
                "INSERT INTO kg_edges
                    (src_entity_id, dst_entity_id, relation, confidence, provenance_file_id, provenance_chunk_id, created_at_ms)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    src_id,
                    dst_id,
                    rel,
                    edge.confidence,
                    file_id.0 as i64,
                    edge.provenance_chunk_id,
                    now_ms
                ],
            )
            .map_err(map_sqlite_err)?;
        }

        tx.commit().map_err(map_sqlite_err)?;
        Ok(entity_ids)
    }
}

fn map_edge_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<KgEdgeRecord> {
    Ok(KgEdgeRecord {
        id: r.get(0)?,
        src_entity_id: r.get(1)?,
        dst_entity_id: r.get(2)?,
        relation: r.get(3)?,
        confidence: r.get(4)?,
        provenance_file_id: FileId(r.get::<_, i64>(5)? as u64),
        provenance_chunk_id: r.get(6)?,
        created_at_ms: r.get(7)?,
    })
}
