//! Deterministic, zero-hallucination metadata projection into the relational knowledge graph (`S5-P5.3-01`).
//!
//! Projects factual canonical SQLite metadata (file, lowercase extension, parent folder, and
//! attached tags) into `kg_entities` / `kg_edges` with explicit confidence scores — never
//! fabricating LLM-guessed relationships.

use crate::KnowledgeGraph;
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult};
use nexus_storage::NexusStore;
use nexus_storage::knowledge::{NewKgEdge, NewKgEntity};

/// Atomically rebuild factual metadata entities and edges for `file_id`, returning edge count.
pub fn ingest_file_metadata_projection(
    store: &mut NexusStore,
    file_id: FileId,
    now_ms: i64,
) -> NexusResult<usize> {
    let file = store.get_file(file_id)?.ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::NotFound,
            format!("file not found for KG ingestion: {}", file_id.0),
            false,
        )
    })?;
    let tags = store.list_tags_for_file(file_id)?;

    let mut owned: Vec<(&'static str, String, f64)> = Vec::new();
    let mut edge_specs: Vec<(usize, &'static str, f64)> = Vec::new();

    owned.push((
        "file",
        format!("{}::{}", file.root_id.0, file.rel_path),
        1.0,
    ));

    if !file.ext.is_empty() {
        let idx = owned.len();
        owned.push(("format", file.ext.to_ascii_lowercase(), 1.0));
        edge_specs.push((idx, "has_format", 1.0));
    }

    if let Some((parent, _)) = file.rel_path.rsplit_once('/')
        && !parent.is_empty()
    {
        let idx = owned.len();
        owned.push(("folder", format!("{}::{parent}", file.root_id.0), 0.95));
        edge_specs.push((idx, "in_folder", 0.95));
    }

    for tag in tags {
        let idx = owned.len();
        owned.push(("tag", tag, 0.95));
        edge_specs.push((idx, "tagged_with", 0.95));
    }

    let entities: Vec<NewKgEntity<'_>> = owned
        .iter()
        .map(|(ty, name, conf)| NewKgEntity {
            entity_type: ty,
            canonical_name: name.as_str(),
            confidence: *conf,
            source_chunk_id: None,
        })
        .collect();
    let edges: Vec<NewKgEdge<'_>> = edge_specs
        .iter()
        .map(|&(dst_idx, relation, confidence)| NewKgEdge {
            src_idx: 0,
            dst_idx,
            relation,
            confidence,
            provenance_chunk_id: None,
        })
        .collect();

    let edge_count = edges.len();
    KnowledgeGraph::rebuild_file_projection(store, file_id, &entities, &edges, now_ms)?;
    Ok(edge_count)
}
