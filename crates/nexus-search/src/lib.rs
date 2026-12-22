//! NEXUS Layer 3 module `search` — rebuildable Tantivy secondary search engine & outbox consumer.

pub mod schema;

pub use schema::{SearchFields, build_schema};

use nexus_domain::FileRef;
use nexus_kernel::{FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use nexus_storage::NexusStore;
use nexus_storage::collections::BrowseFilter;
use std::ops::Bound;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use tantivy::collector::{Count, TopDocs};
use tantivy::query::{
    AllQuery, BooleanQuery, FuzzyTermQuery, Occur, Query, QueryParser, RangeQuery, TermQuery,
};
use tantivy::schema::{IndexRecordOption, Schema, Value};
use tantivy::{Index, IndexReader, IndexWriter, TantivyDocument, Term};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "search";

/// Architectural DAG layer (3 = search/extractors/semantic).
pub const MODULE_LAYER: u8 = 3;

/// Bounded writer heap (15 MB) keeping idle/indexing RSS modest (`NFR-PERF-04`).
const WRITER_HEAP_BYTES: usize = 15 * 1024 * 1024;

/// Structured search request supporting exact, BM25, fuzzy typo-1, and facet filters.
#[derive(Clone, Debug, Default)]
pub struct SearchQuery {
    /// Free-text query (routed through field analyzer; empty matches all within filters).
    pub text: String,
    /// Optional root filter for strict permission isolation.
    pub root_id: Option<RootId>,
    /// Optional lowercase extension filter.
    pub ext: Option<String>,
    /// Optional exact tag filter.
    pub tag: Option<String>,
    /// Optional minimum file size in bytes.
    pub min_size_bytes: Option<u64>,
    /// Enable Levenshtein edit-distance-1 fuzzy matching on single-term text queries.
    pub fuzzy: bool,
    /// Maximum hits to return (clamped to `[1, 500]`).
    pub limit: usize,
}

/// Ranked search hit referencing canonical SQLite `FileId`.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchHit {
    /// Canonical file ID.
    pub file_id: FileId,
    /// BM25 relevance score.
    pub score: f32,
}

/// Summary returned by [`NexusSearchIndex::sync_outbox_batch`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutboxSyncStats {
    /// Number of upsert operations applied.
    pub upserted: usize,
    /// Number of delete operations applied.
    pub deleted: usize,
    /// Number of outbox rows marked processed in SQLite.
    pub processed: usize,
}

/// Rebuildable Tantivy secondary search index synchronized from canonical SQLite via `search_outbox`.
pub struct NexusSearchIndex {
    index: Index,
    reader: IndexReader,
    schema: Schema,
    fields: SearchFields,
}

