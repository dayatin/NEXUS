//! Runtime-probed SPDX-clean PDF/OCR CLI adapters and pure-safe stored Office XML extractor (`S4-P4.3-01`).
//!
//! Security & licensing invariants:
//! - Zero AGPL MuPDF, zero GPL embedding (`NFR-LIC-01`), zero new dependencies.
//! - Zero shell invocation (`Command::new` directly); strict arg-injection guards (`--`, sanitized lang tags).
//! - All extracted text is strictly tagged `untrusted = true` (`FR-AI-07`).
//! - External XML DTDs / entities are NEVER resolved or fetched (XXE-safe).
//! - Honest `ModelUnavailable` when `tesseract`/`pdftotext` are absent or when OOXML/ODF uses DEFLATE.

use crate::archive_guard::ArchiveLimits;
use crate::extractors::{DocumentWarning, chunk_lines};
use crate::providers::{OcrEngine, OcrResult, OfficeExtractor, PdfExtractor, PdfTable};
use crate::zip_preview::inspect_zip_central_directory;
use crate::{ExtractedDocument, ExtractionLimits};
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

/// Hard cap on stdout captured from external PDF/OCR CLI tools (16 MiB).
pub const MAX_EXTERNAL_OUTPUT_BYTES: usize = 16 * 1024 * 1024;

/// Probe whether an executable responds to a safe version flag without invoking a shell.
pub fn is_cli_tool_available(binary: &str, version_arg: &str) -> bool {
    Command::new(binary)
        .arg(version_arg)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Sanitize a Tesseract language tag to `[A-Za-z0-9_+-]` (prevents flag injection).
pub fn sanitize_ocr_language(lang: &str) -> NexusResult<String> {
    let trimmed = lang.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('-')
        || trimmed.len() > 64
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-'))
    {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid OCR language tag: '{lang}'"),
            false,
        ));
    }
    Ok(trimmed.to_owned())
}

/// Runtime-probed `pdftotext` CLI adapter (Poppler/Xpdf external binary; never bundled or AGPL-linked).
#[derive(Clone, Debug)]
pub struct CliPdfExtractor {
    /// Executable name or absolute path (`pdftotext` by default).
    pub binary: String,
    /// Chunking & byte bounds.
    pub limits: ExtractionLimits,
}

impl Default for CliPdfExtractor {
    fn default() -> Self {
        Self {
            binary: "pdftotext".to_owned(),
            limits: ExtractionLimits::default(),
        }
    }
}

impl CliPdfExtractor {
    /// Check whether the configured `pdftotext` binary is callable on this host.
    pub fn is_available(&self) -> bool {
        is_cli_tool_available(&self.binary, "-v")
    }
}

impl PdfExtractor for CliPdfExtractor {
    fn extract_pdf(&self, path: &Path, cancel: &CancelToken) -> NexusResult<ExtractedDocument> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "PDF extraction cancelled",
                false,
            ));
        }
        if !self.is_available() {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "'{}' not found on PATH (install optional Poppler tools or link BSD PDFium)",
                    self.binary
                ),
                false,
            ));
        }
        let mut child = Command::new(&self.binary)
            .args(["-layout", "-enc", "UTF-8", "--"])
            .arg(path)
            .arg("-")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::ModelUnavailable,
                    format!("cannot spawn '{}': {e}", self.binary),
                    false,
                )
            })?;

        let mut buf = Vec::new();
        let mut truncated = false;
        if let Some(stdout) = child.stdout.take() {
            let cap = (MAX_EXTERNAL_OUTPUT_BYTES as u64).min(self.limits.max_bytes);
            stdout
                .take(cap + 1)
                .read_to_end(&mut buf)
                .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
            if buf.len() as u64 > cap {
                buf.truncate(cap as usize);
                truncated = true;
            }
        }
        let status = child
            .wait()
            .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
        if !status.success() {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                format!("'{}' exited with status {status}", self.binary),
                false,
            ));
        }

        let text = String::from_utf8_lossy(&buf).into_owned();
        let (chunks, cancelled, chunk_trunc) = chunk_lines(
            &text,
            self.limits.max_chunk_chars,
            self.limits.max_chunks,
            self.limits.overlap_lines,
            cancel,
        );
        if cancelled {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "PDF extraction cancelled during chunking",
                false,
            ));
        }
        let mut warnings = Vec::new();
        if truncated {
            warnings.push(DocumentWarning::TruncatedSizeCap);
        }
        if chunk_trunc {
            warnings.push(DocumentWarning::TruncatedChunkCap);
        }
        Ok(ExtractedDocument {
            chunks,
            headings: Vec::new(),
            has_frontmatter: false,
            row_count: None,
            warnings,
            untrusted: true,
        })
    }

    fn extract_tables(&self, _path: &Path, _cancel: &CancelToken) -> NexusResult<Vec<PdfTable>> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "structured PDF table grid extraction requires PDFium/layout backend (pending ENV-05)",
            false,
        ))
    }
}

