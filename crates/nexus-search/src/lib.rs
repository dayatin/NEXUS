//! NEXUS Layer 3 module `search` — rebuildable Tantivy secondary search engine & outbox consumer.

pub mod schema;

pub use schema::{SearchFields, build_schema};

use nexus_domain::FileRef;
use nexus_kernel::{CancelToken, FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use nexus_storage::NexusStore;
use nexus_storage::collections::BrowseFilter;
use std::collections::{BTreeMap, HashSet};
use std::ops::Bound;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};
use tantivy::collector::{Count, DocSetCollector, TopDocs};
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

/// Maximum matching docs scanned when computing facet counts (`BUG-009` memory cap).
const MAX_FACET_SCAN_DOCS: usize = 20_000;

/// Maximum UTF-8 character length for hydrated plain-text search snippets.
const MAX_SNIPPET_CHARS: usize = 200;

/// Structured search request supporting exact, BM25, fuzzy typo-1, pagination, and facet filters.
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
    /// Zero-based offset for deterministic pagination (`BUG-009`).
    pub offset: usize,
}

/// Ranked search hit referencing canonical SQLite `FileId`.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchHit {
    /// Canonical file ID.
    pub file_id: FileId,
    /// BM25 relevance score.
    pub score: f32,
}

/// Count bucket for a single facet value (`ext` or `root_id`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FacetBucket {
    /// Facet value string (e.g. `"md"`, `"r1"`).
    pub value: String,
    /// Number of matching documents with this value (within bounded facet scan cap).
    pub count: usize,
}

/// Facet summary computed across matching documents (`BUG-009`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SearchFacets {
    /// Extension counts ordered by descending count, then ascending value.
    pub by_ext: Vec<FacetBucket>,
    /// Storage root ID counts ordered by descending count, then ascending value.
    pub by_root: Vec<FacetBucket>,
    /// True if matching count exceeded `MAX_FACET_SCAN_DOCS` cap.
    pub truncated: bool,
}

/// Structured search request supporting multi-root, modality, size, and date scopes (`Subphase 2.1.1`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopedSearchQuery {
    /// Free-text query (empty matches all documents inside active scopes).
    pub query: String,
    /// Optional root ID allowlist (empty = all indexed roots).
    pub root_ids: Vec<String>,
    /// Optional modality names (`documents`/`docs`, `images`, `videos`, `audio`).
    pub modalities: Vec<String>,
    /// Optional inclusive minimum file size in bytes.
    pub min_bytes: Option<u64>,
    /// Optional inclusive maximum file size in bytes.
    pub max_bytes: Option<u64>,
    /// Optional inclusive modification cutoff as Unix epoch seconds.
    pub modified_after_epoch: Option<i64>,
    /// Maximum hits to return (clamped to `[1, 500]`).
    pub limit: usize,
    /// Zero-based pagination offset.
    pub offset: usize,
}

/// Expand a modality filter label into canonical lowercase extensions.
pub fn modality_extensions(modality: &str) -> &'static [&'static str] {
    match modality.trim().to_ascii_lowercase().as_str() {
        "doc" | "docs" | "document" | "documents" => &[
            "pdf", "md", "txt", "csv", "tsv", "docx", "odt", "xlsx", "rtf", "epub",
        ],
        "img" | "image" | "images" | "photo" | "photos" => &[
            "png", "jpg", "jpeg", "webp", "gif", "bmp", "svg", "tiff", "heic",
        ],
        "vid" | "video" | "videos" => &["mp4", "mov", "mkv", "webm", "avi", "m4v"],
        "audio" | "music" => &["wav", "mp3", "flac", "ogg", "m4a", "aac", "opus"],
        _ => &[],
    }
}

