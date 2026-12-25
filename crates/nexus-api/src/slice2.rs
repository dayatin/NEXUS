//! Layer 5 `EngineSession` — Slice 2 (`S2-P2.2-02`):
//! Tantivy search & outbox sync, tags, manual/smart collections, exact duplicates, and safe text previews.

use crate::engine::{EngineSession, MAX_PAGE_LIMIT};
use nexus_documents::{ExtractionLimits, extract_text_document};
use nexus_domain::{CollectionKind, FileRef};
use nexus_kernel::{CancelToken, FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use nexus_search::{
    FacetBucket, NexusSearchIndex, OutboxSyncStats, ScopedSearchQuery as SearchScopedQuery,
    SearchFacets, SearchHit, SearchHitRich, SearchPage, SearchQuery,
};
use nexus_storage::collections::{BrowseFilter, BrowseSort, CollectionRecord, SmartCollectionRule};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Canonical SQLite tag used for zero-move Gallery Favourites (`Subphase 8.1.1`).
pub const FAVOURITE_TAG: &str = "favourite";

/// Serializable search query passed over the bridge.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchRequestDto {
    /// Free-text query (empty matches all within filters).
    pub text: String,
    /// Optional root filter for strict isolation.
    pub root_id: Option<String>,
    /// Optional lowercase extension filter.
    pub ext: Option<String>,
    /// Optional exact tag filter.
    pub tag: Option<String>,
    /// Optional minimum file size in bytes.
    pub min_size_bytes: Option<u64>,
    /// Enable Levenshtein-1 fuzzy matching on single-term filename queries.
    pub fuzzy: bool,
    /// Maximum hits (`1..=500`).
    pub limit: usize,
    /// Zero-based pagination offset (`BUG-009`).
    #[serde(default)]
    pub offset: usize,
}

/// Serializable facet bucket count (`ext` or `root_id`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FacetBucketDto {
    /// Facet value string.
    pub value: String,
    /// Matching document count.
    pub count: usize,
}

impl From<FacetBucket> for FacetBucketDto {
    fn from(b: FacetBucket) -> Self {
        Self {
            value: b.value,
            count: b.count,
        }
    }
}

/// Serializable facet summary returned by [`EngineSession::search_files_page`].
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchFacetsDto {
    /// Extension counts.
    pub by_ext: Vec<FacetBucketDto>,
    /// Root ID counts.
    pub by_root: Vec<FacetBucketDto>,
    /// True if matching docs exceeded the facet scan cap.
    pub truncated: bool,
}

impl From<SearchFacets> for SearchFacetsDto {
    fn from(f: SearchFacets) -> Self {
        Self {
            by_ext: f.by_ext.into_iter().map(FacetBucketDto::from).collect(),
            by_root: f.by_root.into_iter().map(FacetBucketDto::from).collect(),
            truncated: f.truncated,
        }
    }
}

/// Serializable multi-root, modality, size, and date scoped search query (`Subphase 2.1.1`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopedSearchQuery {
    /// Free-text query (empty matches all documents inside active scopes).
    #[serde(default)]
    pub query: String,
    /// Optional root ID allowlist (empty = all indexed roots).
    #[serde(default)]
    pub root_ids: Vec<String>,
    /// Optional modality names (`documents`/`docs`, `images`, `videos`, `audio`).
    #[serde(default)]
    pub modalities: Vec<String>,
    /// Optional inclusive minimum file size in bytes.
    pub min_bytes: Option<u64>,
    /// Optional inclusive maximum file size in bytes.
    pub max_bytes: Option<u64>,
    /// Optional inclusive modification cutoff as Unix epoch seconds.
    pub modified_after_epoch: Option<i64>,
    /// Maximum hits (`1..=500`).
    #[serde(default = "default_scoped_limit")]
    pub limit: usize,
    /// Zero-based pagination offset.
    #[serde(default)]
    pub offset: usize,
}

const fn default_scoped_limit() -> usize {
    50
}

/// Serializable hydrated search hit with snippet and canonical metadata (`BUG-009`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichSearchHitDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// Display filename.
    pub display_name: String,
    /// Root-relative path.
    pub rel_path: String,
    /// Owning storage root ID.
    pub root_id: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Canonical file size in bytes.
    #[serde(default)]
    pub size_bytes: u64,
    /// Last modification timestamp in Unix ms.
    #[serde(default)]
    pub mtime_ms: i64,
    /// Plain-text UTF-8 excerpt (untrusted data).
    pub snippet: Option<String>,
    /// Optional start timestamp (ms) of the first matching transcript chunk (`Subphase 6.2.1`).
    #[serde(default)]
    pub matched_timestamp_ms: Option<u64>,
    /// Optional 1-based page number of the first matching document chunk (`Subphase 6.2.4`).
    #[serde(default)]
    pub matched_page_number: Option<u32>,
    /// Human-readable match reason badge (`Visual Match`, `Spoken Word`, `OCR Text`, `Semantic Doc`, `Filename`).
    #[serde(default)]
    pub match_reason: String,
    /// BM25 relevance score.
    pub score: f32,
}

impl From<SearchHitRich> for RichSearchHitDto {
    fn from(h: SearchHitRich) -> Self {
        Self {
            file_id: h.file_id.0,
            display_name: h.display_name,
            rel_path: h.rel_path,
            root_id: h.root_id.0,
            ext: h.ext,
            size_bytes: h.size_bytes,
            mtime_ms: h.mtime_ms,
            snippet: h.snippet,
            matched_timestamp_ms: h.matched_timestamp_ms,
            matched_page_number: h.matched_page_number,
            match_reason: h.match_reason,
            score: h.score,
        }
    }
}

/// Serializable paginated, faceted, snippet-hydrated search response (`BUG-009`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct SearchPageDto {
    /// Hydrated hits in the requested page window.
    pub hits: Vec<RichSearchHitDto>,
    /// Total live matching documents across all pages.
    pub total_hits: usize,
    /// Facet counts across matching documents.
    pub facets: SearchFacetsDto,
    /// True when aborted cooperatively.
    pub cancelled: bool,
}

impl From<SearchPage> for SearchPageDto {
    fn from(p: SearchPage) -> Self {
        Self {
            hits: p.hits.into_iter().map(RichSearchHitDto::from).collect(),
            total_hits: p.total_hits,
            facets: SearchFacetsDto::from(p.facets),
            cancelled: p.cancelled,
        }
    }
}

/// Serializable search hit referencing canonical SQLite `FileId`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SearchHitDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// BM25 relevance score.
    pub score: f32,
}

impl From<SearchHit> for SearchHitDto {
    fn from(h: SearchHit) -> Self {
        Self {
            file_id: h.file_id.0,
            score: h.score,
        }
    }
}

/// Serializable summary of `sync_search_outbox`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutboxSyncDto {
    /// Documents upserted into Tantivy.
    pub upserted: usize,
    /// Documents deleted from Tantivy.
    pub deleted: usize,
    /// Outbox rows marked processed in SQLite.
    pub processed: usize,
}

impl From<OutboxSyncStats> for OutboxSyncDto {
    fn from(s: OutboxSyncStats) -> Self {
        Self {
            upserted: s.upserted,
            deleted: s.deleted,
            processed: s.processed,
        }
    }
}

/// Serializable collection record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CollectionDto {
    /// Unique collection ID.
    pub id: String,
    /// Display name.
    pub name: String,
    /// `manual` or `smart`.
    pub kind: CollectionKind,
    /// Optional smart-collection rule JSON.
    pub rule_json: Option<String>,
    /// Creation timestamp in Unix ms.
    pub created_at_ms: i64,
}