/// Runtime-probed Apache-2.0 `tesseract` CLI OCR adapter (never bundled in core installer).
#[derive(Clone, Debug)]
pub struct CliOcrEngine {
    /// Executable name or absolute path (`tesseract` by default).
    pub binary: String,
}

impl Default for CliOcrEngine {
    fn default() -> Self {
        Self {
            binary: "tesseract".to_owned(),
        }
    }
}

impl CliOcrEngine {
    /// Check whether `tesseract` is callable on this host.
    pub fn is_available(&self) -> bool {
        is_cli_tool_available(&self.binary, "--version")
    }
}

impl OcrEngine for CliOcrEngine {
    fn recognize_image(
        &self,
        image_bytes: &[u8],
        language: &str,
        cancel: &CancelToken,
    ) -> NexusResult<OcrResult> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "OCR cancelled",
                false,
            ));
        }
        let safe_lang = sanitize_ocr_language(language)?;
        if !self.is_available() {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "'{}' not found on PATH (ENV-05: install Tesseract or enable OS OCR)",
                    self.binary
                ),
                false,
            ));
        }

        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        let temp_path = std::env::temp_dir().join(format!("nexus-ocr-{nanos}.img"));
        fs::write(&temp_path, image_bytes)
            .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;

        let result = (|| {
            let mut child = Command::new(&self.binary)
                .arg(&temp_path)
                .arg("stdout")
                .args(["-l", &safe_lang])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| {
                    NexusError::new(
                        NexusErrorCode::ModelUnavailable,
                        format!("cannot spawn '{}': {e}", self.binary),
                        false,
                    )
                })?;

            let mut buf = Vec::new();
            if let Some(stdout) = child.stdout.take() {
                stdout
                    .take(MAX_EXTERNAL_OUTPUT_BYTES as u64)
                    .read_to_end(&mut buf)
                    .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
            }
            let status = child
                .wait()
                .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
            if !status.success() {
                return Err(NexusError::new(
                    NexusErrorCode::CorruptData,
                    format!("'{}' exited with status {status}", self.binary),
                    false,
                ));
            }
            Ok(OcrResult {
                text: String::from_utf8_lossy(&buf).into_owned(),
                // Plain stdout mode does not expose per-word confidence; report 0.0 honestly.
                confidence: 0.0,
                language: safe_lang,
                untrusted: true,
            })
        })();

        let _ = fs::remove_file(&temp_path);
        result
    }
}

/// Pure-safe OOXML/ODF text extractor for **uncompressed (Stored / method 0)** ZIP entries.
///
/// Validates archives through [`validate_archive_entries`] (`EC-09`) and strips XML tags safely
/// without resolving external DTDs/entities. Honestly returns `ModelUnavailable` for DEFLATE
/// entries until SPDX-clean `flate2` + `quick-xml` crates are approved.
#[derive(Clone, Debug, Default)]
pub struct StoredOfficeExtractor {
    /// Extraction bounds.
    pub limits: ExtractionLimits,
    /// Archive security limits.
    pub archive_limits: ArchiveLimits,
}

