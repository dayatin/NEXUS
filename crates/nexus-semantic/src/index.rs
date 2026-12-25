//! Permission-aware `i8` scalar-quantized vector store and `NXV1` shard persistence (`ADR-004`).

use crate::quantize::{cosine_f32, dot_and_norm_i8, quantize_symmetric_i8, validate_and_normalize};
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::Write;
use std::path::Path;

/// Magic bytes identifying NEXUS quantized vector shards.
pub const SHARD_MAGIC: &[u8; 4] = b"NXV1";

/// Header checksum algorithm tag for SHA-256 (`sha2` crate reused; zero new deps).
pub const CHECKSUM_ALGO_SHA256: u8 = 1;

/// Tombstone ratio above which [`QuantizedVectorStore::needs_compaction`] returns `true`.
pub const COMPACTION_TOMBSTONE_THRESHOLD: f32 = 0.15;

/// Defensive upper bound on shard dimensions accepted during deserialization.
const MAX_SHARD_DIM: usize = 8192;

/// Defensive upper bound on root entries accepted during deserialization.
const MAX_SHARD_ROOTS: usize = 100_000;

/// Modality tag matching canonical SQLite `chunks.modality` values.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ChunkModality {
    /// Plain/structured document text chunk.
    Text = 0,
    /// OCR-extracted text chunk.
    Ocr = 1,
    /// Audio/video speech transcript chunk.
    Transcript = 2,
    /// Visual image embedding chunk.
    Image = 3,
    /// Video scene keyframe embedding chunk.
    VideoScene = 4,
    /// Non-speech audio event embedding chunk (optional CLAP shard).
    AudioEvent = 5,
}

impl ChunkModality {
    fn from_u8(v: u8) -> NexusResult<Self> {
        match v {
            0 => Ok(Self::Text),
            1 => Ok(Self::Ocr),
            2 => Ok(Self::Transcript),
            3 => Ok(Self::Image),
            4 => Ok(Self::VideoScene),
            5 => Ok(Self::AudioEvent),
            other => Err(NexusError::new(
                NexusErrorCode::CorruptData,
                format!("unknown chunk modality tag: {other}"),
                false,
            )),
        }
    }
}

/// Input record inserted into a [`VectorIndex`].
#[derive(Clone, Copy, Debug)]
pub struct VectorRecord<'a> {
    /// Canonical SQLite `chunks.id`.
    pub chunk_id: u64,
    /// Owning canonical file identifier.
    pub file_id: FileId,
    /// Owning storage root used for exact permission pre-filtering.
    pub root_id: &'a RootId,
    /// Content modality for cross-media retrieval.
    pub modality: ChunkModality,
    /// Raw embedding vector (validated and L2-normalized on insert).
    pub embedding: &'a [f32],
}

/// Strict pre-filter and result cap applied **before** dot-product accumulation.
#[derive(Clone, Debug, Default)]
pub struct VectorSearchFilter {
    /// When `Some`, only vectors belonging to these roots are scored (empty returns 0 hits).
    pub allowed_roots: Option<HashSet<RootId>>,
    /// When `Some`, only vectors matching these modalities are scored.
    pub allowed_modalities: Option<HashSet<ChunkModality>>,
    /// Maximum hits to return (clamped to `[1, 1000]`).
    pub limit: usize,
}

/// Ranked semantic hit referencing canonical chunk and file IDs.
#[derive(Clone, Debug, PartialEq)]
pub struct VectorHit {
    /// Canonical chunk ID.
    pub chunk_id: u64,
    /// Owning file ID.
    pub file_id: FileId,
    /// Owning root ID.
    pub root_id: RootId,
    /// Source modality.
    pub modality: ChunkModality,
    /// Approximate `i8` cosine score (or exact `f32` score after reranking).
    pub score: f32,
}

/// Backend-agnostic vector index trait (`ADR-004`).
pub trait VectorIndex {
    /// Embedding dimensionality served by this index.
    fn dim(&self) -> usize;

    /// Identifier of the embedding model that produced vectors in this index.
    fn model_id(&self) -> &str;