/// Hydrated search hit with canonical filename, relative path, extension, and plain-text snippet.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchHitRich {
    /// Canonical file ID.
    pub file_id: FileId,
    /// Display filename from canonical SQLite.
    pub display_name: String,
    /// Root-relative path from canonical SQLite.
    pub rel_path: String,
    /// Owning storage root ID.
    pub root_id: RootId,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Canonical file size in bytes.
    pub size_bytes: u64,
    /// Last modification timestamp in Unix ms.
    pub mtime_ms: i64,
    /// Bounded plain-text UTF-8 excerpt centered around the first match (untrusted data).
    pub snippet: Option<String>,
    /// Optional start timestamp (ms) of the first matching transcript chunk (`Subphase 6.2.1`).
    pub matched_timestamp_ms: Option<u64>,
    /// Optional 1-based page number of the first matching PDF/doc chunk (`Subphase 6.2.4`).
    pub matched_page_number: Option<u32>,
    /// Human-readable match reason badge (`Spoken Word`, `OCR Text`, `Semantic Doc`, `Filename`).
    pub match_reason: String,
    /// BM25 relevance score.
    pub score: f32,
}

/// Paginated, faceted, snippet-hydrated search response (`BUG-009`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SearchPage {
    /// Hits for the requested `[offset, offset + limit)` window.
    pub hits: Vec<SearchHitRich>,
    /// Total live documents matching the query across all pages.
    pub total_hits: usize,
    /// Extension & root facet counts computed over matching docs.
    pub facets: SearchFacets,
    /// True when aborted cooperatively via `CancelToken`.
    pub cancelled: bool,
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
    /// True when stopped early due to cooperative cancellation.
    pub cancelled: bool,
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

    /// Bulk-index a slice of `(FileRef, body)` pairs using a single writer & commit (`BUG-009`).
    pub fn bulk_upsert_documents(
        &self,
        docs: &[(&FileRef, &str)],
        cancel: &CancelToken,
    ) -> NexusResult<usize> {
        if docs.is_empty() {
            return Ok(0);
        }
        let mut writer = self.writer()?;
        let mut count = 0usize;
        for (file, body) in docs {
            if cancel.is_cancelled() {
                break;
            }
            self.write_doc(&mut writer, file, body)?;
            count += 1;
        }
        if count > 0 {
            writer.commit().map_err(map_tantivy_err)?;
            drop(writer);
            self.reader.reload().map_err(map_tantivy_err)?;
        }
        Ok(count)
    }

    /// Drain up to `batch_limit` pending `search_outbox` entries from canonical SQLite.
    pub fn sync_outbox_batch(
        &self,
        store: &mut NexusStore,
        batch_limit: usize,
    ) -> NexusResult<OutboxSyncStats> {
        self.sync_outbox_batch_cancellable(store, batch_limit, &CancelToken::new())
    }

    /// Cancellable variant of [`Self::sync_outbox_batch`] coalescing duplicate `file_id`s per batch (`BUG-009`).
    pub fn sync_outbox_batch_cancellable(
        &self,
        store: &mut NexusStore,
        batch_limit: usize,
        cancel: &CancelToken,
    ) -> NexusResult<OutboxSyncStats> {
        let pending = store.pending_outbox(batch_limit.max(1))?;
        if pending.is_empty() {
            return Ok(OutboxSyncStats::default());
        }

        let mut writer = self.writer()?;
        let mut stats = OutboxSyncStats::default();
        let mut seqs = Vec::with_capacity(pending.len());
        let mut latest_by_file: BTreeMap<u64, (FileId, &str)> = BTreeMap::new();

        // Coalesce repeated mutations to the same file_id inside one batch so we write/commit once.
        for entry in &pending {
            if cancel.is_cancelled() {
                stats.cancelled = true;
                break;
            }
            seqs.push(entry.seq);
            latest_by_file.insert(entry.file_id.0, (entry.file_id, entry.op.as_str()));
        }

        if !latest_by_file.is_empty() {
            for (_, (fid, op)) in latest_by_file {
                if cancel.is_cancelled() {
                    stats.cancelled = true;
                    break;
                }
                if op == "delete" {
                    writer.delete_term(Term::from_field_u64(self.fields.file_id, fid.0));
                    stats.deleted += 1;
                    continue;
                }
                if let Some(mut file) = store.get_file(fid)? {
                    file.tags = store.list_tags_for_file(fid)?;
                    let body = load_body_text(store, file.id)?;
                    self.write_doc(&mut writer, &file, &body)?;
                    stats.upserted += 1;
                } else {
                    writer.delete_term(Term::from_field_u64(self.fields.file_id, fid.0));
                    stats.deleted += 1;
                }
            }
        }

        if stats.cancelled {
            return Ok(stats);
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
        self.rebuild_from_store_cancellable(store, &CancelToken::new())
    }

    /// Cancellable variant of [`Self::rebuild_from_store`] (does not commit partial wipe on cancel).
    pub fn rebuild_from_store_cancellable(
        &self,
        store: &NexusStore,
        cancel: &CancelToken,
    ) -> NexusResult<usize> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "search rebuild cancelled",
                false,
            ));
        }
        let mut writer = self.writer()?;
        writer.delete_all_documents().map_err(map_tantivy_err)?;

        let mut offset = 0usize;
        let mut total = 0usize;
        let page = 500usize;
        loop {
            if cancel.is_cancelled() {
                drop(writer);
                return Err(NexusError::new(
                    NexusErrorCode::Cancelled,
                    "search rebuild cancelled before commit",
                    false,
                ));
            }
            let batch = store.browse_files(&BrowseFilter {
                limit: page,
                offset,
                ..BrowseFilter::default()
            })?;
            if batch.is_empty() {
                break;
            }
            for f in &batch {
                if cancel.is_cancelled() {
                    drop(writer);
                    return Err(NexusError::new(
                        NexusErrorCode::Cancelled,
                        "search rebuild cancelled before commit",
                        false,
                    ));
                }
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

    /// Execute a filtered BM25 or Levenshtein-1 fuzzy search query (honors `limit` and `offset`).
    pub fn search(&self, req: &SearchQuery) -> NexusResult<Vec<SearchHit>> {
        self.reader.reload().map_err(map_tantivy_err)?;
        let searcher = self.reader.searcher();
        let final_query = self.build_query(req)?;
        let limit = req.limit.clamp(1, 500);
        let top = searcher
            .search(
                &*final_query,
                &TopDocs::with_limit(limit)
                    .and_offset(req.offset)
                    .order_by_score(),
            )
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

    /// Execute a paginated, faceted, snippet-hydrated, cooperatively cancellable search (`BUG-009`).
    pub fn search_page(
        &self,
        req: &SearchQuery,
        store: &NexusStore,
        cancel: &CancelToken,
    ) -> NexusResult<SearchPage> {
        if cancel.is_cancelled() {
            return Ok(SearchPage {
                cancelled: true,
                ..SearchPage::default()
            });
        }
        let final_query = self.build_query(req)?;
        let query_terms = extract_query_terms(&req.text);
        self.execute_search_page(
            &*final_query,
            &query_terms,
            req.limit,
            req.offset,
            store,
            cancel,
        )
    }

    /// Execute a multi-root, modality, size, and modified-date scoped search (`Subphase 2.1.1`).
    pub fn scoped_search_page(
        &self,
        req: &ScopedSearchQuery,
        store: &NexusStore,
        cancel: &CancelToken,
    ) -> NexusResult<SearchPage> {
        if cancel.is_cancelled() {
            return Ok(SearchPage {
                cancelled: true,
                ..SearchPage::default()
            });
        }
        let final_query = self.build_scoped_query(req)?;
        let query_terms = extract_query_terms(&req.query);
        self.execute_search_page(
            &*final_query,
            &query_terms,
            req.limit,
            req.offset,
            store,
            cancel,
        )
    }

    fn execute_search_page(
        &self,
        final_query: &dyn Query,
        query_terms: &[String],
        req_limit: usize,
        req_offset: usize,
        store: &NexusStore,
        cancel: &CancelToken,
    ) -> NexusResult<SearchPage> {
        self.reader.reload().map_err(map_tantivy_err)?;
        let searcher = self.reader.searcher();
        let limit = req_limit.clamp(1, 500);

        let (total_hits, top) = searcher
            .search(
                final_query,
                &(
                    Count,
                    TopDocs::with_limit(limit)
                        .and_offset(req_offset)
                        .order_by_score(),
                ),
            )
            .map_err(map_tantivy_err)?;

        if cancel.is_cancelled() {
            return Ok(SearchPage {
                total_hits,
                cancelled: true,
                ..SearchPage::default()
            });
        }

        // Compute ext & root_id facet counts across matching docs (bounded by MAX_FACET_SCAN_DOCS).
        let doc_addrs = searcher
            .search(final_query, &DocSetCollector)
            .map_err(map_tantivy_err)?;
        let mut ext_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut root_counts: BTreeMap<String, usize> = BTreeMap::new();
        let mut truncated = false;
        for (scanned, addr) in doc_addrs.into_iter().enumerate() {
            if scanned >= MAX_FACET_SCAN_DOCS {
                truncated = true;
                break;
            }
            if cancel.is_cancelled() {
                return Ok(SearchPage {
                    total_hits,
                    cancelled: true,
                    ..SearchPage::default()
                });
            }
            let seg_reader = searcher.segment_reader(addr.segment_ord);
            let ff = seg_reader.fast_fields();
            if let Ok(Some(col)) = ff.str("ext") {
                for ord in col.ords().values_for_doc(addr.doc_id) {
                    let mut buf = String::new();
                    if col.ord_to_str(ord, &mut buf).is_ok() {
                        *ext_counts.entry(buf).or_insert(0) += 1;
                    }
                }
            }
            if let Ok(Some(col)) = ff.str("root_id") {
                for ord in col.ords().values_for_doc(addr.doc_id) {
                    let mut buf = String::new();
                    if col.ord_to_str(ord, &mut buf).is_ok() {
                        *root_counts.entry(buf).or_insert(0) += 1;
                    }
                }
            }
        }

        let mut hits = Vec::with_capacity(top.len());
        for (score, addr) in top {
            if cancel.is_cancelled() {
                return Ok(SearchPage {
                    total_hits,
                    cancelled: true,
                    ..SearchPage::default()
                });
            }
            let doc: TantivyDocument = searcher.doc(addr).map_err(map_tantivy_err)?;
            let Some(id_u64) = doc.get_first(self.fields.file_id).and_then(|v| v.as_u64()) else {
                continue;
            };
            let file_id = FileId(id_u64);
            let Some(file_ref) = store.get_file(file_id)? else {
                continue;
            };
            let (matched_timestamp_ms, matched_page_number, match_reason, snippet) =
                match find_matched_chunk_locator(store, file_id, query_terms)? {
                    Some(m) => (
                        m.timestamp_ms,
                        m.page_number,
                        m.reason.to_owned(),
                        build_plain_snippet(&m.excerpt, query_terms),
                    ),
                    None => {
                        let body = load_body_text(store, file_id)?;
                        let reason = if !query_terms.is_empty()
                            && query_terms
                                .iter()
                                .any(|t| file_ref.display_name.to_lowercase().contains(t.as_str()))
                        {
                            "Filename"
                        } else if !body.is_empty() {
                            "Semantic Doc"
                        } else {
                            "Filename"
                        };
                        (
                            None,
                            None,
                            reason.to_owned(),
                            build_plain_snippet(&body, query_terms),
                        )
                    }
                };
            hits.push(SearchHitRich {
                file_id,
                display_name: file_ref.display_name,
                rel_path: file_ref.rel_path,
                root_id: file_ref.root_id,
                ext: file_ref.ext,
                size_bytes: file_ref.size_bytes,
                mtime_ms: file_ref.mtime_ms,
                snippet,
                matched_timestamp_ms,
                matched_page_number,
                match_reason,
                score,
            });
        }

        Ok(SearchPage {
            hits,
            total_hits,
            facets: SearchFacets {
                by_ext: sorted_buckets(ext_counts),
                by_root: sorted_buckets(root_counts),
                truncated,
            },
            cancelled: false,
        })
    }

    fn build_scoped_query(&self, req: &ScopedSearchQuery) -> NexusResult<Box<dyn Query>> {
        let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        let trimmed = req.query.trim();
        if !trimmed.is_empty() {
            let mut parser = QueryParser::for_index(
                &self.index,
                vec![self.fields.display_name, self.fields.body],
            );
            parser.set_field_boost(self.fields.display_name, 3.0);
            let parsed = match parser.parse_query(trimmed) {
                Ok(q) => q,
                Err(_) => {
                    // Sanitize Tantivy syntax characters (`(`, `)`, `[`, `]`, `:`, `-`, etc.)
                    // so raw filenames like `Mersal (2017) [1080p]` search safely.
                    let safe_tokens: Vec<String> = trimmed
                        .split(|c: char| !c.is_alphanumeric())
                        .filter(|t| !t.is_empty())
                        .map(|t| t.to_lowercase())
                        .collect();
                    if safe_tokens.is_empty() {
                        return Ok(Box::new(BooleanQuery::new(vec![(
                            Occur::MustNot,
                            Box::new(AllQuery) as Box<dyn Query>,
                        )])));
                    }
                    parser.parse_query(&safe_tokens.join(" ")).map_err(|e| {
                        NexusError::new(
                            NexusErrorCode::InvalidArgument,
                            format!("invalid scoped search query: {e}"),
                            false,
                        )
                    })?
                }
            };
            clauses.push((Occur::Must, parsed));
        }

        let roots: Vec<String> = req
            .root_ids
            .iter()
            .map(|r| r.trim().to_owned())
            .filter(|r| !r.is_empty())
            .collect();
        if !roots.is_empty() {
            let shoulds: Vec<(Occur, Box<dyn Query>)> = roots
                .into_iter()
                .map(|r| {
                    (
                        Occur::Should,
                        Box::new(TermQuery::new(
                            Term::from_field_text(self.fields.root_id, &r),
                            IndexRecordOption::Basic,
                        )) as Box<dyn Query>,
                    )
                })
                .collect();
            clauses.push((Occur::Must, Box::new(BooleanQuery::new(shoulds))));
        }

        let mut exts: HashSet<String> = HashSet::new();
        for m in &req.modalities {
            let expanded = modality_extensions(m);
            if !expanded.is_empty() {
                for ext in expanded {
                    exts.insert((*ext).to_owned());
                }
            } else {
                let clean = m.trim().trim_start_matches('.').to_ascii_lowercase();
                if !clean.is_empty() {
                    exts.insert(clean);
                }
            }
        }
        if !exts.is_empty() {
            let shoulds: Vec<(Occur, Box<dyn Query>)> = exts
                .into_iter()
                .map(|ext| {
                    (
                        Occur::Should,
                        Box::new(TermQuery::new(
                            Term::from_field_text(self.fields.ext, &ext),
                            IndexRecordOption::Basic,
                        )) as Box<dyn Query>,
                    )
                })
                .collect();
            clauses.push((Occur::Must, Box::new(BooleanQuery::new(shoulds))));
        }

        if req.min_bytes.is_some() || req.max_bytes.is_some() {
            let lower = match req.min_bytes {
                Some(min_b) => Bound::Included(Term::from_field_u64(self.fields.size_bytes, min_b)),
                None => Bound::Unbounded,
            };
            let upper = match req.max_bytes {
                Some(max_b) => Bound::Included(Term::from_field_u64(self.fields.size_bytes, max_b)),
                None => Bound::Unbounded,
            };
            clauses.push((Occur::Must, Box::new(RangeQuery::new(lower, upper))));
        }

        if let Some(epoch_sec) = req.modified_after_epoch {
            let cutoff_ms = epoch_sec.saturating_mul(1000);
            clauses.push((
                Occur::Must,
                Box::new(RangeQuery::new(
                    Bound::Included(Term::from_field_i64(self.fields.mtime_ms, cutoff_ms)),
                    Bound::Unbounded,
                )),
            ));
        }

        Ok(if clauses.is_empty() {
            Box::new(AllQuery)
        } else {
            Box::new(BooleanQuery::new(clauses))
        })
    }

    /// Expose schema handle for diagnostics.
    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    fn build_query(&self, req: &SearchQuery) -> NexusResult<Box<dyn Query>> {
        let mut clauses: Vec<(Occur, Box<dyn Query>)> = Vec::new();
        let trimmed = req.text.trim();
        if !trimmed.is_empty() {
            if req.fuzzy && !trimmed.contains(char::is_whitespace) {
                let term = Term::from_field_text(self.fields.display_name, &trimmed.to_lowercase());
                clauses.push((Occur::Must, Box::new(FuzzyTermQuery::new(term, 1, true))));
            } else {
                let mut parser = QueryParser::for_index(
                    &self.index,
                    vec![self.fields.display_name, self.fields.body],
                );
                // Rank filename matches above body-only mentions (S4-P4.1-02).
                parser.set_field_boost(self.fields.display_name, 3.0);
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

        Ok(if clauses.is_empty() {
            Box::new(AllQuery)
        } else {
            Box::new(BooleanQuery::new(clauses))
        })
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

fn sorted_buckets(map: BTreeMap<String, usize>) -> Vec<FacetBucket> {
    let mut out: Vec<FacetBucket> = map
        .into_iter()
        .map(|(value, count)| FacetBucket { value, count })
        .collect();
    out.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.value.cmp(&b.value)));
    out
}

fn extract_query_terms(text: &str) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for raw in text.split(|c: char| !c.is_alphanumeric() && c != '_') {
        let lower = raw.to_lowercase();
        if lower.chars().count() >= 2 && seen.insert(lower.clone()) {
            out.push(lower);
        }
    }
    out
}

/// Build a bounded plain-text UTF-8 snippet around the first matching query term (zero HTML injection).
pub fn build_plain_snippet(body: &str, terms: &[String]) -> Option<String> {
    let normalized = body.split_whitespace().collect::<Vec<_>>().join(" ");
    if normalized.is_empty() {
        return None;
    }
    let lower = normalized.to_lowercase();
    let match_char_idx = terms
        .iter()
        .filter_map(|t| {
            lower
                .find(t.as_str())
                .map(|byte_idx| lower[..byte_idx].chars().count())
        })
        .min();

    let chars: Vec<char> = normalized.chars().collect();
    let total = chars.len();
    if total <= MAX_SNIPPET_CHARS {
        return Some(normalized);
    }

    let start = match_char_idx
        .map(|pos| pos.saturating_sub(60))
        .unwrap_or(0)
        .min(total.saturating_sub(MAX_SNIPPET_CHARS));
    let end = (start + MAX_SNIPPET_CHARS).min(total);
    let mut snippet = String::new();
    if start > 0 {
        snippet.push('…');
    }
    snippet.extend(&chars[start..end]);
    if end < total {
        snippet.push('…');
    }
    Some(snippet)
}

fn map_tantivy_err(err: tantivy::TantivyError) -> NexusError {
    NexusError::new(NexusErrorCode::Internal, err.to_string(), false)
}

/// Bounded body cap (1 MiB) keeping Tantivy rebuild/sync RAM modest (`NFR-PERF-04`).
const MAX_INDEXED_BODY_BYTES: usize = 1024 * 1024;

/// Parse `"start_ms": <u64>` from a `CitationLocator::TimestampMs` JSON string without extra deps.
fn parse_timestamp_start_ms(locator_json: &str) -> Option<u64> {
    if !locator_json.contains("timestamp_ms") && !locator_json.contains("TimestampMs") {
        return None;
    }
    let idx = locator_json.find("\"start_ms\"")?;
    let rest = &locator_json[idx + "\"start_ms\"".len()..];
    let after_colon = rest.trim_start().strip_prefix(':')?;
    let trimmed = after_colon.trim_start();
    let digits_len = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits_len == 0 {
        return None;
    }
    trimmed[..digits_len].parse::<u64>().ok()
}

/// Parse `"page": <u32>` or `"page_number": <u32>` from a chunk locator JSON string.
fn parse_page_number(locator_json: &str) -> Option<u32> {
    if !locator_json.contains("page") && !locator_json.contains("Page") {
        return None;
    }
    let idx = locator_json
        .find("\"page_number\"")
        .map(|i| i + "\"page_number\"".len())
        .or_else(|| locator_json.find("\"page\"").map(|i| i + "\"page\"".len()))?;
    let rest = &locator_json[idx..];
    let after_colon = rest.trim_start().strip_prefix(':')?;
    let trimmed = after_colon.trim_start();
    let digits_len = trimmed.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digits_len == 0 {
        return None;
    }
    trimmed[..digits_len].parse::<u32>().ok().filter(|&p| p > 0)
}

struct MatchedChunkLocator {
    timestamp_ms: Option<u64>,
    page_number: Option<u32>,
    reason: &'static str,
    excerpt: String,
}

/// Find the earliest matching chunk locator across transcript, OCR, and text chunks.
fn find_matched_chunk_locator(
    store: &NexusStore,
    file_id: FileId,
    terms: &[String],
) -> NexusResult<Option<MatchedChunkLocator>> {
    if terms.is_empty() {
        return Ok(None);
    }
    let chunks = store.list_chunks_for_file(file_id)?;
    let mut best_ts: Option<(u64, String)> = None;
    let mut best_ocr: Option<String> = None;
    let mut best_label: Option<String> = None;
    let mut best_color: Option<String> = None;
    let mut best_text: Option<(Option<u32>, String)> = None;
    for chunk in chunks {
        let Some(excerpt) = chunk.text_excerpt else {
            continue;
        };
        let lower = excerpt.to_lowercase();
        if !terms.iter().any(|t| lower.contains(t.as_str())) {
            continue;
        }
        match chunk.modality.as_str() {
            "transcript" => {
                if let Some(start_ms) = parse_timestamp_start_ms(&chunk.locator_json)
                    && best_ts.as_ref().is_none_or(|(b, _)| start_ms < *b)
                {
                    best_ts = Some((start_ms, excerpt));
                }
            }
            "ocr" => {
                if best_ocr.is_none() {
                    best_ocr = Some(excerpt);
                }
            }
            "image" if chunk.locator_json.contains("on_device_label") => {
                if best_label.is_none() {
                    best_label = Some(excerpt);
                }
            }
            "image" if chunk.locator_json.contains("color_analysis") => {
                if best_color.is_none() {
                    best_color = Some(excerpt);
                }
            }
            _ => {
                if best_text.is_none() {
                    best_text = Some((parse_page_number(&chunk.locator_json), excerpt));
                }
            }
        }
    }
    if let Some((ts, excerpt)) = best_ts {
        return Ok(Some(MatchedChunkLocator {
            timestamp_ms: Some(ts),
            page_number: None,
            reason: "Spoken Word",
            excerpt,
        }));
    }
    if let Some(excerpt) = best_ocr {
        return Ok(Some(MatchedChunkLocator {
            timestamp_ms: None,
            page_number: None,
            reason: "OCR Text",
            excerpt,
        }));
    }
    if let Some(excerpt) = best_label {
        return Ok(Some(MatchedChunkLocator {
            timestamp_ms: None,
            page_number: None,
            reason: "On-Device Label",
            excerpt,
        }));
    }
    if let Some(excerpt) = best_color {
        return Ok(Some(MatchedChunkLocator {
            timestamp_ms: None,
            page_number: None,
            reason: "Color Match",
            excerpt,
        }));
    }
    if let Some((page, excerpt)) = best_text {
        return Ok(Some(MatchedChunkLocator {
            timestamp_ms: None,
            page_number: page,
            reason: "Semantic Doc",
            excerpt,
        }));
    }
    Ok(None)
}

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

    #[test]
    fn parse_timestamp_start_ms_handles_canonical_locator_json() {
        assert_eq!(
            parse_timestamp_start_ms(r#"{"kind":"timestamp_ms","start_ms":42500,"end_ms":48000}"#),
            Some(42_500)
        );
        assert_eq!(
            parse_timestamp_start_ms(r#"{"TimestampMs":{"start_ms": 1200, "end_ms": 3400}}"#),
            Some(1_200)
        );
        assert_eq!(
            parse_timestamp_start_ms(r#"{"kind":"page","page":3}"#),
            None
        );
    }

    #[test]
    fn build_plain_snippet_centers_around_match_and_bounds_utf8() {
        let prefix = "alpha ".repeat(40);
        let body = format!("{prefix}UNIQUE_QUASAR_TOKEN trailing context");
        let terms = vec!["unique_quasar_token".to_owned()];
        let snippet = build_plain_snippet(&body, &terms).expect("snippet");
        assert!(snippet.contains("UNIQUE_QUASAR_TOKEN"));
        assert!(snippet.starts_with('…'));
        assert!(snippet.chars().count() <= MAX_SNIPPET_CHARS + 2);
        assert!(build_plain_snippet("   \n\t ", &terms).is_none());
    }
}
