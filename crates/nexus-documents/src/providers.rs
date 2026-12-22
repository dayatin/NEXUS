//! Provider-neutral PDF, Office (DOCX/ODT/XLSX), and OCR backend traits (`ADR-005`).

use crate::ExtractedDocument;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::path::Path;

/// Extracted structured table with 1-based page provenance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PdfTable {
    /// 1-based page number.
    pub page: u32,
    /// Table rows and cells (untrusted text).
    pub rows: Vec<Vec<String>>,
}

/// Output from a local or opt-in OCR engine (always tagged `untrusted = true`).
#[derive(Clone, Debug, PartialEq)]
pub struct OcrResult {
    /// Recognized text (untrusted).
    pub text: String,
    /// Engine confidence in `[0.0, 1.0]`.
    pub confidence: f32,
    /// BCP-47 / ISO language tag used.
    pub language: String,
    /// Mandatory prompt-injection firewall marker (`FR-AI-07`).
    pub untrusted: bool,
}

/// Provider-neutral PDF extractor (e.g., PDFium BSD-style or `lopdf` — NEVER AGPL MuPDF).
pub trait PdfExtractor: Send + Sync {
    /// Extract text chunks and structure from a PDF file.
    fn extract_pdf(&self, path: &Path, cancel: &CancelToken) -> NexusResult<ExtractedDocument>;
    /// Extract detected tabular grids from a PDF file.
    fn extract_tables(&self, path: &Path, cancel: &CancelToken) -> NexusResult<Vec<PdfTable>>;
}

/// Provider-neutral Office extractor (DOCX / ODT / XLSX).
pub trait OfficeExtractor: Send + Sync {
    /// Extract text chunks and metadata from a DOCX, ODT, or XLSX file.
    fn extract_office(
        &self,
        path: &Path,
        mime: &str,
        cancel: &CancelToken,
    ) -> NexusResult<ExtractedDocument>;
}

/// Provider-neutral local OCR engine (e.g., OS Vision / Windows OCR / ONNX / Tesseract).
pub trait OcrEngine: Send + Sync {
    /// Recognize text from an image buffer or rendered page bytes.
    fn recognize_image(
        &self,
        image_bytes: &[u8],
        language: &str,
        cancel: &CancelToken,
    ) -> NexusResult<OcrResult>;
}

/// Honest baseline implementation used when optional PDF/Office/OCR backends are not configured.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableBackend;

impl PdfExtractor for UnavailableBackend {
    fn extract_pdf(&self, _path: &Path, _cancel: &CancelToken) -> NexusResult<ExtractedDocument> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "PDF extraction backend not configured (PDFium/lopdf optional module)",
            false,
        ))
    }

    fn extract_tables(&self, _path: &Path, _cancel: &CancelToken) -> NexusResult<Vec<PdfTable>> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "PDF table extraction backend not configured",
            false,
        ))
    }
}

impl OfficeExtractor for UnavailableBackend {
    fn extract_office(
        &self,
        _path: &Path,
        _mime: &str,
        _cancel: &CancelToken,
    ) -> NexusResult<ExtractedDocument> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "Office extraction backend not configured (DOCX/ODT/XLSX optional module)",
            false,
        ))
    }
}

impl OcrEngine for UnavailableBackend {
    fn recognize_image(
        &self,
        _image_bytes: &[u8],
        _language: &str,
        _cancel: &CancelToken,
    ) -> NexusResult<OcrResult> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "OCR engine not installed or configured",
            false,
        ))
    }
}