    /// Number of live (non-tombstoned) vectors.
    fn live_count(&self) -> usize;

    /// Number of tombstoned slots awaiting compaction.
    fn tombstone_count(&self) -> usize;

    /// Insert or replace a chunk vector.
    fn upsert(&mut self, record: VectorRecord<'_>) -> NexusResult<()>;

    /// Tombstone a single chunk ID, returning `true` if a live slot was removed.
    fn delete_chunk(&mut self, chunk_id: u64) -> bool;

    /// Tombstone all live chunks belonging to `file_id`, returning count removed.
    fn delete_file(&mut self, file_id: FileId) -> usize;

    /// Physically remove tombstoned slots and unused root table entries.
    fn compact(&mut self);

    /// Execute permission-aware approximate similarity search.
    fn search(&self, query: &[f32], filter: &VectorSearchFilter) -> NexusResult<Vec<VectorHit>>;
}

/// Pure-Rust permission-aware `i8` scalar-quantized flat vector store.
///
/// Stores a per-vector symmetric `f32` scale alongside the shard header scale so
/// incremental inserts retain full `i8` dynamic range across arbitrary dimensions
/// while remaining compact (~1% overhead over packed `i8` vectors).
#[derive(Clone, Debug)]
pub struct QuantizedVectorStore {
    model_id: String,
    dim: usize,
    generation: u64,
    shard_scale: f32,
    root_table: Vec<String>,
    root_lookup: HashMap<String, u32>,
    chunk_index: HashMap<u64, usize>,
    chunk_ids: Vec<u64>,
    file_ids: Vec<u64>,
    root_codes: Vec<u32>,
    modalities: Vec<ChunkModality>,
    tombstones: Vec<bool>,
    scales: Vec<f32>,
    vectors: Vec<i8>,
}

impl QuantizedVectorStore {
    /// Create a new empty quantized vector store for `model_id` and `dim`.
    pub fn new(model_id: impl Into<String>, dim: usize) -> NexusResult<Self> {
        let model_id = model_id.into();
        if model_id.trim().is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "model_id must not be empty",
                false,
            ));
        }
        if dim == 0 || dim > MAX_SHARD_DIM {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("embedding dim must be in 1..={MAX_SHARD_DIM}, got {dim}"),
                false,
            ));
        }
        Ok(Self {
            model_id,
            dim,
            generation: 0,
            shard_scale: 0.0,
            root_table: Vec::new(),
            root_lookup: HashMap::new(),
            chunk_index: HashMap::new(),
            chunk_ids: Vec::new(),
            file_ids: Vec::new(),
            root_codes: Vec::new(),
            modalities: Vec::new(),
            tombstones: Vec::new(),
            scales: Vec::new(),
            vectors: Vec::new(),
        })
    }

    /// Monotonic mutation counter incremented on upserts, deletes, and compactions.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// Ratio of tombstoned slots to total allocated slots (`0.0` when empty).
    pub fn tombstone_ratio(&self) -> f32 {
        if self.chunk_ids.is_empty() {
            return 0.0;
        }
        self.tombstone_count() as f32 / self.chunk_ids.len() as f32
    }

    /// Return `true` when tombstones exceed [`COMPACTION_TOMBSTONE_THRESHOLD`] (15%).
    pub fn needs_compaction(&self) -> bool {
        self.tombstone_ratio() > COMPACTION_TOMBSTONE_THRESHOLD
    }

    /// Total allocated slots (live + tombstoned).
    pub fn total_slots(&self) -> usize {
        self.chunk_ids.len()
    }

    /// Number of distinct root IDs currently interned in the shard.
    pub fn root_table_len(&self) -> usize {
        self.root_table.len()
    }

    /// Snapshot all currently live chunk IDs (used to prune timestamp sidecars on delete).
    pub fn live_chunk_ids(&self) -> Vec<u64> {
        self.chunk_index.keys().copied().collect()
    }

    /// Return `true` when at least one non-tombstoned vector belongs to `file_id`.
    pub fn has_file(&self, file_id: FileId) -> bool {
        let target = file_id.0;
        self.file_ids
            .iter()
            .zip(self.tombstones.iter())
            .any(|(&fid, &dead)| !dead && fid == target)
    }

    /// Search with optional exact `f32` reranking over the top `candidate_limit` quantized hits.
    pub fn search_with_rerank<F>(
        &self,
        query: &[f32],
        filter: &VectorSearchFilter,
        candidate_limit: usize,
        mut fetch_f32: F,
    ) -> NexusResult<Vec<VectorHit>>
    where
        F: FnMut(u64) -> Option<Vec<f32>>,
    {
        let final_limit = filter.limit.clamp(1, 1000);
        let expanded = VectorSearchFilter {
            allowed_roots: filter.allowed_roots.clone(),
            allowed_modalities: filter.allowed_modalities.clone(),
            limit: candidate_limit.max(final_limit).min(1000),
        };
        let norm_query = validate_and_normalize(query, self.dim)?;
        let mut hits = self.search(&norm_query, &expanded)?;
        for hit in &mut hits {
            if let Some(exact) = fetch_f32(hit.chunk_id)
                && exact.len() == self.dim
                && exact.iter().all(|v| v.is_finite())
            {
                hit.score = cosine_f32(&norm_query, &exact);
            }
        }
        hits.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.chunk_id.cmp(&b.chunk_id))
        });
        hits.truncate(final_limit);
        Ok(hits)
    }

    /// Serialize this shard into the checksummed `NXV1` binary format (SHA-256 integrity).
    pub fn save_to_bytes(&self) -> NexusResult<Vec<u8>> {
        let model_bytes = self.model_id.as_bytes();
        let model_len = u16::try_from(model_bytes.len()).map_err(|_| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "model_id exceeds u16 length",
                false,
            )
        })?;
        let dim_u16 = u16::try_from(self.dim).map_err(|_| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "dim exceeds u16 range",
                false,
            )
        })?;
        let count_u64 = self.chunk_ids.len() as u64;
        let root_count = u32::try_from(self.root_table.len()).map_err(|_| {
            NexusError::new(
                NexusErrorCode::ResourceLimit,
                "root table exceeds u32 capacity",
                false,
            )
        })?;

        let mut payload = Vec::with_capacity(
            64 + model_bytes.len()
                + self.chunk_ids.len() * (21 + self.dim)
                + self.root_table.len() * 16,
        );
        payload.extend_from_slice(&dim_u16.to_le_bytes());
        payload.extend_from_slice(&count_u64.to_le_bytes());
        payload.extend_from_slice(&self.shard_scale.to_le_bytes());
        payload.extend_from_slice(&self.generation.to_le_bytes());
        payload.extend_from_slice(&model_len.to_le_bytes());
        payload.extend_from_slice(model_bytes);
        payload.extend_from_slice(&root_count.to_le_bytes());
        for root in &self.root_table {
            let rb = root.as_bytes();
            let rl = u32::try_from(rb.len()).map_err(|_| {
                NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    "root_id exceeds u32 length",
                    false,
                )
            })?;
            payload.extend_from_slice(&rl.to_le_bytes());
            payload.extend_from_slice(rb);
        }
        for &cid in &self.chunk_ids {
            payload.extend_from_slice(&cid.to_le_bytes());
        }
        for &fid in &self.file_ids {
            payload.extend_from_slice(&fid.to_le_bytes());
        }
        for &rc in &self.root_codes {
            payload.extend_from_slice(&rc.to_le_bytes());
        }
        for &m in &self.modalities {
            payload.push(m as u8);
        }
        let bitset_len = self.tombstones.len().div_ceil(8);
        let mut bitset = vec![0u8; bitset_len];
        for (i, &dead) in self.tombstones.iter().enumerate() {
            if dead {
                bitset[i / 8] |= 1 << (i % 8);
            }
        }
        payload.extend_from_slice(&bitset);
        for &sc in &self.scales {
            payload.extend_from_slice(&sc.to_le_bytes());
        }
        for &v in &self.vectors {
            payload.push(v as u8);
        }

        let digest = Sha256::digest(&payload);
        let mut out = Vec::with_capacity(4 + 1 + 32 + payload.len());
        out.extend_from_slice(SHARD_MAGIC);
        out.push(CHECKSUM_ALGO_SHA256);
        out.extend_from_slice(&digest);
        out.extend_from_slice(&payload);
        Ok(out)
    }

    /// Deserialize and SHA-256-verify an `NXV1` shard from bytes.
    pub fn load_from_bytes(bytes: &[u8]) -> NexusResult<Self> {
        const PREFIX_LEN: usize = 4 + 1 + 32;
        if bytes.len() < PREFIX_LEN {
            return Err(corrupt("NXV1 shard truncated before header"));
        }
        if &bytes[..4] != SHARD_MAGIC {
            return Err(corrupt("invalid NXV1 shard magic"));
        }
        if bytes[4] != CHECKSUM_ALGO_SHA256 {
            return Err(corrupt(format!(
                "unsupported NXV1 checksum algo tag: {}",
                bytes[4]
            )));
        }
        let expected_hash = &bytes[5..PREFIX_LEN];
        let payload = &bytes[PREFIX_LEN..];
        let actual_hash = Sha256::digest(payload);
        if actual_hash.as_slice() != expected_hash {
            return Err(corrupt("NXV1 shard checksum mismatch"));
        }

        let mut cur = Cursor::new(payload);
        let dim = cur.read_u16()? as usize;
        if dim == 0 || dim > MAX_SHARD_DIM {
            return Err(corrupt(format!("invalid NXV1 dim: {dim}")));
        }
        let count_u64 = cur.read_u64()?;
        let count =
            usize::try_from(count_u64).map_err(|_| corrupt("NXV1 count overflows usize"))?;
        let shard_scale = cur.read_f32()?;
        if !shard_scale.is_finite() || shard_scale < 0.0 {
            return Err(corrupt("invalid NXV1 shard scale"));
        }
        let generation = cur.read_u64()?;
        let model_len = cur.read_u16()? as usize;
        let model_id = cur.read_utf8(model_len)?;
        if model_id.trim().is_empty() {
            return Err(corrupt("NXV1 model_id is empty"));
        }

        let root_count = cur.read_u32()? as usize;
        if root_count > MAX_SHARD_ROOTS {
            return Err(corrupt(format!("NXV1 root table too large: {root_count}")));
        }
        let mut root_table = Vec::with_capacity(root_count);
        let mut root_lookup = HashMap::with_capacity(root_count);
        for idx in 0..root_count {
            let rl = cur.read_u32()? as usize;
            let root = cur.read_utf8(rl)?;
            let code = idx as u32;
            if root_lookup.insert(root.clone(), code).is_some() {
                return Err(corrupt("duplicate root entry in NXV1 shard"));
            }
            root_table.push(root);
        }

        let mut chunk_ids = Vec::with_capacity(count);
        for _ in 0..count {
            chunk_ids.push(cur.read_u64()?);
        }
        let mut file_ids = Vec::with_capacity(count);
        for _ in 0..count {
            file_ids.push(cur.read_u64()?);
        }
        let mut root_codes = Vec::with_capacity(count);
        for _ in 0..count {
            let rc = cur.read_u32()?;
            if (rc as usize) >= root_table.len() {
                return Err(corrupt("NXV1 root code out of bounds"));
            }
            root_codes.push(rc);
        }
        let mut modalities = Vec::with_capacity(count);
        for _ in 0..count {
            modalities.push(ChunkModality::from_u8(cur.read_u8()?)?);
        }
        let bitset_len = count.div_ceil(8);
        let bitset = cur.read_slice(bitset_len)?;
        let mut tombstones = Vec::with_capacity(count);
        for i in 0..count {
            tombstones.push((bitset[i / 8] & (1 << (i % 8))) != 0);
        }
        let mut scales = Vec::with_capacity(count);
        for _ in 0..count {
            let s = cur.read_f32()?;
            if !s.is_finite() || s < 0.0 {
                return Err(corrupt("invalid NXV1 vector scale"));
            }
            scales.push(s);
        }
        let vec_len = count
            .checked_mul(dim)
            .ok_or_else(|| corrupt("NXV1 vector buffer size overflow"))?;
        let raw_vecs = cur.read_slice(vec_len)?;
        let vectors: Vec<i8> = raw_vecs.iter().map(|&b| b as i8).collect();
        if !cur.is_eof() {
            return Err(corrupt("unexpected trailing bytes in NXV1 shard"));
        }

        let mut chunk_index = HashMap::new();
        for (slot, (&cid, &dead)) in chunk_ids.iter().zip(tombstones.iter()).enumerate() {
            if !dead && chunk_index.insert(cid, slot).is_some() {
                return Err(corrupt("duplicate live chunk_id in NXV1 shard"));
            }
        }

        Ok(Self {
            model_id,
            dim,
            generation,
            shard_scale,
            root_table,
            root_lookup,
            chunk_index,
            chunk_ids,
            file_ids,
            root_codes,
            modalities,
            tombstones,
            scales,
            vectors,
        })
    }

    /// Atomically write the shard to `path` via sibling temp file, `sync_all`, and rename.
    pub fn save_to_path(&self, path: impl AsRef<Path>) -> NexusResult<()> {
        let target = path.as_ref();
        let parent = target.parent().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                "shard path has no parent directory",
                false,
            )
        })?;
        fs::create_dir_all(parent).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("cannot create shard directory: {e}"),
                false,
            )
        })?;
        let bytes = self.save_to_bytes()?;
        let file_name = target
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("shard.nxv");
        let tmp = parent.join(format!(".{file_name}.tmp.{}", std::process::id()));
        let write_res = (|| -> std::io::Result<()> {
            let mut f = File::create(&tmp)?;
            f.write_all(&bytes)?;
            f.sync_all()?;
            Ok(())
        })();
        if let Err(e) = write_res {
            let _ = fs::remove_file(&tmp);
            return Err(NexusError::new(
                NexusErrorCode::Internal,
                format!("failed writing shard temp file: {e}"),
                false,
            ));
        }
        fs::rename(&tmp, target).map_err(|e| {
            let _ = fs::remove_file(&tmp);
            NexusError::new(
                NexusErrorCode::Internal,
                format!("failed replacing shard file: {e}"),
                false,
            )
        })
    }

    /// Load and SHA-256-verify an `NXV1` shard from `path`.
    pub fn load_from_path(path: impl AsRef<Path>) -> NexusResult<Self> {
        let bytes = fs::read(path.as_ref()).map_err(|e| {
            let code = if e.kind() == std::io::ErrorKind::NotFound {
                NexusErrorCode::NotFound
            } else if e.kind() == std::io::ErrorKind::PermissionDenied {
                NexusErrorCode::PermissionDenied
            } else {
                NexusErrorCode::Internal
            };
            NexusError::new(code, format!("cannot read shard file: {e}"), false)
        })?;
        Self::load_from_bytes(&bytes)
    }

    fn intern_root(&mut self, root_id: &RootId) -> NexusResult<u32> {
        if let Some(&code) = self.root_lookup.get(&root_id.0) {
            return Ok(code);
        }
        if self.root_table.len() >= MAX_SHARD_ROOTS {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                "root table capacity reached",
                false,
            ));
        }
        let code = self.root_table.len() as u32;
        self.root_table.push(root_id.0.clone());
        self.root_lookup.insert(root_id.0.clone(), code);
        Ok(code)
    }
}

