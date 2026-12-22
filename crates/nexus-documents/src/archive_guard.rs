//! Archive security validator protecting against zip-slip, symlinks, and zip-bombs (`EC-09`).

use nexus_filesystem::validate_relative_path;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

/// Hard archive inspection/extraction limits preventing resource exhaustion.
#[derive(Clone, Debug)]
pub struct ArchiveLimits {
    /// Maximum number of entries in an archive.
    pub max_entries: usize,
    /// Maximum uncompressed size of any single entry (default 256 MiB).
    pub max_entry_bytes: u64,
    /// Maximum combined uncompressed size across all entries (default 1 GiB).
    pub max_total_bytes: u64,
    /// Maximum allowed uncompressed/compressed ratio for entries >= 1 KB compressed.
    pub max_compression_ratio: u64,
    /// Maximum nested archive depth (e.g., `.zip` inside `.zip`).
    pub max_nesting_depth: usize,
}

impl Default for ArchiveLimits {
    fn default() -> Self {
        Self {
            max_entries: 10_000,
            max_entry_bytes: 256 * 1024 * 1024,
            max_total_bytes: 1024 * 1024 * 1024,
            max_compression_ratio: 100,
            max_nesting_depth: 2,
        }
    }
}

/// Metadata descriptor for a single entry inside an archive (ZIP, TAR, 7Z, OOXML, ODF).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveEntryMeta {
    /// Raw entry path as recorded in the archive header (untrusted).
    pub raw_name: String,
    /// Compressed byte size.
    pub compressed_bytes: u64,
    /// Declared uncompressed byte size.
    pub uncompressed_bytes: u64,
    /// Whether the entry is a symbolic/hard link.
    pub is_symlink: bool,
    /// Nesting level (`0` = top-level archive).
    pub nesting_depth: usize,
}

/// Validate all archive entries before inspecting or extracting any payload (`EC-09`).
pub fn validate_archive_entries(
    entries: &[ArchiveEntryMeta],
    limits: &ArchiveLimits,
) -> NexusResult<()> {
    if entries.len() > limits.max_entries {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!(
                "archive entry count {} exceeds limit {}",
                entries.len(),
                limits.max_entries
            ),
            false,
        ));
    }

    let mut total_uncompressed = 0u64;
    for entry in entries {
        if entry.is_symlink {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("archive symlink entry rejected: '{}'", entry.raw_name),
                false,
            ));
        }
        if entry.nesting_depth > limits.max_nesting_depth {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                format!(
                    "archive nesting depth {} exceeds limit {}",
                    entry.nesting_depth, limits.max_nesting_depth
                ),
                false,
            ));
        }
        // Reuse path_guard to block zip-slip (`..`), abs paths, drive letters, `\0`, reserved names.
        validate_relative_path(&entry.raw_name)?;

        if entry.uncompressed_bytes > limits.max_entry_bytes {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                format!(
                    "archive entry '{}' uncompressed size {} exceeds limit {}",
                    entry.raw_name, entry.uncompressed_bytes, limits.max_entry_bytes
                ),
                false,
            ));
        }

        if entry.compressed_bytes >= 1024 {
            let ratio = entry.uncompressed_bytes / entry.compressed_bytes;
            if ratio > limits.max_compression_ratio {
                return Err(NexusError::new(
                    NexusErrorCode::CorruptData,
                    format!(
                        "suspected zip-bomb: entry '{}' ratio {ratio}x exceeds {}x",
                        entry.raw_name, limits.max_compression_ratio
                    ),
                    false,
                ));
            }
        } else if entry.compressed_bytes == 0 && entry.uncompressed_bytes > 1024 * 1024 {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                format!(
                    "suspected zip-bomb: zero compressed bytes expanding to {}",
                    entry.uncompressed_bytes
                ),
                false,
            ));
        }

        total_uncompressed = total_uncompressed
            .checked_add(entry.uncompressed_bytes)
            .ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::ResourceLimit,
                    "archive total uncompressed size overflow",
                    false,
                )
            })?;
        if total_uncompressed > limits.max_total_bytes {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                format!(
                    "archive total size {total_uncompressed} exceeds limit {}",
                    limits.max_total_bytes
                ),
                false,
            ));
        }
    }
    Ok(())
}
