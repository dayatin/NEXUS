//! Layer 5 `EngineSession` — Slice 2 (`S2-P2.2-02`):
//! Tantivy search & outbox sync, tags, manual/smart collections, exact duplicates, and safe text previews.

use crate::engine::{EngineSession, MAX_PAGE_LIMIT};
use nexus_documents::{ExtractionLimits, extract_text_document};
use nexus_domain::{CollectionKind, FileRef};
use nexus_kernel::{CancelToken, FileId, NexusError, NexusErrorCode, NexusResult, RootId};
use nexus_search::{
    FacetBucket, NexusSearchIndex, OutboxSyncStats, SearchFacets, SearchHit, SearchHitRich,
    SearchPage, SearchQuery,
};
use nexus_storage::collections::{CollectionRecord, SmartCollectionRule};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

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
    /// Plain-text UTF-8 excerpt (untrusted data).
    pub snippet: Option<String>,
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
            snippet: h.snippet,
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

    /// Drain pending `search_outbox` entries from canonical SQLite into Tantivy.
    pub fn sync_search_outbox(&mut self, batch_limit: usize) -> NexusResult<OutboxSyncDto> {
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
        if !matches!(ext.as_str(), "txt" | "md" | "markdown" | "csv" | "tsv") {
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
        if matches!(ext.as_str(), "txt" | "md" | "markdown" | "csv" | "tsv") {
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

    fn require_search(&self) -> NexusResult<&NexusSearchIndex> {
        self.search_index.as_ref().ok_or_else(search_not_open_err)
    }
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
