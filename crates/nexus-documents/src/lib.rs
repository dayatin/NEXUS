//! NEXUS Layer 3 module `documents` — safe bounded document extraction & citation chunking.

pub mod adapters;
pub mod archive_guard;
pub mod expiry_radar;
pub mod extractors;
pub mod pdf_header;
pub mod providers;
pub mod zip_preview;

pub use adapters::{
    CliOcrEngine, CliPdfExtractor, MAX_EXTERNAL_OUTPUT_BYTES, StoredOfficeExtractor,
    is_cli_tool_available, sanitize_ocr_language, strip_xml_to_plain_text,
};

pub use archive_guard::{ArchiveEntryMeta, ArchiveLimits, validate_archive_entries};
pub use expiry_radar::{
    ExpiryFinding, MAX_EXPIRY_SCAN_LINES, MAX_FINDINGS_PER_DOC, extract_expiry_findings,
};
pub use extractors::{
    DocumentWarning, ExtractedChunk, HeadingEntry, chunk_lines, compute_span_hash,
    extract_markdown_structure, inspect_delimited, looks_binary,
};
pub use pdf_header::{
    MAX_PDF_HEADER_SCAN_BYTES, PdfHeaderInfo, inspect_pdf_file_header, parse_pdf_header,
};
pub use providers::{
    OcrEngine, OcrResult, OfficeExtractor, PdfExtractor, PdfTable, UnavailableBackend,
};
pub use zip_preview::{
    ArchiveEntrySummary, ArchiveListing, MAX_CD_READ_BYTES, MAX_PREVIEW_ENTRIES,
    inspect_zip_central_directory, inspect_zip_file,
};

use nexus_filesystem::resolve_within_root;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "documents";

/// Architectural DAG layer (3 = search/extractors/semantic).
pub const MODULE_LAYER: u8 = 3;

/// Hard extraction caps protecting memory/time against malformed or huge files (`EC-08`).
#[derive(Clone, Debug)]
pub struct ExtractionLimits {
    /// Maximum bytes read from a single document (default 16 MiB).
    pub max_bytes: u64,
    /// Maximum emitted chunks per document (default 2,000).
    pub max_chunks: usize,
    /// Maximum characters per chunk (default 1,200).
    pub max_chunk_chars: usize,
    /// Trailing lines overlapped between consecutive chunks (default 1).
    pub overlap_lines: usize,
}

impl Default for ExtractionLimits {
    fn default() -> Self {
        Self {
            max_bytes: 16 * 1024 * 1024,
            max_chunks: 2_000,
            max_chunk_chars: 1_200,
            overlap_lines: 1,
        }
    }
}

/// Extracted document structure, citation chunks, and security/truncation warnings.
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractedDocument {
    /// Citation-anchored text chunks (every chunk flagged `untrusted = true`).
    pub chunks: Vec<ExtractedChunk>,
    /// Markdown heading outline (empty for non-Markdown formats).
    pub headings: Vec<HeadingEntry>,
    /// Whether YAML frontmatter was detected.
    pub has_frontmatter: bool,
    /// Row count for CSV/TSV files.
    pub row_count: Option<usize>,
    /// Non-fatal security or truncation warnings.
    pub warnings: Vec<DocumentWarning>,
    /// Mandatory prompt-injection firewall flag (`FR-AI-07`).
    pub untrusted: bool,
}

/// Safely extract and chunk a TXT, Markdown, CSV, or TSV file inside `root`.
///
/// Rejects binary-spoofed files, enforces byte/chunk caps, honors `CancelToken`,
/// and never executes or mutates source content.
pub fn extract_text_document(
    root: &Path,
    rel_path: &str,
    mime: &str,
    limits: &ExtractionLimits,
    cancel: &CancelToken,
) -> NexusResult<ExtractedDocument> {
    if cancel.is_cancelled() {
        return Err(NexusError::new(
            NexusErrorCode::Cancelled,
            "document extraction cancelled",
            false,
        ));
    }
    let abs = resolve_within_root(root, rel_path)?;
    let file = File::open(&abs).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else {
            NexusErrorCode::NotFound
        };
        NexusError::new(code, format!("cannot open document: {e}"), false)
    })?;
    let meta = file.metadata().map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot read document metadata: {e}"),
            false,
        )
    })?;

    let mut warnings = Vec::new();
    let to_read = meta.len().min(limits.max_bytes);
    if meta.len() > limits.max_bytes {
        warnings.push(DocumentWarning::TruncatedSizeCap);
    }

    let mut raw = Vec::with_capacity(to_read as usize);
    file.take(to_read).read_to_end(&mut raw).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot read document body: {e}"),
            false,
        )
    })?;

    if looks_binary(&raw) {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "binary bytes detected in text document",
            false,
        ));
    }

    let text = String::from_utf8_lossy(&raw).into_owned();
    let (has_frontmatter, headings) = if mime == "text/markdown" {
        extract_markdown_structure(&text)
    } else {
        (false, Vec::new())
    };
    let row_count = match mime {
        "text/csv" => {
            let (rows, w) = inspect_delimited(&text, ',');
            warnings.extend(w);
            Some(rows)
        }
        "text/tab-separated-values" => {
            let (rows, w) = inspect_delimited(&text, '\t');
            warnings.extend(w);
            Some(rows)
        }
        _ => None,
    };

    let (chunks, cancelled, chunk_trunc) = chunk_lines(
        &text,
        limits.max_chunk_chars,
        limits.max_chunks,
        limits.overlap_lines,
        cancel,
    );
    if cancelled {
        return Err(NexusError::new(
            NexusErrorCode::Cancelled,
            "document extraction cancelled during chunking",
            false,
        ));
    }
    if chunk_trunc {
        warnings.push(DocumentWarning::TruncatedChunkCap);
    }

    Ok(ExtractedDocument {
        chunks,
        headings,
        has_frontmatter,
        row_count,
        warnings,
        untrusted: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "documents");
        assert_eq!(MODULE_LAYER, 3);
    }
}