impl VectorIndex for QuantizedVectorStore {
    fn dim(&self) -> usize {
        self.dim
    }

    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn live_count(&self) -> usize {
        self.chunk_index.len()
    }

    fn tombstone_count(&self) -> usize {
        self.chunk_ids.len() - self.chunk_index.len()
    }

    fn upsert(&mut self, record: VectorRecord<'_>) -> NexusResult<()> {
        let unit = validate_and_normalize(record.embedding, self.dim)?;
        let (quant, scale) = quantize_symmetric_i8(&unit);
        let root_code = self.intern_root(record.root_id)?;

        // Tombstone previous live slot for this chunk_id, if present.
        if let Some(old_slot) = self.chunk_index.remove(&record.chunk_id) {
            self.tombstones[old_slot] = true;
        }

        let new_slot = self.chunk_ids.len();
        self.chunk_ids.push(record.chunk_id);
        self.file_ids.push(record.file_id.0);
        self.root_codes.push(root_code);
        self.modalities.push(record.modality);
        self.tombstones.push(false);
        self.scales.push(scale);
        self.vectors.extend_from_slice(&quant);
        self.chunk_index.insert(record.chunk_id, new_slot);
        if scale > self.shard_scale {
            self.shard_scale = scale;
        }
        self.generation += 1;
        Ok(())
    }

