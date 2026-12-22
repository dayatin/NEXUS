//! Pure-safe bounded PDF header sanity & metadata inspector (`S4-P4.2-01`).
//!
//! Zero external PDF engine, zero `unsafe`, never executes JS/actions inside PDFs (`FR-AI-07`).
//! Explicitly marks page counts as heuristic (`is_page_count_exact = false`) and full rendering
//! as unavailable until an SPDX-clean PDF backend is integrated in Phase `P4.3`.

use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Maximum bytes scanned from a PDF for header/encryption/page-count heuristics (2 MiB).
pub const MAX_PDF_HEADER_SCAN_BYTES: usize = 2 * 1024 * 1024;

/// Honest lightweight PDF preview metadata (does not decode compressed streams or render pages).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdfHeaderInfo {
    /// Detected PDF version (e.g. `"1.7"`, `"2.0"`).
    pub version: String,
    /// True if `/Encrypt` dictionary token was observed in scanned bytes.
    pub encrypted_hint: bool,
    /// Heuristic count of `/Type /Page` (excluding `/Type /Pages`) in scanned bytes.
    pub estimated_pages: usize,
    /// Always `false` until a real SPDX-clean PDF parser is wired in `P4.3`.
    pub is_page_count_exact: bool,
    /// True if file size exceeded [`MAX_PDF_HEADER_SCAN_BYTES`].
    pub truncated: bool,
    /// Honest capability note.
    pub note: String,
}

/// Inspect bounded raw PDF bytes without executing embedded JavaScript or actions.
pub fn parse_pdf_header(bytes: &[u8], total_file_bytes: u64) -> NexusResult<PdfHeaderInfo> {
    if bytes.len() < 8 || !bytes.starts_with(b"%PDF-") {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "missing %PDF- header signature",
            false,
        ));
    }
    let version_end = bytes[5..]
        .iter()
        .position(|&c| c == b'\r' || c == b'\n' || c == b' ' || c == b'\t')
        .map(|off| (5 + off).min(16))
        .unwrap_or(bytes.len().min(12));
    let version = String::from_utf8_lossy(&bytes[5..version_end])
        .trim()
        .to_owned();
    let encrypted_hint = find_subslice(bytes, b"/Encrypt");
    let estimated_pages = count_page_tokens(bytes);
    let truncated = total_file_bytes > bytes.len() as u64;

    Ok(PdfHeaderInfo {
        version,
        encrypted_hint,
        estimated_pages,
        is_page_count_exact: false,
        truncated,
        note: "Header preview only; full PDF text/table extraction and rendering require an SPDX-clean PDF backend (Stage 4 P4.3).".to_owned(),
    })
}

/// Read up to [`MAX_PDF_HEADER_SCAN_BYTES`] from `path` safely and return [`PdfHeaderInfo`].
pub fn inspect_pdf_file_header(path: &Path) -> NexusResult<PdfHeaderInfo> {
    let file = File::open(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else {
            NexusErrorCode::NotFound
        };
        NexusError::new(code, format!("cannot open PDF: {e}"), false)
    })?;
    let total = file
        .metadata()
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?
        .len();
    let to_read = total.min(MAX_PDF_HEADER_SCAN_BYTES as u64) as usize;
    let mut buf = Vec::with_capacity(to_read.min(64 * 1024));
    file.take(MAX_PDF_HEADER_SCAN_BYTES as u64)
        .read_to_end(&mut buf)
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
    parse_pdf_header(&buf, total)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

fn count_page_tokens(bytes: &[u8]) -> usize {
    const NEEDLE: &[u8] = b"/Type";
    let mut count = 0usize;
    let mut i = 0usize;
    while i + NEEDLE.len() < bytes.len() {
        if &bytes[i..i + NEEDLE.len()] == NEEDLE {
            let mut j = i + NEEDLE.len();
            while j < bytes.len() && matches!(bytes[j], b' ' | b'\t' | b'\r' | b'\n') {
                j += 1;
            }
            if bytes[j..].starts_with(b"/Page") {
                let after = j + 5;
                let next_byte = bytes.get(after).copied().unwrap_or(b' ');
                // Exclude "/Pages" and any longer identifier starting with "/Page".
                if !next_byte.is_ascii_alphanumeric() {
                    count += 1;
                }
                i = after;
                continue;
            }
        }
        i += 1;
    }
    count
}