impl From<CollectionRecord> for CollectionDto {
    fn from(c: CollectionRecord) -> Self {
        Self {
            id: c.id,
            name: c.name,
            kind: c.kind,
            rule_json: c.rule_json,
            created_at_ms: c.created_at_ms,
        }
    }
}

/// Serializable exact SHA-256 duplicate group (never auto-deleted!).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuplicateGroupDto {
    /// Lowercase hex SHA-256 digest.
    pub digest_hex: String,
    /// Active files sharing this digest.
    pub files: Vec<FileRef>,
    /// Estimated bytes reclaimable if keeping one copy.
    pub reclaimable_bytes: u64,
}

/// Serializable bounded UTF-8 text preview chunk (always flagged `untrusted = true`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreviewChunkDto {
    /// Untrusted chunk text.
    pub text: String,
    /// Mandatory prompt-injection firewall flag (`FR-AI-07`).
    pub untrusted: bool,
}

/// Serializable safe archive entry summary (`S4-P4.2-02`, never extracted).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveEntryDto {
    /// Validated archive-relative entry path.
    pub path: String,
    /// Compressed byte size.
    pub compressed_bytes: u64,
    /// Declared uncompressed byte size.
    pub uncompressed_bytes: u64,
    /// True when the entry is a directory.
    pub is_dir: bool,
}

/// Serializable unified safe file preview dispatched honestly by MIME (`S4-P4.2-01/02`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FilePreviewDto {
    /// Bounded UTF-8 text/Markdown/CSV/TSV preview (`untrusted = true`).
    Text(TextPreviewDto),
    /// Safe image header/dimension inspection (no pixel buffer decoded).
    ImageHeader {
        /// Canonical file ID.
        file_id: u64,
        /// Container format (`png`, `jpeg`, `gif`, `webp`, `bmp`).
        format: String,
        /// Width in pixels.
        width: u32,
        /// Height in pixels.
        height: u32,
        /// True when dimensions pass `EC-08` pixel-flood limits.
        safe_for_decode: bool,
        /// Optional safety warning.
        warning: Option<String>,
    },
    /// Safe bounded PDF header preview (never executes JS; full render awaits `P4.3`).
    PdfHeader {
        /// Canonical file ID.
        file_id: u64,
        /// Detected PDF version string.
        version: String,
        /// True if `/Encrypt` dictionary token was detected.
        encrypted_hint: bool,
        /// Heuristic count of `/Type /Page` entries in scanned bytes.
        estimated_pages: usize,
        /// Always `false` until SPDX-clean PDF parser lands in `P4.3`.
        is_page_count_exact: bool,
        /// True when file exceeded header scan byte cap.
        truncated: bool,
        /// Honest capability note.
        note: String,
    },
    /// Safe audio/video container header summary (no frame decode, zero GPL codecs).
    AudioVideoHeader {
        /// Canonical file ID.
        file_id: u64,
        /// Container format (`wav`, `flac`, `ogg`, `mp3`, `mp4`, `mov`).
        format: String,
        /// Media kind (`audio` or `video`).
        media_kind: String,
        /// Duration in milliseconds if parsed from header.
        duration_ms: Option<u64>,
        /// Audio sample rate in Hz if parsed.
        sample_rate_hz: Option<u32>,
        /// Audio channel count if parsed.
        channels: Option<u16>,
        /// True when duration passed `EC-08` limits.
        safe_for_decode: bool,
        /// Optional safety or capability note.
        note: Option<String>,
    },
    /// Safe ZIP central-directory listing validated against zip-slip/symlinks/bombs (`EC-09`).
    ArchiveListing {
        /// Canonical file ID.
        file_id: u64,
        /// Archive format (`zip`).
        format: String,
        /// Total validated entries inside archive.
        total_entries: usize,
        /// Combined declared uncompressed bytes.
        total_uncompressed_bytes: u64,
        /// Bounded preview slice of validated entries.
        entries: Vec<ArchiveEntryDto>,
        /// True when entries were truncated at preview cap.
        truncated: bool,
    },
}

/// Serializable text preview response for UTF-8 `txt`/`md`/`csv`/`tsv`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextPreviewDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// Extracted MIME type.
    pub mime: String,
    /// Extracted preview chunks.
    pub chunks: Vec<PreviewChunkDto>,
    /// Markdown heading outline titles.
    pub headings: Vec<String>,
    /// Detected CSV/TSV row count if applicable.
    pub row_count: Option<usize>,
    /// True when any content was truncated or flagged with warnings.
    pub has_warnings: bool,
    /// Mandatory prompt-injection firewall flag (`FR-AI-07`).
    pub untrusted: bool,
}

impl EngineSession {
    /// Open or create an on-disk Tantivy secondary search index.
    pub fn open_search_dir(&mut self, dir: impl AsRef<Path>) -> NexusResult<()> {
        self.search_index = Some(NexusSearchIndex::open_in_dir(dir)?);
        Ok(())
    }

    /// Open an isolated in-memory Tantivy secondary search index (tests / ephemeral sessions).
    pub fn open_search_in_ram(&mut self) -> NexusResult<()> {
        self.search_index = Some(NexusSearchIndex::open_in_ram()?);
        Ok(())
    }

    /// Return total document count currently indexed in Tantivy.
    pub fn search_doc_count(&self) -> NexusResult<usize> {
        self.require_search()?.doc_count()
    }

    /// Drain pending `search_outbox` entries from canonical SQLite into Tantivy
    /// (also prunes deleted `file_id`s from the active multi-shard `NXV1` vector store).
    pub fn sync_search_outbox(&mut self, batch_limit: usize) -> NexusResult<OutboxSyncDto> {
        let _ = self.prune_deleted_vectors_from_outbox();
        let idx = self.search_index.as_ref().ok_or_else(search_not_open_err)?;
        let stats = idx.sync_outbox_batch(&mut self.store, batch_limit.clamp(1, 5_000))?;
        Ok(OutboxSyncDto::from(stats))
    }

    /// Clear and deterministically rebuild Tantivy from canonical SQLite.
    pub fn rebuild_search_index(&self) -> NexusResult<usize> {
        self.require_search()?.rebuild_from_store(&self.store)
    }

    /// Execute a filtered BM25 or fuzzy-1 search against Tantivy.
    pub fn search_files(&self, req: &SearchRequestDto) -> NexusResult<Vec<SearchHitDto>> {
        let q = SearchQuery {
            text: req.text.clone(),
            root_id: req.root_id.as_deref().map(|s| RootId(s.to_owned())),
            ext: req.ext.clone(),
            tag: req.tag.clone(),
            min_size_bytes: req.min_size_bytes,
            fuzzy: req.fuzzy,
            limit: req.limit.clamp(1, MAX_PAGE_LIMIT),
            offset: req.offset,
        };
        Ok(self
            .require_search()?
            .search(&q)?
            .into_iter()
            .map(SearchHitDto::from)
            .collect())
    }

    /// Execute a paginated, faceted, snippet-hydrated, cancellable search (`BUG-009`).
    pub fn search_files_page(
        &self,
        req: &SearchRequestDto,
        cancel: &CancelToken,
    ) -> NexusResult<SearchPageDto> {
        let q = SearchQuery {
            text: req.text.clone(),
            root_id: req.root_id.as_deref().map(|s| RootId(s.to_owned())),
            ext: req.ext.clone(),
            tag: req.tag.clone(),
            min_size_bytes: req.min_size_bytes,
            fuzzy: req.fuzzy,
            limit: req.limit.clamp(1, MAX_PAGE_LIMIT),
            offset: req.offset,
        };
        Ok(SearchPageDto::from(self.require_search()?.search_page(
            &q,
            &self.store,
            cancel,
        )?))
    }