    fn delete_chunk(&mut self, chunk_id: u64) -> bool {
        if let Some(slot) = self.chunk_index.remove(&chunk_id) {
            self.tombstones[slot] = true;
            self.generation += 1;
            true
        } else {
            false
        }
    }

    fn delete_file(&mut self, file_id: FileId) -> usize {
        let target = file_id.0;
        let mut removed = 0usize;
        for slot in 0..self.chunk_ids.len() {
            if !self.tombstones[slot] && self.file_ids[slot] == target {
                self.tombstones[slot] = true;
                self.chunk_index.remove(&self.chunk_ids[slot]);
                removed += 1;
            }
        }
        if removed > 0 {
            self.generation += 1;
        }
        removed
    }

    fn compact(&mut self) {
        let live = self.chunk_index.len();
        if live == self.chunk_ids.len() {
            return;
        }
        let mut new_root_table: Vec<String> = Vec::new();
        let mut new_root_lookup: HashMap<String, u32> = HashMap::new();
        let mut new_chunk_index = HashMap::with_capacity(live);
        let mut new_chunk_ids = Vec::with_capacity(live);
        let mut new_file_ids = Vec::with_capacity(live);
        let mut new_root_codes = Vec::with_capacity(live);
        let mut new_modalities = Vec::with_capacity(live);
        let mut new_scales = Vec::with_capacity(live);
        let mut new_vectors = Vec::with_capacity(live * self.dim);
        let mut max_scale = 0.0f32;

        for old_slot in 0..self.chunk_ids.len() {
            if self.tombstones[old_slot] {
                continue;
            }
            let old_root_name = &self.root_table[self.root_codes[old_slot] as usize];
            let new_rc = if let Some(&rc) = new_root_lookup.get(old_root_name) {
                rc
            } else {
                let rc = new_root_table.len() as u32;
                new_root_table.push(old_root_name.clone());
                new_root_lookup.insert(old_root_name.clone(), rc);
                rc
            };
            let new_slot = new_chunk_ids.len();
            let cid = self.chunk_ids[old_slot];
            let sc = self.scales[old_slot];
            if sc > max_scale {
                max_scale = sc;
            }
            new_chunk_ids.push(cid);
            new_file_ids.push(self.file_ids[old_slot]);
            new_root_codes.push(new_rc);
            new_modalities.push(self.modalities[old_slot]);
            new_scales.push(sc);
            let start = old_slot * self.dim;
            new_vectors.extend_from_slice(&self.vectors[start..start + self.dim]);
            new_chunk_index.insert(cid, new_slot);
        }

        self.root_table = new_root_table;
        self.root_lookup = new_root_lookup;
        self.chunk_index = new_chunk_index;
        self.chunk_ids = new_chunk_ids;
        self.file_ids = new_file_ids;
        self.root_codes = new_root_codes;
        self.modalities = new_modalities;
        self.tombstones = vec![false; live];
        self.scales = new_scales;
        self.vectors = new_vectors;
        self.shard_scale = max_scale;
        self.generation += 1;
    }