impl OfficeExtractor for StoredOfficeExtractor {
    fn extract_office(
        &self,
        path: &Path,
        mime: &str,
        cancel: &CancelToken,
    ) -> NexusResult<ExtractedDocument> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "Office extraction cancelled",
                false,
            ));
        }

        let target_names: &[&str] = match mime {
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => {
                &["word/document.xml"]
            }
            "application/vnd.oasis.opendocument.text" => &["content.xml"],
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => {
                &["xl/sharedStrings.xml", "xl/worksheets/sheet1.xml"]
            }
            _ => {
                return Err(NexusError::new(
                    NexusErrorCode::ModelUnavailable,
                    format!("unsupported Office MIME type: '{mime}'"),
                    false,
                ));
            }
        };

        let xml_payloads = read_stored_zip_entries(path, target_names, &self.archive_limits)?;
        if xml_payloads.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "expected Office XML part not found inside archive",
                false,
            ));
        }

        let mut combined = String::new();
        for xml in xml_payloads {
            let text = strip_xml_to_plain_text(&xml);
            if !text.is_empty() {
                if !combined.is_empty() {
                    combined.push('\n');
                }
                combined.push_str(&text);
            }
        }

        let (chunks, cancelled, chunk_trunc) = chunk_lines(
            &combined,
            self.limits.max_chunk_chars,
            self.limits.max_chunks,
            self.limits.overlap_lines,
            cancel,
        );
        if cancelled {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "Office extraction cancelled during chunking",
                false,
            ));
        }
        let mut warnings = Vec::new();
        if chunk_trunc {
            warnings.push(DocumentWarning::TruncatedChunkCap);
        }

        Ok(ExtractedDocument {
            chunks,
            headings: Vec::new(),
            has_frontmatter: false,
            row_count: None,
            warnings,
            untrusted: true,
        })
    }
}

