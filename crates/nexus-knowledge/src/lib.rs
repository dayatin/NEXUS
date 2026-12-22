//! NEXUS Layer 4 module `knowledge` — relational-projection knowledge graph with provenance.

pub mod ingest;
pub mod recommend;

pub use ingest::ingest_file_metadata_projection;
pub use recommend::{FileRecommendation, RecommendationReason, recommend_related_files};

use nexus_kernel::{FileId, NexusResult};
use nexus_storage::NexusStore;
pub use nexus_storage::knowledge::{
    ChunkRecord, KgEdgeRecord, KgEntityRecord, NewKgEdge, NewKgEntity, normalize_entity_key,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "knowledge";

/// Architectural DAG layer (4 = intelligence/editing/sync/workflows/plugins).
pub const MODULE_LAYER: u8 = 4;

/// Cross-document relation discovered via shared high-confidence entities.
#[derive(Clone, Debug, PartialEq)]
pub struct RelatedFileLink {
    /// Related canonical file ID.
    pub file_id: FileId,
    /// Number of distinct shared entities meeting the confidence floor.
    pub shared_entity_count: usize,
    /// Maximum edge confidence connecting the related file.
    pub max_confidence: f64,
}

/// Stateless relational-projection façade backed by canonical SQLite tables in [`NexusStore`].
pub struct KnowledgeGraph;

impl KnowledgeGraph {
    /// Query 1-hop edges connected to `entity_id` with confidence `>= min_confidence`.
    pub fn neighbors(
        store: &NexusStore,
        entity_id: i64,
        min_confidence: f64,
        limit: usize,
    ) -> NexusResult<Vec<KgEdgeRecord>> {
        store.list_kg_edges_for_entity(entity_id, min_confidence, limit)
    }

    /// Discover other indexed files sharing high-confidence entities with `file_id`.
    pub fn related_files(
        store: &NexusStore,
        file_id: FileId,
        min_confidence: f64,
        limit: usize,
    ) -> NexusResult<Vec<RelatedFileLink>> {
        let rows = store.list_related_files_via_kg(file_id, min_confidence, limit)?;
        Ok(rows
            .into_iter()
            .map(
                |(file_id, shared_entity_count, max_confidence)| RelatedFileLink {
                    file_id,
                    shared_entity_count,
                    max_confidence,
                },
            )
            .collect())
    }

    /// Atomically replace a file's projected entities and edges (prevents stale-edge drift).
    pub fn rebuild_file_projection(
        store: &mut NexusStore,
        file_id: FileId,
        entities: &[NewKgEntity<'_>],
        edges: &[NewKgEdge<'_>],
        now_ms: i64,
    ) -> NexusResult<Vec<i64>> {
        store.replace_file_kg_projection(file_id, entities, edges, now_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "knowledge");
        assert_eq!(MODULE_LAYER, 4);
    }
}