    fn search(&self, query: &[f32], filter: &VectorSearchFilter) -> NexusResult<Vec<VectorHit>> {
        let unit_q = validate_and_normalize(query, self.dim)?;
        let (q_i8, _q_scale) = quantize_symmetric_i8(&unit_q);
        let q_norm = q_i8.iter().map(|&x| (x as i64) * (x as i64)).sum::<i64>() as f64;
        let q_norm_sqrt = q_norm.sqrt();
        let limit = filter.limit.clamp(1, 1000);

        if self.chunk_index.is_empty() || q_norm_sqrt == 0.0 {
            return Ok(Vec::new());
        }

        // Exact permission pre-filter bitmask built before scanning vectors.
        let allowed_root_mask: Option<Vec<bool>> = match &filter.allowed_roots {
            Some(set) => {
                if set.is_empty() {
                    return Ok(Vec::new());
                }
                let mask: Vec<bool> = self
                    .root_table
                    .iter()
                    .map(|r| set.contains(&RootId(r.clone())))
                    .collect();
                if !mask.iter().any(|&ok| ok) {
                    return Ok(Vec::new());
                }
                Some(mask)
            }
            None => None,
        };

        let mut scored: Vec<(f32, usize)> = Vec::new();
        for slot in 0..self.chunk_ids.len() {
            if self.tombstones[slot] {
                continue;
            }
            if let Some(mask) = &allowed_root_mask
                && !mask[self.root_codes[slot] as usize]
            {
                continue;
            }
            if let Some(mods) = &filter.allowed_modalities
                && !mods.contains(&self.modalities[slot])
            {
                continue;
            }
            let start = slot * self.dim;
            let (dot, cand_norm_sq) =
                dot_and_norm_i8(&q_i8, &self.vectors[start..start + self.dim]);
            let score = if cand_norm_sq > 0 {
                (dot as f64 / (q_norm_sqrt * (cand_norm_sq as f64).sqrt())) as f32
            } else {
                0.0
            };
            scored.push((score, slot));
        }

        scored.sort_by(|a, b| {
            b.0.total_cmp(&a.0)
                .then_with(|| self.chunk_ids[a.1].cmp(&self.chunk_ids[b.1]))
        });
        scored.truncate(limit);

        let hits = scored
            .into_iter()
            .map(|(score, slot)| VectorHit {
                chunk_id: self.chunk_ids[slot],
                file_id: FileId(self.file_ids[slot]),
                root_id: RootId(self.root_table[self.root_codes[slot] as usize].clone()),
                modality: self.modalities[slot],
                score,
            })
            .collect();
        Ok(hits)
    }
}