    /// Execute a multi-root, modality, size, and modified-date scoped search (`Subphase 2.1.1`).
    ///
    /// Runs Tantivy BM25/full-text search first and merges fast SQLite substring matches
    /// on `display_name`, `rel_path`, and `ext` so filenames with underscores/dots/hyphens
    /// (e.g. `IMG_20261219`, `Mersal_2017`, `photos-Passport`) and folder names always match.
    pub fn scoped_search(
        &self,
        req: &ScopedSearchQuery,
        cancel: &CancelToken,
    ) -> NexusResult<SearchPageDto> {
        let clamped_limit = req.limit.clamp(1, MAX_PAGE_LIMIT);
        let q = SearchScopedQuery {
            query: req.query.clone(),
            root_ids: req.root_ids.clone(),
            modalities: req.modalities.clone(),
            min_bytes: req.min_bytes,
            max_bytes: req.max_bytes,
            modified_after_epoch: req.modified_after_epoch,
            limit: clamped_limit,
            offset: req.offset,
        };
        let mut page = match self.require_search() {
            Ok(idx) => SearchPageDto::from(idx.scoped_search_page(&q, &self.store, cancel)?),
            Err(_) => SearchPageDto {
                hits: Vec::new(),
                total_hits: 0,
                facets: SearchFacetsDto::default(),
                cancelled: false,
            },
        };

        let hidden = self.hidden_folder_set();
        let locked = self.locked_folder_set();
        if !hidden.is_empty() || !locked.is_empty() {
            let before = page.hits.len();
            page.hits.retain(|h| {
                let parent_rel = nexus_storage::hidden_folders::parent_folder_rel(&h.rel_path);
                !nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                    &h.root_id,
                    &parent_rel,
                    &hidden,
                ) && !nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                    &h.root_id,
                    &parent_rel,
                    &locked,
                )
            });
            let dropped = before.saturating_sub(page.hits.len());
            page.total_hits = page.total_hits.saturating_sub(dropped);
        }

        let raw_query = req.query.trim();
        if cancel.is_cancelled() || raw_query.is_empty() || page.hits.len() >= clamped_limit {
            return Ok(page);
        }

        let tokens: Vec<String> = raw_query
            .split_whitespace()
            .map(|t| t.to_ascii_lowercase())
            .filter(|t| !t.is_empty())
            .collect();
        if tokens.is_empty() {
            return Ok(page);
        }

        let allow_roots: std::collections::HashSet<&str> = req
            .root_ids
            .iter()
            .map(|r| r.trim())
            .filter(|r| !r.is_empty())
            .collect();
        let mut allow_exts: std::collections::HashSet<String> = std::collections::HashSet::new();
        for m in &req.modalities {
            let expanded = nexus_search::modality_extensions(m);
            if !expanded.is_empty() {
                for ext in expanded {
                    allow_exts.insert((*ext).to_owned());
                }
            } else {
                let clean = m.trim().trim_start_matches('.').to_ascii_lowercase();
                if !clean.is_empty() {
                    allow_exts.insert(clean);
                }
            }
        }
        let cutoff_ms = req.modified_after_epoch.map(|s| s.saturating_mul(1000));
        let mut seen: std::collections::HashSet<u64> =
            page.hits.iter().map(|h| h.file_id).collect();
        let single_root = if req.root_ids.len() == 1 {
            let trimmed = req.root_ids[0].trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(RootId(trimmed.to_owned()))
            }
        } else {
            None
        };

        const MAX_SCAN: usize = 10_000;
        let mut offset = 0usize;
        let mut scanned = 0usize;
        let mut fallback_hits: Vec<RichSearchHitDto> = Vec::new();
        while scanned < MAX_SCAN && page.hits.len() + fallback_hits.len() < clamped_limit {
            if cancel.is_cancelled() {
                page.cancelled = true;
                break;
            }
            let batch = self.store.browse_files(&BrowseFilter {
                root_id: single_root.clone(),
                min_size_bytes: req.min_bytes,
                limit: MAX_PAGE_LIMIT,
                offset,
                ..BrowseFilter::default()
            })?;
            if batch.is_empty() {
                break;
            }
            let batch_len = batch.len();
            for f in batch {
                scanned += 1;
                if seen.contains(&f.id.0) {
                    continue;
                }
                if !allow_roots.is_empty() && !allow_roots.contains(f.root_id.0.as_str()) {
                    continue;
                }
                if !hidden.is_empty() || !locked.is_empty() {
                    let parent_rel = nexus_storage::hidden_folders::parent_folder_rel(&f.rel_path);
                    if nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                        &f.root_id.0,
                        &parent_rel,
                        &hidden,
                    ) || nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                        &f.root_id.0,
                        &parent_rel,
                        &locked,
                    ) {
                        continue;
                    }
                }
                let ext_lower = f.ext.to_ascii_lowercase();
                if !allow_exts.is_empty() && !allow_exts.contains(&ext_lower) {
                    continue;
                }
                if let Some(max_b) = req.max_bytes
                    && f.size_bytes > max_b
                {
                    continue;
                }
                if let Some(min_ms) = cutoff_ms
                    && f.mtime_ms < min_ms
                {
                    continue;
                }
                let name_lower = f.display_name.to_ascii_lowercase();
                let path_lower = f.rel_path.replace('\\', "/").to_ascii_lowercase();
                if !tokens.iter().all(|t| {
                    name_lower.contains(t) || path_lower.contains(t) || ext_lower.contains(t)
                }) {
                    continue;
                }
                let matched_name = tokens
                    .iter()
                    .any(|t| name_lower.contains(t) || ext_lower.contains(t));
                seen.insert(f.id.0);
                fallback_hits.push(RichSearchHitDto {
                    file_id: f.id.0,
                    display_name: f.display_name,
                    rel_path: f.rel_path,
                    root_id: f.root_id.0,
                    ext: ext_lower,
                    size_bytes: f.size_bytes,
                    mtime_ms: f.mtime_ms,
                    snippet: None,
                    matched_timestamp_ms: None,
                    matched_page_number: None,
                    match_reason: if matched_name {
                        "Filename".to_owned()
                    } else {
                        "Folder Path".to_owned()
                    },
                    score: if matched_name { 0.8 } else { 0.5 },
                });
                if page.hits.len() + fallback_hits.len() >= clamped_limit {
                    break;
                }
            }
            if batch_len < MAX_PAGE_LIMIT {
                break;
            }
            offset += batch_len;
        }
        if !fallback_hits.is_empty() {
            page.total_hits = page.total_hits.max(page.hits.len() + fallback_hits.len());
            page.hits.extend(fallback_hits);
        }
        Ok(page)
    }

    /// Run multimodal search through the active `MultiShardVectorStore` using a **SHA-256 verified**
    /// local `SigLipLocalRunner`, gracefully falling back to [`Self::scoped_search`] whenever the
    /// visual shard is empty, unverified, or no inference backend is compiled (`Subphase 18.3`).
    pub fn scoped_search_multimodal(
        &self,
        req: &ScopedSearchQuery,
        cancel: &CancelToken,
    ) -> NexusResult<SearchPageDto> {
        let Some(vectors) = self.multi_shard_store.as_ref() else {
            return self.scoped_search(req, cancel);
        };
        if vectors.stats().visual_vectors == 0 || req.query.trim().is_empty() {
            return self.scoped_search(req, cancel);
        }
        let Some(runner) = self.verified_siglip_runner() else {
            return self.scoped_search(req, cancel);
        };
        self.scoped_search_with_visual_encoder(req, &runner, cancel)
    }

    /// Run multimodal search fusing Tantivy BM25 + `visual_semantic.nxv1` hits produced by `encoder`.
    ///
    /// Gracefully degrades to [`Self::scoped_search`] if `encoder` returns `ModelUnavailable`.
    pub fn scoped_search_with_visual_encoder<V: nexus_semantic::VisualEncoder>(
        &self,
        req: &ScopedSearchQuery,
        encoder: &V,
        cancel: &CancelToken,
    ) -> NexusResult<SearchPageDto> {
        let Some(vectors) = self.multi_shard_store.as_ref() else {
            return self.scoped_search(req, cancel);
        };
        let raw_query = req.query.trim();
        if raw_query.is_empty() || vectors.stats().visual_vectors == 0 {
            return self.scoped_search(req, cancel);
        }
        let query_vec = match encoder.encode_text_query(raw_query, cancel) {
            Ok(v) => v,
            Err(e) if e.code == NexusErrorCode::ModelUnavailable => {
                return self.scoped_search(req, cancel);
            }
            Err(e) => return Err(e),
        };
        let allowed_roots: Option<std::collections::HashSet<RootId>> = {
            let set: std::collections::HashSet<RootId> = req
                .root_ids
                .iter()
                .map(|r| r.trim())
                .filter(|r| !r.is_empty())
                .map(|r| RootId(r.to_owned()))
                .collect();
            (!set.is_empty()).then_some(set)
        };
        let filter = nexus_semantic::VectorSearchFilter {
            allowed_roots,
            limit: req.limit.clamp(1, MAX_PAGE_LIMIT),
            ..Default::default()
        };
        let shard_hits = vectors.search_shard(
            nexus_semantic::VectorShardKind::VisualSemantic,
            &query_vec,
            &filter,
            None,
        )?;
        self.scoped_search_fused(req, &shard_hits, cancel)
    }

    /// Fuse Tantivy BM25 + optional multi-shard `NXV1` vector hits via RRF (`Subphase 6.2.4`).
    pub fn scoped_search_fused(
        &self,
        req: &ScopedSearchQuery,
        shard_hits: &[nexus_semantic::ShardVectorHit],
        cancel: &CancelToken,
    ) -> NexusResult<SearchPageDto> {
        let mut page = self.scoped_search(req, cancel)?;
        if shard_hits.is_empty() || page.cancelled {
            return Ok(page);
        }

        let bm25_rank: Vec<nexus_search::SearchHit> = page
            .hits
            .iter()
            .map(|h| nexus_search::SearchHit {
                file_id: FileId(h.file_id),
                score: h.score,
            })
            .collect();
        let vec_rank: Vec<nexus_semantic::VectorHit> = shard_hits
            .iter()
            .map(|h| nexus_semantic::VectorHit {
                chunk_id: h.chunk_id,
                file_id: h.file_id,
                root_id: h.root_id.clone(),
                modality: h.modality,
                score: h.score,
            })
            .collect();
        let mut fused =
            nexus_semantic::rrf_fuse(&bm25_rank, &vec_rank, &nexus_semantic::RrfConfig::default());
        fused.truncate(req.limit.clamp(1, MAX_PAGE_LIMIT));

        let mut existing_by_id: std::collections::HashMap<u64, RichSearchHitDto> =
            page.hits.into_iter().map(|h| (h.file_id, h)).collect();
        let mut vec_by_file: std::collections::HashMap<u64, &nexus_semantic::ShardVectorHit> =
            std::collections::HashMap::new();
        for vh in shard_hits {
            vec_by_file
                .entry(vh.file_id.0)
                .and_modify(|cur| {
                    if vh.score > cur.score {
                        *cur = vh;
                    }
                })
                .or_insert(vh);
        }

        let allowed_roots: std::collections::HashSet<&str> =
            req.root_ids.iter().map(String::as_str).collect();
        let mut allowed_exts: std::collections::HashSet<String> = std::collections::HashSet::new();
        for m in &req.modalities {
            let expanded = nexus_search::modality_extensions(m);
            if !expanded.is_empty() {
                for ext in expanded {
                    allowed_exts.insert((*ext).to_owned());
                }
            } else {
                let clean = m.trim().trim_start_matches('.').to_ascii_lowercase();
                if !clean.is_empty() {
                    allowed_exts.insert(clean);
                }
            }
        }
        let cutoff_ms = req.modified_after_epoch.map(|s| s.saturating_mul(1000));
        let hidden = self.hidden_folder_set();
        let locked = self.locked_folder_set();
        let mut out_hits = Vec::with_capacity(fused.len());
        for fh in fused {
            let fid = fh.file_id.0;
            let mut dto = if let Some(h) = existing_by_id.remove(&fid) {
                h
            } else if let Some(file_ref) = self.store.get_file(FileId(fid))? {
                if !allowed_roots.is_empty() && !allowed_roots.contains(file_ref.root_id.0.as_str())
                {
                    continue;
                }
                let ext_lower = file_ref.ext.to_ascii_lowercase();
                if !allowed_exts.is_empty() && !allowed_exts.contains(&ext_lower) {
                    continue;
                }
                if let Some(min_b) = req.min_bytes
                    && file_ref.size_bytes < min_b
                {
                    continue;
                }
                if let Some(max_b) = req.max_bytes
                    && file_ref.size_bytes > max_b
                {
                    continue;
                }
                if let Some(min_ms) = cutoff_ms
                    && file_ref.mtime_ms < min_ms
                {
                    continue;
                }
                if !hidden.is_empty() || !locked.is_empty() {
                    let parent_rel =
                        nexus_storage::hidden_folders::parent_folder_rel(&file_ref.rel_path);
                    if nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                        &file_ref.root_id.0,
                        &parent_rel,
                        &hidden,
                    ) || nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                        &file_ref.root_id.0,
                        &parent_rel,
                        &locked,
                    ) {
                        continue;
                    }
                }
                RichSearchHitDto {
                    file_id: fid,
                    display_name: file_ref.display_name,
                    rel_path: file_ref.rel_path,
                    root_id: file_ref.root_id.0,
                    ext: ext_lower,
                    size_bytes: file_ref.size_bytes,
                    mtime_ms: file_ref.mtime_ms,
                    snippet: None,
                    matched_timestamp_ms: None,
                    matched_page_number: None,
                    match_reason: "Semantic Doc".to_owned(),
                    score: fh.rrf_score,
                }
            } else {
                continue;
            };
            dto.score = fh.rrf_score;
            if let Some(vh) = vec_by_file.get(&fid) {
                dto.match_reason = match vh.shard {
                    nexus_semantic::VectorShardKind::VisualSemantic => "Visual Match".to_owned(),
                    nexus_semantic::VectorShardKind::AudioEvent => "Audio Event".to_owned(),
                    nexus_semantic::VectorShardKind::TextSemantic => match vh.modality {
                        nexus_semantic::ChunkModality::Transcript => "Spoken Word".to_owned(),
                        nexus_semantic::ChunkModality::Ocr => "OCR Text".to_owned(),
                        _ => "Semantic Doc".to_owned(),
                    },
                };
                if dto.matched_timestamp_ms.is_none() && vh.timestamp_ms.is_some() {
                    dto.matched_timestamp_ms = vh.timestamp_ms;
                }
            }
            out_hits.push(dto);
        }
        page.total_hits = out_hits.len().max(page.total_hits);
        page.hits = out_hits;
        Ok(page)
    }

    /// Exact untokenized lookup by root-relative path (`_`-safe).
    pub fn exact_path_lookup(&self, rel_path: &str) -> NexusResult<Option<u64>> {
        Ok(self
            .require_search()?
            .exact_path_lookup(rel_path)?
            .map(|id| id.0))
    }

    /// Create or return a manual tag definition.
    pub fn add_tag(&mut self, name: &str, color_token: Option<&str>) -> NexusResult<i64> {
        self.store.add_tag(name, color_token)
    }

    /// Attach a manual tag to an indexed file.
    pub fn attach_tag(&mut self, file_id: u64, tag_name: &str) -> NexusResult<()> {
        self.store
            .attach_tag(FileId(file_id), tag_name, "manual", 1.0)
    }

    /// Detach a tag from an indexed file.
    pub fn detach_tag(&mut self, file_id: u64, tag_name: &str) -> NexusResult<bool> {
        self.store.detach_tag(FileId(file_id), tag_name)
    }

    /// List tags attached to an indexed file.
    pub fn list_tags_for_file(&self, file_id: u64) -> NexusResult<Vec<String>> {
        self.store.list_tags_for_file(FileId(file_id))
    }

    /// Zero-move toggle for the canonical `favourite` SQLite tag (`Subphase 8.1.1`).
    pub fn set_favourite(&mut self, file_id: u64, favourite: bool) -> NexusResult<bool> {
        let fid = FileId(file_id);
        let exists = self.store.get_file(fid)?;
        if exists.is_none() {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            ));
        }
        let target = file_id.to_string();
        if favourite {
            self.store.attach_tag(fid, FAVOURITE_TAG, "manual", 1.0)?;
            self.store.append_audit(
                "user",
                "favourite_add",
                Some(&target),
                "ok",
                None,
                now_ms(),
            )?;
            Ok(true)
        } else {
            self.store.detach_tag(fid, FAVOURITE_TAG)?;
            self.store.append_audit(
                "user",
                "favourite_remove",
                Some(&target),
                "ok",
                None,
                now_ms(),
            )?;
            Ok(false)
        }
    }

    /// List active files tagged `favourite` (zero file moves, SQLite-backed) (`Subphase 8.1.1`).
    pub fn list_favourites(
        &self,
        root_ids: &[String],
        limit: usize,
        offset: usize,
    ) -> NexusResult<Vec<FileRef>> {
        let clamped_limit = limit.clamp(1, MAX_PAGE_LIMIT);
        let filter = BrowseFilter {
            root_id: if root_ids.len() == 1 {
                Some(RootId(root_ids[0].clone()))
            } else {
                None
            },
            tag: Some(FAVOURITE_TAG.to_owned()),
            sort: Some(BrowseSort::ModifiedDesc),
            limit: if root_ids.len() > 1 {
                MAX_PAGE_LIMIT
            } else {
                clamped_limit
            },
            offset: if root_ids.len() > 1 { 0 } else { offset },
            ..BrowseFilter::default()
        };
        let rows = self.store.browse_files(&filter)?;
        if root_ids.len() > 1 {
            let allow: std::collections::HashSet<&str> =
                root_ids.iter().map(String::as_str).collect();
            Ok(rows
                .into_iter()
                .filter(|f| allow.contains(f.root_id.0.as_str()))
                .skip(offset)
                .take(clamped_limit)
                .collect())
        } else {
            Ok(rows)
        }
    }

    /// Create a manual or deterministic rule-based smart collection.
    pub fn create_collection(&mut self, dto: &CollectionDto) -> NexusResult<()> {
        self.store.create_collection(&CollectionRecord {
            id: dto.id.clone(),
            name: dto.name.clone(),
            kind: dto.kind,
            rule_json: dto.rule_json.clone(),
            created_at_ms: if dto.created_at_ms > 0 {
                dto.created_at_ms
            } else {
                now_ms()
            },
        })
    }

    /// Retrieve collection metadata by ID.
    pub fn get_collection(&self, id: &str) -> NexusResult<Option<CollectionDto>> {
        Ok(self.store.get_collection(id)?.map(CollectionDto::from))
    }

    /// List all stored manual and smart collections (`S7-P7.1-01`).
    pub fn list_collections(&self) -> NexusResult<Vec<CollectionDto>> {
        Ok(self
            .store
            .list_collections()?
            .into_iter()
            .map(CollectionDto::from)
            .collect())
    }

    /// Delete a collection definition by ID without touching user files (`S7-P7.1-01`).
    pub fn delete_collection(&mut self, id: &str) -> NexusResult<bool> {
        let removed = self.store.delete_collection(id)?;
        if removed {
            self.store
                .append_audit("user", "delete_collection", Some(id), "ok", None, now_ms())?;
        }
        Ok(removed)
    }

    /// Evaluate a deterministic smart-collection rule against canonical SQLite.
    pub fn eval_smart_collection(
        &self,
        rule: &SmartCollectionRule,
        limit: usize,
    ) -> NexusResult<Vec<FileRef>> {
        self.store
            .eval_smart_collection(rule, limit.clamp(1, MAX_PAGE_LIMIT))
    }

    /// Compute exact SHA-256 duplicate groups (never modifies or deletes files).
    pub fn find_duplicates(&self) -> NexusResult<Vec<DuplicateGroupDto>> {
        Ok(self
            .store
            .duplicate_report("sha256")?
            .into_iter()
            .map(|g| DuplicateGroupDto {
                digest_hex: bytes_to_hex(&g.digest),
                files: g.files,
                reclaimable_bytes: g.reclaimable_bytes,
            })
            .collect())
    }

    /// Produce a safe, bounded UTF-8 text preview for `txt`/`md`/`csv`/`tsv`.
    ///
    /// Honestly returns `NexusErrorCode::ModelUnavailable` for binary PDF/Office/media formats
    /// until native Stage 4 extraction backends are linked (`BUG-003`).
    pub fn extract_text_preview(
        &self,
        file_id: u64,
        max_bytes: u64,
    ) -> NexusResult<TextPreviewDto> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let ext = file.ext.to_ascii_lowercase();
        if !matches!(
            ext.as_str(),
            "txt"
                | "md"
                | "markdown"
                | "csv"
                | "tsv"
                | "srt"
                | "vtt"
                | "log"
                | "ini"
                | "json"
                | "yaml"
                | "yml"
                | "toml"
                | "xml"
                | "cfg"
        ) {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "preview/extraction backend for '.{ext}' is not yet linked (Stage 4 BUG-003)"
                ),
                false,
            ));
        }
        let root_path = self.canonical_root_path(&file.root_id.0)?;
        let limits = ExtractionLimits {
            max_bytes: max_bytes.clamp(1, 16 * 1024 * 1024),
            ..ExtractionLimits::default()
        };
        let doc = extract_text_document(
            &root_path,
            &file.rel_path,
            &file.mime,
            &limits,
            &CancelToken::new(),
        )?;
        Ok(TextPreviewDto {
            file_id,
            mime: file.mime,
            chunks: doc
                .chunks
                .into_iter()
                .map(|c| PreviewChunkDto {
                    text: c.text,
                    untrusted: c.untrusted,
                })
                .collect(),
            headings: doc.headings.into_iter().map(|h| h.text).collect(),
            row_count: doc.row_count,
            has_warnings: !doc.warnings.is_empty(),
            untrusted: doc.untrusted,
        })
    }

    /// Unified bounded preview dispatched safely by file format (`S4-P4.2-01`).
    ///
    /// Supports UTF-8 text/Markdown/CSV/TSV, pure-safe image header/dimension inspection
    /// (`png`/`jpeg`/`gif`/`webp`/`bmp`), and bounded PDF header sanity metadata.
    /// Honestly returns `ModelUnavailable` for audio/video/Office/archive formats pending `S4-P4.2-02`/`P4.3`.
    pub fn preview_file(&self, file_id: u64, max_bytes: u64) -> NexusResult<FilePreviewDto> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let ext = file.ext.to_ascii_lowercase();
        if matches!(
            ext.as_str(),
            "txt"
                | "md"
                | "markdown"
                | "csv"
                | "tsv"
                | "srt"
                | "vtt"
                | "log"
                | "ini"
                | "json"
                | "yaml"
                | "yml"
                | "toml"
                | "xml"
                | "cfg"
        ) {
            return Ok(FilePreviewDto::Text(
                self.extract_text_preview(file_id, max_bytes)?,
            ));
        }
        let root_path = self.canonical_root_path(&file.root_id.0)?;
        let abs = nexus_filesystem::resolve_within_root(&root_path, &file.rel_path)?;
        if matches!(
            ext.as_str(),
            "png" | "jpg" | "jpeg" | "gif" | "webp" | "bmp"
        ) || file.mime.starts_with("image/")
        {
            let info =
                nexus_media::inspect_image_file_header(&abs, &nexus_media::MediaLimits::default())?;
            return Ok(FilePreviewDto::ImageHeader {
                file_id,
                format: info.format,
                width: info.width,
                height: info.height,
                safe_for_decode: info.safe_for_decode,
                warning: info.warning,
            });
        }
        if ext == "pdf" || file.mime == "application/pdf" {
            // Prefer live text extraction via user-installed pdftotext when available (ENV-05).
            let pdf_cli = nexus_documents::CliPdfExtractor::default();
            if pdf_cli.is_available()
                && let Ok(doc) = nexus_documents::providers::PdfExtractor::extract_pdf(
                    &pdf_cli,
                    &abs,
                    &CancelToken::new(),
                )
                && !doc.chunks.is_empty()
            {
                return Ok(FilePreviewDto::Text(TextPreviewDto {
                    file_id,
                    mime: "application/pdf".to_owned(),
                    chunks: doc
                        .chunks
                        .into_iter()
                        .map(|c| PreviewChunkDto {
                            text: c.text,
                            untrusted: true,
                        })
                        .collect(),
                    headings: Vec::new(),
                    row_count: None,
                    has_warnings: !doc.warnings.is_empty(),
                    untrusted: true,
                }));
            }
            let info = nexus_documents::inspect_pdf_file_header(&abs)?;
            return Ok(FilePreviewDto::PdfHeader {
                file_id,
                version: info.version,
                encrypted_hint: info.encrypted_hint,
                estimated_pages: info.estimated_pages,
                is_page_count_exact: info.is_page_count_exact,
                truncated: info.truncated,
                note: info.note,
            });
        }
        if matches!(ext.as_str(), "docx" | "odt" | "xlsx") {
            let doc = nexus_documents::providers::OfficeExtractor::extract_office(
                &nexus_documents::StoredOfficeExtractor::default(),
                &abs,
                &file.mime,
                &CancelToken::new(),
            )?;
            return Ok(FilePreviewDto::Text(TextPreviewDto {
                file_id,
                mime: file.mime,
                chunks: doc
                    .chunks
                    .into_iter()
                    .map(|c| PreviewChunkDto {
                        text: c.text,
                        untrusted: true,
                    })
                    .collect(),
                headings: Vec::new(),
                row_count: None,
                has_warnings: !doc.warnings.is_empty(),
                untrusted: true,
            }));
        }
        if matches!(ext.as_str(), "wav" | "flac" | "ogg" | "mp3" | "mp4" | "mov")
            || file.mime.starts_with("audio/")
            || file.mime.starts_with("video/")
        {
            let info =
                nexus_media::inspect_av_file_header(&abs, &nexus_media::MediaLimits::default())?;
            return Ok(FilePreviewDto::AudioVideoHeader {
                file_id,
                format: info.format,
                media_kind: info.media_kind,
                duration_ms: info.duration_ms,
                sample_rate_hz: info.sample_rate_hz,
                channels: info.channels,
                safe_for_decode: info.safe_for_decode,
                note: info.note,
            });
        }
        if ext == "zip" || file.mime == "application/zip" {
            let listing = nexus_documents::inspect_zip_file(
                &abs,
                &nexus_documents::ArchiveLimits::default(),
            )?;
            return Ok(FilePreviewDto::ArchiveListing {
                file_id,
                format: listing.format,
                total_entries: listing.total_entries,
                total_uncompressed_bytes: listing.total_uncompressed_bytes,
                entries: listing
                    .entries
                    .into_iter()
                    .map(|e| ArchiveEntryDto {
                        path: e.path,
                        compressed_bytes: e.compressed_bytes,
                        uncompressed_bytes: e.uncompressed_bytes,
                        is_dir: e.is_dir,
                    })
                    .collect(),
                truncated: listing.truncated,
            });
        }
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!("preview backend for '.{ext}' is not yet available (scheduled P4.3)"),
            false,
        ))
    }

    /// Resolve a root-contained canonical filesystem path for an indexed file (read-only).
    ///
    /// Used by the native client to render real images directly via `Image.file` without
    /// copying or moving user originals. Rejects symlink/traversal escapes (`EC-07`).
    pub fn resolve_file_abs_path(&self, file_id: u64) -> NexusResult<String> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let root_path = self.canonical_root_path(&file.root_id.0)?;
        let abs = nexus_filesystem::resolve_within_root(&root_path, &file.rel_path)?;
        Ok(abs.to_string_lossy().into_owned())
    }

    /// Look up or plan a safe local thumbnail inside the per-user thumbnail cache (`Subphase 3.1.1`).
    pub fn get_or_generate_thumbnail(
        &self,
        file_id: u64,
        max_px: u32,
    ) -> NexusResult<ThumbnailDto> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let root_path = self.canonical_root_path(&file.root_id.0)?;
        let abs = nexus_filesystem::resolve_within_root(&root_path, &file.rel_path)?;
        let hash_hex = file.content_hash.as_ref().map(|h| bytes_to_hex(h));
        let cache_dir = nexus_media::resolve_default_thumbs_dir();
        let desc = nexus_media::plan_or_lookup_thumbnail(
            file_id,
            &abs,
            &file.ext,
            file.size_bytes,
            file.mtime_ms,
            hash_hex.as_deref(),
            &cache_dir,
            max_px,
        )?;
        Ok(ThumbnailDto {
            file_id: desc.file_id,
            cache_key: desc.cache_key,
            cache_path: desc.cache_path.to_string_lossy().into_owned(),
            source_path: desc.source_path.to_string_lossy().into_owned(),
            kind: desc.kind.as_str().to_owned(),
            ext: desc.ext,
            max_px: desc.max_px,
            width: desc.width,
            height: desc.height,
            duration_ms: desc.duration_ms,
            note: desc.note,
        })
    }

    /// Group indexed media items chronologically by `YYYY-MM`, reading dimensions,
    /// durations, and EXIF capture dates strictly from SQLite `media_metadata`
    /// (zero disk header I/O during Gallery open — `Subphase 12.1.2`).
    pub fn list_media_timeline(
        &self,
        root_ids: &[String],
        media_type: &str,
    ) -> NexusResult<Vec<MediaTimelineBucketDto>> {
        const MAX_SCAN: usize = 10_000;
        let exts = nexus_search::modality_extensions(media_type);
        let hidden = self.hidden_folder_set();
        let rows = self
            .store
            .list_media_timeline_rows(root_ids, exts, MAX_SCAN)?;

        let mut by_month: std::collections::BTreeMap<String, Vec<MediaTimelineItemDto>> =
            std::collections::BTreeMap::new();
        for f in rows {
            let parent_rel = nexus_storage::hidden_folders::parent_folder_rel(&f.rel_path);
            if nexus_storage::hidden_folders::is_folder_or_ancestor_hidden(
                &f.root_id,
                &parent_rel,
                &hidden,
            ) {
                continue;
            }
            let effective_ms = f.captured_at_ms.unwrap_or(f.mtime_ms);
            let date_source = if f.captured_at_ms.is_some() {
                "exif"
            } else {
                "mtime"
            };
            let month_key = epoch_ms_to_year_month(effective_ms);
            by_month
                .entry(month_key)
                .or_default()
                .push(MediaTimelineItemDto {
                    file_id: f.file_id,
                    display_name: f.display_name,
                    rel_path: f.rel_path,
                    root_id: f.root_id,
                    ext: f.ext,
                    size_bytes: f.size_bytes,
                    mtime_ms: f.mtime_ms,
                    width: f.width,
                    height: f.height,
                    duration_ms: f.duration_ms,
                    captured_at_ms: f.captured_at_ms,
                    camera_make: f.camera_make,
                    camera_model: f.camera_model,
                    lens_model: f.lens_model,
                    gps_lat: f.gps_lat,
                    gps_lon: f.gps_lon,
                    orientation: f.orientation,
                    date_source: date_source.to_owned(),
                });
        }

        let mut buckets: Vec<MediaTimelineBucketDto> = by_month
            .into_iter()
            .rev()
            .map(|(month_key, mut items)| {
                items.sort_by_key(|item| {
                    std::cmp::Reverse(item.captured_at_ms.unwrap_or(item.mtime_ms))
                });
                MediaTimelineBucketDto { month_key, items }
            })
            .collect();
        // Ensure any "unknown" bucket sorts to the end cleanly.
        if let Some(pos) = buckets.iter().position(|b| b.month_key == "unknown") {
            let unknown = buckets.remove(pos);
            buckets.push(unknown);
        }
        Ok(buckets)
    }

    /// Persist untrusted (`FR-AI-07`) on-device OCR text and ML object labels into canonical
    /// SQLite `chunks` and immediately update Tantivy so queries like `"red car"` or `"invoice"`
    /// return real hits with `On-Device Label` / `OCR Text` badges (`Subphase 13.1.2`).
    pub fn persist_media_annotations(
        &mut self,
        file_id: u64,
        ocr_text: &str,
        labels: &[String],
    ) -> NexusResult<MediaAnnotationResultDto> {
        let mut file_ref = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let existing_hashes: std::collections::HashSet<Vec<u8>> = self
            .store
            .list_chunks_for_file(FileId(file_id))?
            .into_iter()
            .map(|c| c.span_hash)
            .collect();

        let mut ocr_chunks_added = 0usize;
        let mut label_chunks_added = 0usize;

        let clean_ocr: String = ocr_text
            .trim()
            .chars()
            .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
            .take(64 * 1024)
            .collect();
        if !clean_ocr.trim().is_empty() {
            let trimmed = clean_ocr.trim();
            let span_hash = nexus_crypto::sha256_bytes(trimmed.as_bytes());
            if !existing_hashes.contains(span_hash.as_slice()) {
                self.store.insert_chunk(
                    FileId(file_id),
                    "ocr",
                    r#"{"kind":"on_device_ocr","untrusted":true}"#,
                    Some(trimmed),
                    &span_hash,
                    1,
                )?;
                ocr_chunks_added = 1;
            }
        }

        let mut seen_labels = std::collections::HashSet::new();
        let mut clean_labels = Vec::new();
        let mut seen_colors = std::collections::HashSet::new();
        let mut clean_colors = Vec::new();
        for raw in labels {
            let cleaned: String = raw
                .trim()
                .chars()
                .filter(|c| !c.is_control())
                .take(48)
                .collect();
            let trimmed = cleaned.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(color_raw) = trimmed.strip_prefix("color:") {
                let color_clean = color_raw.trim().to_ascii_lowercase();
                if !color_clean.is_empty()
                    && seen_colors.insert(color_clean.clone())
                    && clean_colors.len() < 8
                {
                    clean_colors.push(color_clean);
                }
                continue;
            }
            if seen_labels.insert(trimmed.to_ascii_lowercase()) && clean_labels.len() < 32 {
                clean_labels.push(trimmed.to_owned());
            }
        }
        if !clean_labels.is_empty() {
            let joined = clean_labels.join(", ");
            let span_hash = nexus_crypto::sha256_bytes(format!("label:{joined}").as_bytes());
            if !existing_hashes.contains(span_hash.as_slice()) {
                self.store.insert_chunk(
                    FileId(file_id),
                    "image",
                    r#"{"kind":"on_device_label","untrusted":true}"#,
                    Some(&joined),
                    &span_hash,
                    1,
                )?;
                label_chunks_added += 1;
            }
        }
        if !clean_colors.is_empty() {
            let joined = clean_colors.join(", ");
            let span_hash = nexus_crypto::sha256_bytes(format!("color:{joined}").as_bytes());
            if !existing_hashes.contains(span_hash.as_slice()) {
                self.store.insert_chunk(
                    FileId(file_id),
                    "image",
                    r#"{"kind":"color_analysis","untrusted":true}"#,
                    Some(&joined),
                    &span_hash,
                    1,
                )?;
                label_chunks_added += 1;
            }
        }

        let mut search_updated = false;
        if (ocr_chunks_added > 0 || label_chunks_added > 0)
            && let Some(idx_ref) = &self.search_index
        {
            file_ref.tags = self.store.list_tags_for_file(FileId(file_id))?;
            let combined_body = self
                .store
                .list_chunks_for_file(FileId(file_id))?
                .into_iter()
                .filter_map(|c| c.text_excerpt)
                .collect::<Vec<_>>()
                .join("\n");
            idx_ref.upsert_document(&file_ref, &combined_body)?;
            search_updated = true;
        }

        Ok(MediaAnnotationResultDto {
            file_id,
            ocr_chunks_added,
            label_chunks_added,
            search_updated,
        })
    }

    /// Persist real pixel-derived dominant color labels (never filenames) into `chunks`
    /// with honest `locator_json: {"kind":"color_analysis","untrusted":true}`.
    pub fn persist_color_tags(
        &mut self,
        file_id: u64,
        colors: &[String],
    ) -> NexusResult<MediaAnnotationResultDto> {
        let tagged: Vec<String> = colors.iter().map(|c| format!("color:{c}")).collect();
        self.persist_media_annotations(file_id, "", &tagged)
    }

    /// Inspect audio/video header metadata, PCM16 WAV waveform peaks, and scene boundaries (`Subphase 3.2.2`).
    pub fn get_media_intelligence(&self, file_id: u64) -> NexusResult<MediaIntelligenceDto> {
        let file = self.store.get_file(FileId(file_id))?.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("file not found: {file_id}"),
                false,
            )
        })?;
        let root_path = self.canonical_root_path(&file.root_id.0)?;
        let abs = nexus_filesystem::resolve_within_root(&root_path, &file.rel_path)?;
        let ext = file.ext.to_ascii_lowercase();
        let lim = nexus_media::MediaLimits::default();
        let header = nexus_media::inspect_av_file_header(&abs, &lim)?;

        let mut note = header.note;
        let waveform_peaks = if ext == "wav" {
            extract_wav_pcm16_peaks(&abs, 48)
        } else {
            if header.media_kind == "audio" && note.is_none() {
                note = Some("Compressed audio waveform requires an optional decoder.".to_owned());
            }
            Vec::new()
        };
        if header.media_kind == "video" && note.is_none() {
            note = Some("Scene boundaries require decoded video keyframes.".to_owned());
        }

        Ok(MediaIntelligenceDto {
            file_id,
            ext,
            media_kind: header.media_kind,
            duration_ms: header.duration_ms,
            sample_rate_hz: header.sample_rate_hz,
            channels: header.channels,
            waveform_peaks,
            scene_boundaries: Vec::new(),
            note,
        })
    }

    fn require_search(&self) -> NexusResult<&NexusSearchIndex> {
        self.search_index.as_ref().ok_or_else(search_not_open_err)
    }
}