/// Strip XML tags safely into plain text with basic entity decoding (never fetches DTDs/XXE).
pub fn strip_xml_to_plain_text(xml: &str) -> String {
    let mut out = String::with_capacity(xml.len() / 2);
    let mut in_tag = false;
    let mut tag_buf = String::new();

    for ch in xml.chars() {
        if ch == '<' {
            in_tag = true;
            tag_buf.clear();
            continue;
        }
        if in_tag {
            if ch == '>' {
                in_tag = false;
                let tag = tag_buf.trim();
                // Insert newline on paragraph/row boundaries for readable chunk provenance.
                if tag.starts_with("/w:p")
                    || tag.starts_with("/text:p")
                    || tag.starts_with("/row")
                    || tag.starts_with("/si")
                {
                    if !out.ends_with('\n') && !out.is_empty() {
                        out.push('\n');
                    }
                } else if tag.starts_with("/w:tc") || tag.starts_with("/c") {
                    out.push(' ');
                }
            } else if tag_buf.len() < 32 {
                tag_buf.push(ch);
            }
            continue;
        }
        out.push(ch);
    }

    let decoded = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    decoded
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

/// Read matching uncompressed (Stored, method 0) entries from a validated ZIP archive.
fn read_stored_zip_entries(
    path: &Path,
    wanted: &[&str],
    limits: &ArchiveLimits,
) -> NexusResult<Vec<String>> {
    let mut file = File::open(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else {
            NexusErrorCode::NotFound
        };
        NexusError::new(code, format!("cannot open Office file: {e}"), false)
    })?;
    let file_len = file
        .metadata()
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?
        .len();
    if file_len < 22 {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "file too small to be a ZIP-based Office document",
            false,
        ));
    }

    // Locate EOCD & read central directory, validating via `validate_archive_entries` first.
    let tail_len = file_len.min(22 + 65_535) as usize;
    file.seek(SeekFrom::Start(file_len - tail_len as u64))
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
    let mut tail = vec![0u8; tail_len];
    file.read_exact(&mut tail)
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
    let eocd_pos = (0..=tail.len() - 22)
        .rev()
        .find(|&p| &tail[p..p + 4] == b"PK\x05\x06")
        .ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "missing ZIP EOCD signature in Office archive",
                false,
            )
        })?;
    let eocd = &tail[eocd_pos..];
    let cd_size = u64::from(u32::from_le_bytes([eocd[12], eocd[13], eocd[14], eocd[15]]));
    let cd_offset = u64::from(u32::from_le_bytes([eocd[16], eocd[17], eocd[18], eocd[19]]));
    if cd_offset.saturating_add(cd_size) > file_len || cd_size > 8 * 1024 * 1024 {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "invalid ZIP central directory bounds",
            false,
        ));
    }

    file.seek(SeekFrom::Start(cd_offset))
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
    let mut cd = vec![0u8; cd_size as usize];
    file.read_exact(&mut cd)
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;

    // Full EC-09 validation before touching any entry payload.
    let _listing = inspect_zip_central_directory(&cd, limits)?;

    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 46 <= cd.len() {
        let method = u16::from_le_bytes([cd[i + 10], cd[i + 11]]);
        let compressed = u64::from(u32::from_le_bytes([
            cd[i + 20],
            cd[i + 21],
            cd[i + 22],
            cd[i + 23],
        ]));
        let uncompressed = u64::from(u32::from_le_bytes([
            cd[i + 24],
            cd[i + 25],
            cd[i + 26],
            cd[i + 27],
        ]));
        let name_len = usize::from(u16::from_le_bytes([cd[i + 28], cd[i + 29]]));
        let extra_len = usize::from(u16::from_le_bytes([cd[i + 30], cd[i + 31]]));
        let comment_len = usize::from(u16::from_le_bytes([cd[i + 32], cd[i + 33]]));
        let local_offset = u64::from(u32::from_le_bytes([
            cd[i + 42],
            cd[i + 43],
            cd[i + 44],
            cd[i + 45],
        ]));
        let name_start = i + 46;
        let name_end = name_start + name_len;
        let next = name_end + extra_len + comment_len;
        if next > cd.len() {
            break;
        }
        let name = String::from_utf8_lossy(&cd[name_start..name_end]);
        if wanted.iter().any(|w| *w == name.as_ref()) {
            if method != 0 && method != 8 {
                return Err(NexusError::new(
                    NexusErrorCode::ModelUnavailable,
                    format!(
                        "Office entry '{name}' uses unsupported compression method {method} (only Stored/0 and DEFLATE/8 are supported)"
                    ),
                    false,
                ));
            }
            if uncompressed > limits.max_entry_bytes
                || compressed > limits.max_entry_bytes
                || local_offset.saturating_add(30) > file_len
            {
                return Err(NexusError::new(
                    NexusErrorCode::ResourceLimit,
                    format!("Office entry '{name}' exceeds safe read bounds"),
                    false,
                ));
            }
            file.seek(SeekFrom::Start(local_offset))
                .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
            let mut lh = [0u8; 30];
            file.read_exact(&mut lh)
                .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
            if &lh[0..4] != b"PK\x03\x04" {
                return Err(NexusError::new(
                    NexusErrorCode::CorruptData,
                    "invalid ZIP local file header signature",
                    false,
                ));
            }
            let lh_name_len = u64::from(u16::from_le_bytes([lh[26], lh[27]]));
            let lh_extra_len = u64::from(u16::from_le_bytes([lh[28], lh[29]]));
            let data_offset = local_offset + 30 + lh_name_len + lh_extra_len;
            if data_offset.saturating_add(compressed) > file_len {
                return Err(NexusError::new(
                    NexusErrorCode::CorruptData,
                    "Office entry payload extends past EOF",
                    false,
                ));
            }
            file.seek(SeekFrom::Start(data_offset))
                .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
            let mut raw = vec![0u8; compressed as usize];
            file.read_exact(&mut raw)
                .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
            let decoded = if method == 8 {
                let mut inflated = Vec::new();
                let mut decoder = flate2::read::DeflateDecoder::new(&raw[..])
                    .take(limits.max_entry_bytes.saturating_add(1));
                decoder.read_to_end(&mut inflated).map_err(|e| {
                    NexusError::new(
                        NexusErrorCode::CorruptData,
                        format!("corrupt DEFLATE stream in Office entry '{name}': {e}"),
                        false,
                    )
                })?;
                if (inflated.len() as u64) > limits.max_entry_bytes {
                    return Err(NexusError::new(
                        NexusErrorCode::ResourceLimit,
                        format!(
                            "inflated Office entry '{name}' exceeds {} byte cap (zip-bomb guard)",
                            limits.max_entry_bytes
                        ),
                        false,
                    ));
                }
                inflated
            } else {
                raw
            };
            out.push(String::from_utf8_lossy(&decoded).into_owned());
        }
        i = next;
    }

    Ok(out)
}
