//! Explainable, deterministic cross-document recommendations combining KG entities, tags, and format.

use crate::KnowledgeGraph;
use nexus_kernel::{FileId, NexusResult};
use nexus_storage::NexusStore;
use nexus_storage::collections::BrowseFilter;
use std::collections::HashMap;

/// Explainable provenance reason contributing to a [`FileRecommendation`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RecommendationReason {
    /// Shares high-confidence entities in the relational knowledge graph.
    SharedEntities {
        /// Number of distinct shared entities.
        count: usize,
    },
    /// Shares an explicit tag attached to the source file.
    SharedTag {
        /// Shared tag name.
        tag: String,
    },
    /// Shares the same lowercase file extension/format family.
    SameFormat {
        /// Shared file extension.
        ext: String,
    },
}

/// Ranked recommendation pointing to another indexed file with transparent scoring reasons.
#[derive(Clone, Debug, PartialEq)]
pub struct FileRecommendation {
    /// Recommended canonical file ID (never equal to source file).
    pub file_id: FileId,
    /// Deterministic combined score (higher = stronger link).
    pub score: f64,
    /// Explicit reasons backing this recommendation.
    pub reasons: Vec<RecommendationReason>,
}

/// Recommend related files for `file_id` by fusing KG entity overlap, shared tags, and format affinity.
pub fn recommend_related_files(
    store: &NexusStore,
    file_id: FileId,
    min_kg_confidence: f64,
    limit: usize,
) -> NexusResult<Vec<FileRecommendation>> {
    let lim = limit.clamp(1, 100);
    let mut scores: HashMap<FileId, (f64, Vec<RecommendationReason>)> = HashMap::new();

    // 1. High-confidence knowledge-graph entity links (strongest signal).
    for link in KnowledgeGraph::related_files(store, file_id, min_kg_confidence, lim * 2)? {
        if link.file_id == file_id {
            continue;
        }
        let weight = (link.shared_entity_count as f64) * (1.0 + link.max_confidence);
        let entry = scores
            .entry(link.file_id)
            .or_insert_with(|| (0.0, Vec::new()));
        entry.0 += weight;
        entry.1.push(RecommendationReason::SharedEntities {
            count: link.shared_entity_count,
        });
    }

    // 2. Shared tags attached to the source file.
    for tag in store.list_tags_for_file(file_id)? {
        let tagged = store.browse_files(&BrowseFilter {
            tag: Some(tag.clone()),
            limit: lim * 2,
            ..BrowseFilter::default()
        })?;
        for f in tagged {
            if f.id == file_id {
                continue;
            }
            let entry = scores.entry(f.id).or_insert_with(|| (0.0, Vec::new()));
            entry.0 += 1.0;
            entry
                .1
                .push(RecommendationReason::SharedTag { tag: tag.clone() });
        }
    }

    // 3. Same format/extension affinity (light tie-breaker signal).
    if let Some(src) = store.get_file(file_id)?
        && !src.ext.is_empty()
    {
        let same_ext = store.browse_files(&BrowseFilter {
            ext: Some(src.ext.clone()),
            limit: lim * 2,
            ..BrowseFilter::default()
        })?;
        for f in same_ext {
            if f.id == file_id {
                continue;
            }
            let entry = scores.entry(f.id).or_insert_with(|| (0.0, Vec::new()));
            entry.0 += 0.25;
            entry.1.push(RecommendationReason::SameFormat {
                ext: src.ext.clone(),
            });
        }
    }

    let mut out: Vec<FileRecommendation> = scores
        .into_iter()
        .map(|(file_id, (score, reasons))| FileRecommendation {
            file_id,
            score,
            reasons,
        })
        .collect();
    out.sort_by(|a, b| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.file_id.0.cmp(&b.file_id.0))
    });
    out.truncate(lim);
    Ok(out)
}