/// Serializable media item returned inside a [`MediaTimelineBucketDto`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaTimelineItemDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// Display filename.
    pub display_name: String,
    /// Root-relative path.
    pub rel_path: String,
    /// Owning storage root ID.
    pub root_id: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Canonical file size in bytes.
    pub size_bytes: u64,
    /// Modification timestamp (Unix ms).
    pub mtime_ms: i64,
    /// Image width in pixels when cached in SQLite.
    pub width: Option<u32>,
    /// Image height in pixels when cached in SQLite.
    pub height: Option<u32>,
    /// Audio/video duration in milliseconds when cached in SQLite.
    #[serde(default)]
    pub duration_ms: Option<u64>,
    /// Real EXIF capture timestamp (Unix ms) when present.
    #[serde(default)]
    pub captured_at_ms: Option<i64>,
    /// Camera manufacturer (`Make`) when present.
    #[serde(default)]
    pub camera_make: Option<String>,
    /// Camera model (`Model`) when present.
    #[serde(default)]
    pub camera_model: Option<String>,
    /// Lens model (`LensModel`) when present.
    #[serde(default)]
    pub lens_model: Option<String>,
    /// Signed decimal GPS latitude when present.
    #[serde(default)]
    pub gps_lat: Option<f64>,
    /// Signed decimal GPS longitude when present.
    #[serde(default)]
    pub gps_lon: Option<f64>,
    /// EXIF orientation (`1..=8`) when present.
    #[serde(default)]
    pub orientation: Option<u16>,
    /// Source of the timeline date (`"exif"` or `"mtime"`).
    pub date_source: String,
}

