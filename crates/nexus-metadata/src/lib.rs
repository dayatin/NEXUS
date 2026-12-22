//! NEXUS Layer 2 module `metadata` — magic-byte MIME sniffing & streaming SHA-256 hashing.

pub mod hash;
pub mod mime;

pub use hash::{read_header, sha256_file};
pub use mime::detect_mime;

use nexus_filesystem::resolve_within_root;
use nexus_kernel::{CancelToken, NexusResult};
use std::path::Path;

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "metadata";

/// Architectural DAG layer (2 = filesystem/metadata/indexing).
pub const MODULE_LAYER: u8 = 2;

/// Extracted lightweight metadata for a discovered file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExtractedMetadata {
    /// Detected MIME type (magic bytes preferred over extension).
    pub mime: String,
    /// Optional SHA-256 content hash (`None` if skipped or not requested).
    pub sha256: Option<[u8; 32]>,
}

/// Safely inspect a file inside `root` without mutating or executing it.
pub fn extract_basic_metadata(
    root: &Path,
    rel_path: &str,
    ext: &str,
    compute_hash: bool,
    cancel: &CancelToken,
) -> NexusResult<ExtractedMetadata> {
    let abs = resolve_within_root(root, rel_path)?;
    let header = read_header(&abs, 64)?;
    let mime = detect_mime(&header, ext).to_string();
    let sha256 = if compute_hash {
        Some(sha256_file(&abs, cancel)?)
    } else {
        None
    };
    Ok(ExtractedMetadata { mime, sha256 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "metadata");
        assert_eq!(MODULE_LAYER, 2);
    }

    #[test]
    fn magic_bytes_override_misnamed_extensions() {
        assert_eq!(detect_mime(b"\x89PNG\r\n\x1a\nxxxx", "bin"), "image/png");
        assert_eq!(detect_mime(b"%PDF-1.7\n", "txt"), "application/pdf");
        assert_eq!(
            detect_mime(b"PK\x03\x04rest", "xlsx"),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
        );
        assert_eq!(detect_mime(b"plain text", "md"), "text/markdown");
    }
}