fn corrupt(msg: impl Into<String>) -> NexusError {
    NexusError::new(NexusErrorCode::CorruptData, msg, false)
}

struct Cursor<'a> {
    buf: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(buf: &'a [u8]) -> Self {
        Self { buf, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos == self.buf.len()
    }

    fn read_slice(&mut self, len: usize) -> NexusResult<&'a [u8]> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or_else(|| corrupt("NXV1 cursor overflow"))?;
        if end > self.buf.len() {
            return Err(corrupt("NXV1 shard unexpectedly truncated"));
        }
        let s = &self.buf[self.pos..end];
        self.pos = end;
        Ok(s)
    }

    fn read_u8(&mut self) -> NexusResult<u8> {
        Ok(self.read_slice(1)?[0])
    }

    fn read_u16(&mut self) -> NexusResult<u16> {
        let s = self.read_slice(2)?;
        Ok(u16::from_le_bytes([s[0], s[1]]))
    }

    fn read_u32(&mut self) -> NexusResult<u32> {
        let s = self.read_slice(4)?;
        Ok(u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn read_u64(&mut self) -> NexusResult<u64> {
        let s = self.read_slice(8)?;
        Ok(u64::from_le_bytes([
            s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7],
        ]))
    }

    fn read_f32(&mut self) -> NexusResult<f32> {
        let s = self.read_slice(4)?;
        Ok(f32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    fn read_utf8(&mut self, len: usize) -> NexusResult<String> {
        let s = self.read_slice(len)?;
        std::str::from_utf8(s)
            .map(str::to_owned)
            .map_err(|_| corrupt("invalid UTF-8 in NXV1 shard"))
    }
}