/// Summary returned by `persist_media_annotations` (`Subphase 13.1.2`).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaAnnotationResultDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// Number of newly inserted `"ocr"` chunks (0 if empty or duplicate).
    pub ocr_chunks_added: usize,
    /// Number of newly inserted `"label"` chunks (0 if empty or duplicate).
    pub label_chunks_added: usize,
    /// True when the Tantivy document was updated immediately.
    pub search_updated: bool,
}

/// Chronological `YYYY-MM` media bucket (`Subphase 3.2.1`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaTimelineBucketDto {
    /// Bucket key in `YYYY-MM` UTC format (or `"unknown"` when timestamp unavailable).
    pub month_key: String,
    /// Items ordered newest-first inside the bucket.
    pub items: Vec<MediaTimelineItemDto>,
}

/// Timestamped video scene boundary (`Subphase 3.2.2`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SceneBoundaryDto {
    /// Inclusive start timestamp in milliseconds.
    pub start_ms: u64,
    /// Exclusive end timestamp in milliseconds.
    pub end_ms: u64,
}

/// Audio/video intelligence summary returned by [`EngineSession::get_media_intelligence`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MediaIntelligenceDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Coarse media kind (`audio`, `video`, or `other`).
    pub media_kind: String,
    /// Container duration in milliseconds when parsed safely.
    pub duration_ms: Option<u64>,
    /// Audio sample rate in Hz when parsed safely.
    pub sample_rate_hz: Option<u32>,
    /// Audio channel count when parsed safely.
    pub channels: Option<u16>,
    /// Normalized waveform peaks (`0.0..=1.0`); empty when compressed/unavailable.
    pub waveform_peaks: Vec<f32>,
    /// Video scene boundaries; empty honestly when no decoder frames are indexed.
    pub scene_boundaries: Vec<SceneBoundaryDto>,
    /// Honest note describing unavailable decoded features.
    pub note: Option<String>,
}

