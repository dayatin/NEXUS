//! NEXUS Layer 2 module `filesystem` — safe path guards, discovery, and atomic writes.

pub mod atomic_ops;
pub mod discovery;
pub mod path_guard;
pub mod safe_ops;

pub use atomic_ops::{atomic_write_if_unchanged, file_mtime_ms};
pub use discovery::{
    DiscoveredEntry, DiscoveryOptions, DiscoveryReport, SkippedEntry, discover_root,
};
pub use path_guard::{resolve_within_root, validate_relative_path};
pub use safe_ops::{FileOpKind, FileOpRecord, safe_copy, safe_move, safe_rename};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "filesystem";

/// Architectural DAG layer (2 = filesystem/metadata/indexing).
pub const MODULE_LAYER: u8 = 2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "filesystem");
        assert_eq!(MODULE_LAYER, 2);
    }
}
