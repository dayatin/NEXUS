//! Isolated multi-shard `NXV1` vector store with calibrated `min_score` cutoffs
//! and `timestamp_ms` payload sidecars (`Subphase 6.2.1`).
//!
//! Shards stored under `%LOCALAPPDATA%\NEXUS\vectors\` (or `NEXUS_VECTORS_DIR`):
//! 1. `text_semantic.nxv1` (document chunks, OCR, transcripts, code — `384`/`768`-dim)
//! 2. `visual_semantic.nxv1` (images + video keyframes w/ `timestamp_ms` — `768`-dim SigLIP)
//! 3. `audio_event.nxv1` (non-speech audio clips w/ `timestamp_ms` — `512`-dim CLAP)

use crate::index::{
    ChunkModality, QuantizedVectorStore, VectorHit, VectorIndex, VectorRecord, VectorSearchFilter,
};
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// Logical shard identifier isolating modalities and embedding dimensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VectorShardKind {
    /// Document text, OCR, transcripts, and UTF-8 code embeddings (`384`/`768`-dim).
    TextSemantic,
    /// Image and video keyframe embeddings (`768`-dim SigLIP).
    VisualSemantic,
    /// Optional non-speech audio event embeddings (`512`-dim CLAP).
    AudioEvent,
}

impl VectorShardKind {
    /// All 3 canonical shards in display order.
    pub const ALL: [Self; 3] = [Self::TextSemantic, Self::VisualSemantic, Self::AudioEvent];

    /// Canonical shard filename under the vectors directory.
    pub const fn filename(self) -> &'static str {
        match self {
            Self::TextSemantic => "text_semantic.nxv1",
            Self::VisualSemantic => "visual_semantic.nxv1",
            Self::AudioEvent => "audio_event.nxv1",
        }
    }

    /// Companion timestamp sidecar filename preserving full `NXV1` backwards compatibility.
    pub const fn sidecar_filename(self) -> &'static str {
        match self {
            Self::TextSemantic => "text_semantic.ts",
            Self::VisualSemantic => "visual_semantic.ts",
            Self::AudioEvent => "audio_event.ts",
        }
    }

    /// Default embedding dimensionality for this shard.
    pub const fn default_dim(self) -> usize {
        match self {
            Self::TextSemantic => 384,
            Self::VisualSemantic => 768,
            Self::AudioEvent => 512,
        }
    }

    /// Default local model pack identifier backing this shard.
    pub const fn default_model_id(self) -> &'static str {
        match self {
            Self::TextSemantic => "bge-small-en-v1.5-int8",
            Self::VisualSemantic => "siglip-base-patch16-224-int8",
            Self::AudioEvent => "clap-htsat-unfused-int8",
        }
    }

    /// Calibrated default minimum cosine similarity cutoff rejecting low-confidence noise.
    ///
    /// `VisualSemantic` (`0.025`) is empirically calibrated against live
    /// `Xenova/siglip-base-patch16-224` INT8 ONNX (`Subphase 18.4`): true positives scored
    /// `+0.036`–`+0.097` while non-matching/absent queries scored `<= +0.004`.
    pub const fn default_min_score(self) -> f32 {
        match self {
            Self::TextSemantic => 0.28,
            Self::VisualSemantic => 0.025,
            Self::AudioEvent => 0.24,
        }
    }
}

/// Vector hit enriched with optional media `timestamp_ms` payload (video keyframe / audio event).
#[derive(Clone, Debug, PartialEq)]
pub struct ShardVectorHit {
    /// Owning shard kind.
    pub shard: VectorShardKind,
    /// Canonical chunk/keyframe ID.
    pub chunk_id: u64,
    /// Canonical file ID.
    pub file_id: FileId,
    /// Owning storage root ID.
    pub root_id: RootId,
    /// Source modality tag.
    pub modality: ChunkModality,
    /// Cosine similarity score (guaranteed `>=` active shard `min_score`).
    pub score: f32,
    /// Optional media timestamp in milliseconds for direct player seek.
    pub timestamp_ms: Option<u64>,
}