/// Serializable thumbnail descriptor returned by [`EngineSession::get_or_generate_thumbnail`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThumbnailDto {
    /// Canonical file ID.
    pub file_id: u64,
    /// Deterministic 24-hex-char SHA-256 cache key.
    pub cache_key: String,
    /// Absolute target `.png` path inside the local thumbnail cache dir.
    pub cache_path: String,
    /// Original file absolute path (never moved or mutated).
    pub source_path: String,
    /// Resolution strategy (`cached`, `image_source`, `pdf_client_render`, `video_metadata_poster`, `unavailable`).
    pub kind: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Clamped max edge length in pixels.
    pub max_px: u32,
    /// Verified image width when available.
    pub width: Option<u32>,
    /// Verified image height when available.
    pub height: Option<u32>,
    /// Parsed video duration in ms when available.
    pub duration_ms: Option<u64>,
    /// Honest diagnostic note for fallback kinds.
    pub note: Option<String>,
}

fn search_not_open_err() -> NexusError {
    NexusError::new(
        NexusErrorCode::InvalidArgument,
        "search index is not open; call open_search_dir or open_search_in_ram first",
        false,
    )
}

fn bytes_to_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

/// Pure-safe Gregorian UTC `YYYY-MM` formatter using Howard Hinnant's civil-from-days algorithm.
fn epoch_ms_to_year_month(mtime_ms: i64) -> String {
    if mtime_ms <= 0 {
        return "unknown".to_owned();
    }
    let days = mtime_ms.div_euclid(86_400_000);
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64; // [0, 146096]
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365; // [0, 399]
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100); // [0, 365]
    let mp = (5 * doy + 2) / 153; // [0, 11]
    let m = if mp < 10 { mp + 3 } else { mp - 9 }; // [1, 12]
    let year = if m <= 2 { y + 1 } else { y };
    format!("{year:04}-{m:02}")
}

