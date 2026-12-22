//! Reciprocal Rank Fusion (RRF) combining lexical and semantic rankings.

use crate::index::{ChunkModality, VectorHit};
use nexus_kernel::FileId;
use nexus_search::SearchHit;
use std::collections::HashMap;

/// Configuration for [`rrf_fuse`].
#[derive(Clone, Copy, Debug)]
pub struct RrfConfig {
    /// Smoothing constant `k` (standard default `60.0`; must be finite and > 0).
    pub k: f32,
    /// Weight applied to lexical (`nexus-search`) ranks.
    pub lexical_weight: f32,
    /// Weight applied to semantic (`nexus-semantic`) ranks.
    pub semantic_weight: f32,
    /// Maximum fused file hits to return.
    pub limit: usize,
}

impl Default for RrfConfig {
    fn default() -> Self {
        Self {
            k: 60.0,
            lexical_weight: 1.0,
            semantic_weight: 1.0,
            limit: 20,
        }
    }
}

/// Fused hybrid hit deduplicated to one entry per canonical [`FileId`].
#[derive(Clone, Debug, PartialEq)]
pub struct HybridHit {
    /// Canonical file identifier.
    pub file_id: FileId,
    /// Combined Reciprocal Rank Fusion score.
    pub rrf_score: f32,
    /// 1-based rank in lexical results, if present.
    pub lexical_rank: Option<usize>,
    /// 1-based rank among deduplicated semantic files, if present.
    pub semantic_rank: Option<usize>,
    /// Highest-scoring semantic chunk ID for provenance/citations.
    pub best_chunk_id: Option<u64>,
    /// Modality of the highest-scoring semantic chunk.
    pub best_modality: Option<ChunkModality>,
    /// Score of the highest-scoring semantic chunk.
    pub best_semantic_score: Option<f32>,
}

/// Fuse lexical BM25 hits and semantic chunk hits using Reciprocal Rank Fusion.
///
/// Semantic hits are deduplicated per `FileId`, retaining the best-ranked chunk
/// as citation provenance so multi-chunk files do not crowd out distinct files.
pub fn rrf_fuse(lexical: &[SearchHit], semantic: &[VectorHit], cfg: &RrfConfig) -> Vec<HybridHit> {
    let k = if cfg.k.is_finite() && cfg.k > 0.0 {
        cfg.k
    } else {
        60.0
    };
    let lex_w = if cfg.lexical_weight.is_finite() && cfg.lexical_weight > 0.0 {
        cfg.lexical_weight
    } else {
        0.0
    };
    let sem_w = if cfg.semantic_weight.is_finite() && cfg.semantic_weight > 0.0 {
        cfg.semantic_weight
    } else {
        0.0
    };
    let limit = cfg.limit.clamp(1, 500);

    let mut fused: HashMap<FileId, HybridHit> = HashMap::new();

    for (idx, hit) in lexical.iter().enumerate() {
        let rank = idx + 1;
        let entry = fused.entry(hit.file_id).or_insert(HybridHit {
            file_id: hit.file_id,
            rrf_score: 0.0,
            lexical_rank: None,
            semantic_rank: None,
            best_chunk_id: None,
            best_modality: None,
            best_semantic_score: None,
        });
        // Keep the best lexical rank if caller passed duplicate file IDs.
        if entry.lexical_rank.is_none() {
            entry.lexical_rank = Some(rank);
            entry.rrf_score += lex_w / (k + rank as f32);
        }
    }

    let mut sem_rank = 0usize;
    for hit in semantic {
        let entry = fused.entry(hit.file_id).or_insert(HybridHit {
            file_id: hit.file_id,
            rrf_score: 0.0,
            lexical_rank: None,
            semantic_rank: None,
            best_chunk_id: None,
            best_modality: None,
            best_semantic_score: None,
        });
        // Count each file once at its highest-ranked chunk.
        if entry.semantic_rank.is_none() {
            sem_rank += 1;
            entry.semantic_rank = Some(sem_rank);
            entry.best_chunk_id = Some(hit.chunk_id);
            entry.best_modality = Some(hit.modality);
            entry.best_semantic_score = Some(hit.score);
            entry.rrf_score += sem_w / (k + sem_rank as f32);
        }
    }

    let mut out: Vec<HybridHit> = fused.into_values().collect();
    out.sort_by(|a, b| {
        b.rrf_score
            .total_cmp(&a.rrf_score)
            .then_with(|| a.file_id.0.cmp(&b.file_id.0))
    });
    out.truncate(limit);
    out
}