impl NexusSearchIndex {
    /// Open or create an on-disk Tantivy index directory.
    pub fn open_in_dir(dir: impl AsRef<Path>) -> NexusResult<Self> {
        let dir_path = dir.as_ref();
        std::fs::create_dir_all(dir_path).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("cannot create search index directory: {e}"),
                false,
            )
        })?;
        let (schema, fields) = build_schema();
        let index = if dir_path.join("meta.json").exists() {
            Index::open_in_dir(dir_path).map_err(map_tantivy_err)?
        } else {
            Index::create_in_dir(dir_path, schema.clone()).map_err(map_tantivy_err)?
        };
        let reader = index.reader().map_err(map_tantivy_err)?;
        Ok(Self {
            index,
            reader,
            schema,
            fields,
        })
    }

    /// Create an isolated in-memory Tantivy index (tests / ephemeral fallback).
    pub fn open_in_ram() -> NexusResult<Self> {
        let (schema, fields) = build_schema();
        let index = Index::create_in_ram(schema.clone());
        let reader = index.reader().map_err(map_tantivy_err)?;
        Ok(Self {
            index,
            reader,
            schema,
            fields,
        })
    }

    /// Return total indexed live document count.
    pub fn doc_count(&self) -> NexusResult<usize> {
        self.reader.reload().map_err(map_tantivy_err)?;
        let searcher = self.reader.searcher();
        searcher.search(&AllQuery, &Count).map_err(map_tantivy_err)
    }

    /// Index or update a single file record (with optional extracted body text).
    pub fn upsert_document(&self, file: &FileRef, body: &str) -> NexusResult<()> {
        let mut writer = self.writer()?;
        self.write_doc(&mut writer, file, body)?;
        writer.commit().map_err(map_tantivy_err)?;
        self.reader.reload().map_err(map_tantivy_err)?;
        Ok(())
    }

    /// Drain up to `batch_limit` pending `search_outbox` entries from canonical SQLite.
    pub fn sync_outbox_batch(
        &self,
        store: &mut NexusStore,
        batch_limit: usize,
    ) -> NexusResult<OutboxSyncStats> {
        let pending = store.pending_outbox(batch_limit.max(1))?;
        if pending.is_empty() {
            return Ok(OutboxSyncStats::default());
        }

        let mut writer = self.writer()?;
        let mut stats = OutboxSyncStats::default();
        let mut seqs = Vec::with_capacity(pending.len());

        for entry in pending {
            seqs.push(entry.seq);
            if entry.op == "delete" {
                writer.delete_term(Term::from_field_u64(self.fields.file_id, entry.file_id.0));
                stats.deleted += 1;
                continue;
            }
            if let Some(mut file) = store.get_file(entry.file_id)? {
                file.tags = store.list_tags_for_file(entry.file_id)?;
                let body = load_body_text(store, file.id)?;
                self.write_doc(&mut writer, &file, &body)?;
                stats.upserted += 1;
            } else {
                writer.delete_term(Term::from_field_u64(self.fields.file_id, entry.file_id.0));
                stats.deleted += 1;
            }
        }

        writer.commit().map_err(map_tantivy_err)?;
        drop(writer);
        self.reader.reload().map_err(map_tantivy_err)?;

        let now_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .ok()
            .and_then(|d| i64::try_from(d.as_millis()).ok())
            .unwrap_or(0);
        let processed = store.mark_outbox_processed(&seqs, now_ms)?;
        stats.processed = processed;
        Ok(stats)
    }

    /// Clear the Tantivy index and deterministically rebuild it from canonical SQLite files.
    pub fn rebuild_from_store(&self, store: &NexusStore) -> NexusResult<usize> {
        let mut writer = self.writer()?;
        writer.delete_all_documents().map_err(map_tantivy_err)?;

        let mut offset = 0usize;
        let mut total = 0usize;
        let page = 500usize;
        loop {
            let batch = store.browse_files(&BrowseFilter {
                limit: page,
                offset,
                ..BrowseFilter::default()
            })?;
            if batch.is_empty() {
                break;
            }
            for f in &batch {
                let body = load_body_text(store, f.id)?;
                self.write_doc(&mut writer, f, &body)?;
                total += 1;
            }
            if batch.len() < page {
                break;
            }
            offset += page;
        }
        writer.commit().map_err(map_tantivy_err)?;
        drop(writer);
        self.reader.reload().map_err(map_tantivy_err)?;
        Ok(total)
    }

    /// Exact untokenized lookup by root-relative path (safe against `_` tokenization pitfall).
    pub fn exact_path_lookup(&self, rel_path: &str) -> NexusResult<Option<FileId>> {
        self.reader.reload().map_err(map_tantivy_err)?;
        let searcher = self.reader.searcher();
        let q = TermQuery::new(
            Term::from_field_text(self.fields.rel_path_exact, rel_path),
            IndexRecordOption::Basic,
        );
        let hits = searcher
            .search(&q, &TopDocs::with_limit(1).order_by_score())
            .map_err(map_tantivy_err)?;
        if let Some((_, addr)) = hits.into_iter().next() {
            let doc: TantivyDocument = searcher.doc(addr).map_err(map_tantivy_err)?;
            return Ok(doc
                .get_first(self.fields.file_id)
                .and_then(|v| v.as_u64())
                .map(FileId));
        }
        Ok(None)
    }

    /// Execute a filtered BM25 or Levenshtein-1 fuzzy search query.
    pub fn search(&self, req: &SearchQuery) -> NexusResult<Vec<SearchHit>> {
        self.reader.reload().map_err(map_tantivy_err)?;
        let searcher = self.reader.searcher();
        let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();

        let trimmed = req.text.trim();
        if !trimmed.is_empty() {
            if req.fuzzy && !trimmed.contains(char::is_whitespace) {
                let term = Term::from_field_text(self.fields.display_name, &trimmed.to_lowercase());
                clauses.push((Occur::Must, Box::new(FuzzyTermQuery::new(term, 1, true))));
            } else {
                let parser = QueryParser::for_index(
                    &self.index,
                    vec![self.fields.display_name, self.fields.body],
                );
                let parsed = parser.parse_query(trimmed).map_err(|e| {
                    NexusError::new(
                        NexusErrorCode::InvalidArgument,
                        format!("invalid search query: {e}"),
                        false,
                    )
                })?;
                clauses.push((Occur::Must, parsed));
            }
        }

        if let Some(root) = &req.root_id {
            clauses.push((
                Occur::Must,
                Box::new(TermQuery::new(
                    Term::from_field_text(self.fields.root_id, &root.0),
                    IndexRecordOption::Basic,
                )),
            ));
        }
        if let Some(ext) = &req.ext {
            clauses.push((
                Occur::Must,
                Box::new(TermQuery::new(
                    Term::from_field_text(self.fields.ext, &ext.to_ascii_lowercase()),
                    IndexRecordOption::Basic,
                )),
            ));
        }
        if let Some(tag) = &req.tag {
            clauses.push((
                Occur::Must,
                Box::new(TermQuery::new(
                    Term::from_field_text(self.fields.tags, tag.trim()),
                    IndexRecordOption::Basic,
                )),
            ));
        }
        if let Some(min_sz) = req.min_size_bytes {
            clauses.push((
                Occur::Must,
                Box::new(RangeQuery::new(
                    Bound::Included(Term::from_field_u64(self.fields.size_bytes, min_sz)),
                    Bound::Unbounded,
                )),
            ));
        }

        let final_query: Box<dyn Query> = if clauses.is_empty() {
            Box::new(AllQuery)
        } else {
            Box::new(BooleanQuery::new(clauses))
        };

        let limit = req.limit.clamp(1, 500);
        let top = searcher
            .search(&*final_query, &TopDocs::with_limit(limit).order_by_score())
            .map_err(map_tantivy_err)?;

        let mut out = Vec::with_capacity(top.len());
        for (score, addr) in top {
            let doc: TantivyDocument = searcher.doc(addr).map_err(map_tantivy_err)?;
            if let Some(id) = doc.get_first(self.fields.file_id).and_then(|v| v.as_u64()) {
                out.push(SearchHit {
                    file_id: FileId(id),
                    score,
                });
            }
        }
        Ok(out)
    }

    /// Expose schema handle for diagnostics.
    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    fn writer(&self) -> NexusResult<IndexWriter> {
        self.index
            .writer_with_num_threads(1, WRITER_HEAP_BYTES)
            .map_err(map_tantivy_err)
    }

    fn write_doc(&self, writer: &mut IndexWriter, file: &FileRef, body: &str) -> NexusResult<()> {
        writer.delete_term(Term::from_field_u64(self.fields.file_id, file.id.0));
        let mut doc = TantivyDocument::new();
        doc.add_u64(self.fields.file_id, file.id.0);
        doc.add_text(self.fields.root_id, &file.root_id.0);
        doc.add_text(self.fields.rel_path_exact, &file.rel_path);
        doc.add_text(self.fields.display_name, &file.display_name);
        doc.add_text(self.fields.ext, &file.ext);
        doc.add_text(self.fields.mime, &file.mime);
        for t in &file.tags {
            doc.add_text(self.fields.tags, t);
        }
        doc.add_u64(self.fields.size_bytes, file.size_bytes);
        doc.add_i64(self.fields.mtime_ms, file.mtime_ms);
        if !body.is_empty() {
            doc.add_text(self.fields.body, body);
        }
        writer.add_document(doc).map_err(map_tantivy_err)?;
        Ok(())
    }
}