/// Bounded PCM16 WAV peak extractor (reads at most 2 MiB, zero `unsafe`, zero GPL codecs).
fn extract_wav_pcm16_peaks(path: &Path, bins: usize) -> Vec<f32> {
    use std::io::Read;
    const MAX_SCAN_BYTES: usize = 2 * 1024 * 1024;
    let Ok(f) = std::fs::File::open(path) else {
        return Vec::new();
    };
    let mut buf = Vec::new();
    if f.take(MAX_SCAN_BYTES as u64).read_to_end(&mut buf).is_err() {
        return Vec::new();
    }
    if buf.len() < 44 || &buf[0..4] != b"RIFF" || &buf[8..12] != b"WAVE" {
        return Vec::new();
    }
    let mut pos = 12usize;
    let mut bits_per_sample: u16 = 0;
    let mut audio_format: u16 = 0;
    let mut data_slice: Option<&[u8]> = None;
    while pos + 8 <= buf.len() {
        let id = &buf[pos..pos + 4];
        let size =
            u32::from_le_bytes([buf[pos + 4], buf[pos + 5], buf[pos + 6], buf[pos + 7]]) as usize;
        let payload_start = pos + 8;
        let payload_end = payload_start.saturating_add(size).min(buf.len());
        if id == b"fmt " && payload_end - payload_start >= 16 {
            audio_format = u16::from_le_bytes([buf[payload_start], buf[payload_start + 1]]);
            bits_per_sample =
                u16::from_le_bytes([buf[payload_start + 14], buf[payload_start + 15]]);
        } else if id == b"data" {
            data_slice = Some(&buf[payload_start..payload_end]);
            break;
        }
        pos = payload_start.saturating_add(size).saturating_add(size % 2);
    }
    if audio_format != 1 || bits_per_sample != 16 {
        return Vec::new();
    }
    let Some(data) = data_slice else {
        return Vec::new();
    };
    let samples: Vec<f32> = data
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| f32::from(i16::from_le_bytes(*c)) / 32_768.0)
        .collect();
    if samples.is_empty() {
        return Vec::new();
    }
    nexus_media::compute_waveform_peaks(&samples, bins)
}