/// Summary statistics for all 3 `NXV1` vector shards.
#[derive(Clone, Debug, PartialEq)]
pub struct MultiShardStats {
    /// Resolved vector directory path.
    pub vectors_dir: PathBuf,
    /// Live vector count in `text_semantic.nxv1`.
    pub text_vectors: usize,
    /// Live vector count in `visual_semantic.nxv1`.
    pub visual_vectors: usize,
    /// Live vector count in `audio_event.nxv1`.
    pub audio_vectors: usize,
    /// Active text similarity cutoff.
    pub text_min_score: f32,
    /// Active visual similarity cutoff.
    pub visual_min_score: f32,
    /// Active audio similarity cutoff.
    pub audio_min_score: f32,
}

/// Resolve the default `%LOCALAPPDATA%\NEXUS\vectors` directory (respects `NEXUS_VECTORS_DIR`).
pub fn resolve_default_vectors_dir() -> PathBuf {
    if let Some(override_dir) = std::env::var_os("NEXUS_VECTORS_DIR")
        && !override_dir.is_empty()
    {
        return PathBuf::from(override_dir);
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA")
        && !local.is_empty()
    {
        return PathBuf::from(local).join("NEXUS").join("vectors");
    }
    std::env::temp_dir().join("nexus-vectors")
}

/// Isolated 3-shard `NXV1` vector store with per-shard calibrated `min_score` thresholds.
#[derive(Clone, Debug)]
pub struct MultiShardVectorStore {
    dir: PathBuf,
    shards: HashMap<VectorShardKind, QuantizedVectorStore>,
    timestamps: HashMap<(VectorShardKind, u64), u64>,
    min_scores: HashMap<VectorShardKind, f32>,
}

impl MultiShardVectorStore {
    /// Create an empty multi-shard store pointing at `dir` (does not create files until saved).
    pub fn new(dir: impl Into<PathBuf>) -> NexusResult<Self> {
        let dir = dir.into();
        let mut shards = HashMap::new();
        let mut min_scores = HashMap::new();
        for kind in VectorShardKind::ALL {
            shards.insert(
                kind,
                QuantizedVectorStore::new(kind.default_model_id(), kind.default_dim())?,
            );
            min_scores.insert(kind, kind.default_min_score());
        }
        Ok(Self {
            dir,
            shards,
            timestamps: HashMap::new(),
            min_scores,
        })
    }

    /// Open existing `.nxv1` shards from `dir` when present, initializing missing shards empty.
    pub fn open_dir(dir: impl Into<PathBuf>) -> NexusResult<Self> {
        let mut store = Self::new(dir)?;
        for kind in VectorShardKind::ALL {
            let shard_path = store.dir.join(kind.filename());
            if shard_path.is_file() {
                let loaded = QuantizedVectorStore::load_from_path(&shard_path)?;
                store.shards.insert(kind, loaded);
            }
            let ts_path = store.dir.join(kind.sidecar_filename());
            if ts_path.is_file() {
                let raw = fs::read_to_string(&ts_path)
                    .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
                for line in raw.lines() {
                    if let Some((cid_s, ts_s)) = line.split_once('\t')
                        && let (Ok(cid), Ok(ts)) = (cid_s.parse::<u64>(), ts_s.parse::<u64>())
                    {
                        store.timestamps.insert((kind, cid), ts);
                    }
                }
            }
        }
        Ok(store)
    }

    /// Persist all non-empty shards and timestamp sidecars to `dir`.
    pub fn save_all(&self) -> NexusResult<()> {
        fs::create_dir_all(&self.dir)
            .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
        for kind in VectorShardKind::ALL {
            if let Some(shard) = self.shards.get(&kind) {
                shard.save_to_path(self.dir.join(kind.filename()))?;
            }
            let mut lines = Vec::new();
            for (&(k, cid), &ts) in &self.timestamps {
                if k == kind {
                    lines.push(format!("{cid}\t{ts}"));
                }
            }
            lines.sort();
            let ts_path = self.dir.join(kind.sidecar_filename());
            if lines.is_empty() {
                let _ = fs::remove_file(&ts_path);
            } else {
                fs::write(&ts_path, lines.join("\n"))
                    .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
            }
        }
        Ok(())
    }

    /// Directory backing this multi-shard store.
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Override the calibrated `min_score` cosine cutoff for a specific shard.
    pub fn set_min_score(&mut self, kind: VectorShardKind, min_score: f32) -> NexusResult<()> {
        if !min_score.is_finite() || !(0.0..=1.0).contains(&min_score) {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("min_score must be finite in [0.0, 1.0], got {min_score}"),
                false,
            ));
        }
        self.min_scores.insert(kind, min_score);
        Ok(())
    }

    /// Active minimum cosine similarity threshold for `kind`.
    pub fn min_score(&self, kind: VectorShardKind) -> f32 {
        self.min_scores
            .get(&kind)
            .copied()
            .unwrap_or_else(|| kind.default_min_score())
    }

    /// Insert or replace a vector in `kind`, optionally anchoring it to `timestamp_ms`.
    ///
    /// Automatically reinitializes an empty shard if a matching text pack uses `768`-dim instead of `384`-dim.
    pub fn upsert(
        &mut self,
        kind: VectorShardKind,
        model_id: &str,
        record: VectorRecord<'_>,
        timestamp_ms: Option<u64>,
    ) -> NexusResult<()> {
        let dim = record.embedding.len();
        let needs_reinit = self
            .shards
            .get(&kind)
            .is_some_and(|s| s.live_count() == 0 && s.dim() != dim);
        if needs_reinit {
            if kind == VectorShardKind::TextSemantic && !matches!(dim, 384 | 768) {
                return Err(NexusError::new(
                    NexusErrorCode::InvalidArgument,
                    format!("text_semantic shard supports 384 or 768 dim, got {dim}"),
                    false,
                ));
            }
            self.shards
                .insert(kind, QuantizedVectorStore::new(model_id, dim)?);
        }
        let shard = self.shards.get_mut(&kind).ok_or_else(|| {
            NexusError::new(NexusErrorCode::Internal, "missing vector shard", false)
        })?;
        shard.upsert(record)?;
        if let Some(ts) = timestamp_ms {
            self.timestamps.insert((kind, record.chunk_id), ts);
        } else {
            self.timestamps.remove(&(kind, record.chunk_id));
        }
        Ok(())
    }

    /// Remove all vectors (and companion timestamp sidecar entries) belonging to `file_id`.
    pub fn delete_file(&mut self, file_id: FileId) -> usize {
        let mut removed = 0usize;
        for kind in VectorShardKind::ALL {
            if let Some(shard) = self.shards.get_mut(&kind) {
                let n = shard.delete_file(file_id);
                removed += n;
            }
        }
        if removed > 0 {
            // Prune orphaned timestamp entries no longer backed by a live chunk slot.
            let mut live_keys = std::collections::HashSet::new();
            for kind in VectorShardKind::ALL {
                if let Some(shard) = self.shards.get(&kind) {
                    for cid in shard.live_chunk_ids() {
                        live_keys.insert((kind, cid));
                    }
                }
            }
            self.timestamps.retain(|k, _| live_keys.contains(k));
        }
        removed
    }

    /// Query a single shard and discard every hit below its calibrated `min_score` threshold.
    pub fn search_shard(
        &self,
        kind: VectorShardKind,
        query: &[f32],
        filter: &VectorSearchFilter,
        min_score_override: Option<f32>,
    ) -> NexusResult<Vec<ShardVectorHit>> {
        let Some(shard) = self.shards.get(&kind) else {
            return Ok(Vec::new());
        };
        if shard.live_count() == 0 {
            return Ok(Vec::new());
        }
        let threshold = min_score_override.unwrap_or_else(|| self.min_score(kind));
        let hits: Vec<VectorHit> = shard.search(query, filter)?;
        Ok(hits
            .into_iter()
            .filter(|h| h.score >= threshold)
            .map(|h| ShardVectorHit {
                shard: kind,
                chunk_id: h.chunk_id,
                file_id: h.file_id,
                root_id: h.root_id,
                modality: h.modality,
                score: h.score,
                timestamp_ms: self.timestamps.get(&(kind, h.chunk_id)).copied(),
            })
            .collect())
    }

    /// Return `true` if `file_id` already has at least one live vector in `kind`.
    pub fn has_file_in_shard(&self, kind: VectorShardKind, file_id: FileId) -> bool {
        self.shards.get(&kind).is_some_and(|s| s.has_file(file_id))
    }

    /// Snapshot live vector counts and calibrated thresholds across all 3 shards.
    pub fn stats(&self) -> MultiShardStats {
        let live = |k: VectorShardKind| self.shards.get(&k).map_or(0, VectorIndex::live_count);
        MultiShardStats {
            vectors_dir: self.dir.clone(),
            text_vectors: live(VectorShardKind::TextSemantic),
            visual_vectors: live(VectorShardKind::VisualSemantic),
            audio_vectors: live(VectorShardKind::AudioEvent),
            text_min_score: self.min_score(VectorShardKind::TextSemantic),
            visual_min_score: self.min_score(VectorShardKind::VisualSemantic),
            audio_min_score: self.min_score(VectorShardKind::AudioEvent),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("nexus_multishard_{tag}_{nanos}"))
    }

    #[test]
    fn multishard_persists_isolated_shards_timestamps_and_enforces_min_score() {
        let dir = temp_dir("persist");
        let mut store = MultiShardVectorStore::new(&dir).unwrap();
        let root = RootId("r1".to_owned());

        let mut text_vec = vec![0.0f32; 384];
        text_vec[0] = 1.0;
        let mut visual_vec = vec![0.0f32; 768];
        visual_vec[1] = 1.0;
        let mut audio_vec = vec![0.0f32; 512];
        audio_vec[2] = 1.0;

        store
            .upsert(
                VectorShardKind::TextSemantic,
                "bge-small-en-v1.5-int8",
                VectorRecord {
                    chunk_id: 1,
                    file_id: FileId(10),
                    root_id: &root,
                    modality: ChunkModality::Text,
                    embedding: &text_vec,
                },
                None,
            )
            .unwrap();
        store
            .upsert(
                VectorShardKind::VisualSemantic,
                "siglip-base-patch16-224-int8",
                VectorRecord {
                    chunk_id: 2,
                    file_id: FileId(20),
                    root_id: &root,
                    modality: ChunkModality::VideoScene,
                    embedding: &visual_vec,
                },
                Some(45_000),
            )
            .unwrap();
        store
            .upsert(
                VectorShardKind::AudioEvent,
                "clap-htsat-unfused-int8",
                VectorRecord {
                    chunk_id: 3,
                    file_id: FileId(30),
                    root_id: &root,
                    modality: ChunkModality::AudioEvent,
                    embedding: &audio_vec,
                },
                Some(12_500),
            )
            .unwrap();

        store.save_all().unwrap();
        assert!(dir.join("text_semantic.nxv1").is_file());
        assert!(dir.join("visual_semantic.nxv1").is_file());
        assert!(dir.join("audio_event.nxv1").is_file());

        let reopened = MultiShardVectorStore::open_dir(&dir).unwrap();
        let filter = VectorSearchFilter {
            limit: 10,
            ..Default::default()
        };

        // Matching visual keyframe returns exact timestamp_ms payload.
        let v_hits = reopened
            .search_shard(VectorShardKind::VisualSemantic, &visual_vec, &filter, None)
            .unwrap();
        assert_eq!(v_hits.len(), 1);
        assert_eq!(v_hits[0].file_id, FileId(20));
        assert_eq!(v_hits[0].timestamp_ms, Some(45_000));

        // Orthogonal noise vector fails calibrated min_score threshold and returns [].
        let mut noise = vec![0.0f32; 768];
        noise[500] = 1.0;
        let empty = reopened
            .search_shard(VectorShardKind::VisualSemantic, &noise, &filter, None)
            .unwrap();
        assert!(empty.is_empty());

        // Matching audio event returns exact timestamp_ms payload.
        let a_hits = reopened
            .search_shard(VectorShardKind::AudioEvent, &audio_vec, &filter, None)
            .unwrap();
        assert_eq!(a_hits.len(), 1);
        assert_eq!(a_hits[0].timestamp_ms, Some(12_500));

        // Deleting a file removes vectors AND prunes orphaned timestamp sidecar entries.
        let mut mutable = MultiShardVectorStore::open_dir(&dir).unwrap();
        assert_eq!(mutable.delete_file(FileId(20)), 1);
        assert!(
            !mutable
                .timestamps
                .contains_key(&(VectorShardKind::VisualSemantic, 2))
        );
        assert!(
            mutable
                .timestamps
                .contains_key(&(VectorShardKind::AudioEvent, 3))
        );
        mutable.save_all().unwrap();
        let after_del = MultiShardVectorStore::open_dir(&dir).unwrap();
        assert!(
            after_del
                .search_shard(VectorShardKind::VisualSemantic, &visual_vec, &filter, None)
                .unwrap()
                .is_empty()
        );
        assert!(
            !after_del
                .timestamps
                .contains_key(&(VectorShardKind::VisualSemantic, 2))
        );

        let _ = fs::remove_dir_all(&dir);
    }
}
