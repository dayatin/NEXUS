//! Format editing capability registry and binary-document editor traits (`FORMAT_MATRIX.md`).

use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};

/// Honest editing fidelity tier matching `docs/requirements/FORMAT_MATRIX.md`.
///
/// No format may be promoted to [`EditingTier::FullRoundTrip`] before P6.4 golden
/// round-trip verification passes (`FR-ED-03`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditingTier {
    /// Preview/extract only; no in-place modification.
    ReadOnly,
    /// Non-destructive annotations/overlays/page ops.
    Annotate,
    /// Structured content edits with documented formatting boundaries.
    StructuredEdit,
    /// Lossless/near-lossless round-trip verified by P6.4 golden fixtures.
    FullRoundTrip,
}

/// Honest status record for a document format family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatSupportInfo {
    /// Lowercase canonical format ID (e.g. `txt`, `md`, `csv`, `pdf`, `docx`, `odt`, `xlsx`).
    pub format_id: &'static str,
    /// Current verified capability tier right now.
    pub current_tier: EditingTier,
    /// Planned roadmap target tier (after P6.4 verification where applicable).
    pub target_tier: EditingTier,
    /// Honest limitation or safety note surfaced to users.
    pub note: &'static str,
}

/// Return the honest document format capability registry.
///
/// Only UTF-8 `txt`/`md`/`csv`/`tsv` are promoted to [`EditingTier::FullRoundTrip`]
/// following P6.4 golden byte-exact round-trip verification (`golden_roundtrip.rs`).
pub fn format_support_registry() -> &'static [FormatSupportInfo] {
    &[
        FormatSupportInfo {
            format_id: "txt",
            current_tier: EditingTier::FullRoundTrip,
            target_tier: EditingTier::FullRoundTrip,
            note: "UTF-8 BOM & LF/CRLF/Mixed verified in P6.4; non-UTF-8 legacy encodings rejected honestly.",
        },
        FormatSupportInfo {
            format_id: "md",
            current_tier: EditingTier::FullRoundTrip,
            target_tier: EditingTier::FullRoundTrip,
            note: "UTF-8 BOM, line endings & YAML frontmatter verified in P6.4; non-UTF-8 rejected honestly.",
        },
        FormatSupportInfo {
            format_id: "csv",
            current_tier: EditingTier::FullRoundTrip,
            target_tier: EditingTier::FullRoundTrip,
            note: "UTF-8 RFC-4180 quoting, leading zeros & formula guards verified in P6.4.",
        },
        FormatSupportInfo {
            format_id: "tsv",
            current_tier: EditingTier::FullRoundTrip,
            target_tier: EditingTier::FullRoundTrip,
            note: "UTF-8 tab-delimited quoting, leading zeros & formula guards verified in P6.4.",
        },
        FormatSupportInfo {
            format_id: "pdf",
            current_tier: EditingTier::ReadOnly,
            target_tier: EditingTier::Annotate,
            note: "PDFium/lopdf adapter deferred; AGPL MuPDF prohibited without override.",
        },
        FormatSupportInfo {
            format_id: "docx",
            current_tier: EditingTier::StructuredEdit,
            target_tier: EditingTier::StructuredEdit,
            note: "Stored & DEFLATE OOXML XML text patching active (flate2); VBA macros refused & layout untouched.",
        },
        FormatSupportInfo {
            format_id: "odt",
            current_tier: EditingTier::StructuredEdit,
            target_tier: EditingTier::StructuredEdit,
            note: "Stored & DEFLATE ODF content.xml text patching active (flate2); external link auto-fetch disabled.",
        },
        FormatSupportInfo {
            format_id: "xlsx",
            current_tier: EditingTier::StructuredEdit,
            target_tier: EditingTier::StructuredEdit,
            note: "Stored & DEFLATE OOXML sharedStrings/sheet1 text patching active (flate2); formulas/DDE/macros never executed.",
        },
    ]
}

/// Provider-neutral trait for future binary-document format editors (PDF/DOCX/ODT/XLSX).
pub trait DocumentFormatEditor: Send + Sync {
    /// Lowercase format ID served by this adapter.
    fn format_id(&self) -> &str;

    /// Honest currently supported editing tier.
    fn current_tier(&self) -> EditingTier;

    /// Apply a format-specific patch payload to raw bytes, returning updated bytes.
    fn apply_patch(
        &self,
        original_bytes: &[u8],
        patch_json: &str,
        cancel: &CancelToken,
    ) -> NexusResult<Vec<u8>>;
}

/// Honest fallback adapter for binary document formats whose native/pure-Rust engines are not installed.
#[derive(Clone, Debug)]
pub struct UnavailableFormatEditor {
    format_id: String,
    reason: String,
}

impl UnavailableFormatEditor {
    /// Construct an unavailable format editor with an explicit diagnostic reason.
    pub fn new(format_id: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            format_id: format_id.into(),
            reason: reason.into(),
        }
    }
}

impl DocumentFormatEditor for UnavailableFormatEditor {
    fn format_id(&self) -> &str {
        &self.format_id
    }

    fn current_tier(&self) -> EditingTier {
        EditingTier::ReadOnly
    }

    fn apply_patch(
        &self,
        _original_bytes: &[u8],
        _patch_json: &str,
        cancel: &CancelToken,
    ) -> NexusResult<Vec<u8>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "format edit cancelled",
                false,
            ));
        }
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!(
                "editing engine for '{}' is not available: {}",
                self.format_id, self.reason
            ),
            false,
        ))
    }
}