fn map_tantivy_err(err: tantivy::TantivyError) -> NexusError {
    NexusError::new(NexusErrorCode::Internal, err.to_string(), false)
}

/// Bounded body cap (1 MiB) keeping Tantivy rebuild/sync RAM modest (`NFR-PERF-04`).
const MAX_INDEXED_BODY_BYTES: usize = 1024 * 1024;

/// Load persisted chunk excerpts from canonical SQLite so outbox sync & rebuilds retain full-text content (`BUG-008`).
fn load_body_text(store: &NexusStore, file_id: FileId) -> NexusResult<String> {
    let chunks = store.list_chunks_for_file(file_id)?;
    if chunks.is_empty() {
        return Ok(String::new());
    }
    let mut out = String::new();
    for chunk in chunks {
        let Some(excerpt) = chunk.text_excerpt else {
            continue;
        };
        if excerpt.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push('\n');
        }
        let remaining = MAX_INDEXED_BODY_BYTES.saturating_sub(out.len());
        if remaining == 0 {
            break;
        }
        if excerpt.len() <= remaining {
            out.push_str(&excerpt);
        } else {
            // Slice cleanly on a UTF-8 char boundary.
            let mut end = remaining;
            while end > 0 && !excerpt.is_char_boundary(end) {
                end -= 1;
            }
            out.push_str(&excerpt[..end]);
            break;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "search");
        assert_eq!(MODULE_LAYER, 3);
    }
}
