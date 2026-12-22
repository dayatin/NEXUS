//! Pure-safe bounded ZIP central-directory listing preview (`S4-P4.2-02`, zero deps, no extraction).
//!
//! Validates every entry strictly through [`validate_archive_entries`] (`EC-09`):
//! blocks zip-slip (`../`), absolute paths, drive letters, symlinks, entry-count bombs, and
//! excessive decompression ratios without ever writing or extracting untrusted payloads.

use crate::archive_guard::{ArchiveEntryMeta, ArchiveLimits, validate_archive_entries};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Maximum bytes scanned from tail for End-Of-Central-Directory (22 + 65,535 max comment).
const MAX_EOCD_SCAN: usize = 22 + 65_535;

/// Maximum central directory bytes read into memory (8 MiB).
pub const MAX_CD_READ_BYTES: u64 = 8 * 1024 * 1024;

/// Maximum preview entries returned to the caller.
pub const MAX_PREVIEW_ENTRIES: usize = 500;

/// Safe summary of a single entry inside a ZIP archive (never extracted).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveEntrySummary {
    /// Validated root-relative entry path.
    pub path: String,
    /// Compressed byte size.
    pub compressed_bytes: u64,
    /// Declared uncompressed byte size.
    pub uncompressed_bytes: u64,
    /// True if entry represents a directory.
    pub is_dir: bool,
}

/// Safe ZIP central-directory inspection result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArchiveListing {
    /// Archive container format (`zip`).
    pub format: String,
    /// Total validated entries present in the central directory.
    pub total_entries: usize,
    /// Sum of declared uncompressed sizes across all entries.
    pub total_uncompressed_bytes: u64,
    /// Bounded preview slice of validated entries (at most [`MAX_PREVIEW_ENTRIES`]).
    pub entries: Vec<ArchiveEntrySummary>,
    /// True when `entries` was truncated at [`MAX_PREVIEW_ENTRIES`].
    pub truncated: bool,
}

/// Parse ZIP central directory bytes and enforce [`validate_archive_entries`] (`EC-09`).
pub fn inspect_zip_central_directory(
    cd_bytes: &[u8],
    limits: &ArchiveLimits,
) -> NexusResult<ArchiveListing> {
    let mut i = 0usize;
    let mut metas = Vec::new();
    let mut is_dirs = Vec::new();

    while i < cd_bytes.len() {
        if i + 46 > cd_bytes.len() || &cd_bytes[i..i + 4] != b"PK\x01\x02" {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "invalid ZIP central directory entry signature",
                false,
            ));
        }
        let version_made_by = u16::from_le_bytes([cd_bytes[i + 4], cd_bytes[i + 5]]);
        let compressed = u64::from(u32::from_le_bytes([
            cd_bytes[i + 20],
            cd_bytes[i + 21],
            cd_bytes[i + 22],
            cd_bytes[i + 23],
        ]));
        let uncompressed = u64::from(u32::from_le_bytes([
            cd_bytes[i + 24],
            cd_bytes[i + 25],
            cd_bytes[i + 26],
            cd_bytes[i + 27],
        ]));
        let name_len = usize::from(u16::from_le_bytes([cd_bytes[i + 28], cd_bytes[i + 29]]));
        let extra_len = usize::from(u16::from_le_bytes([cd_bytes[i + 30], cd_bytes[i + 31]]));
        let comment_len = usize::from(u16::from_le_bytes([cd_bytes[i + 32], cd_bytes[i + 33]]));
        let ext_attrs = u32::from_le_bytes([
            cd_bytes[i + 38],
            cd_bytes[i + 39],
            cd_bytes[i + 40],
            cd_bytes[i + 41],
        ]);

        let name_start = i + 46;
        let name_end = name_start + name_len;
        let next = name_end + extra_len + comment_len;
        if next > cd_bytes.len() {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "truncated ZIP central directory record",
                false,
            ));
        }

        // Unix symlink check: host OS = 3 (Unix) and S_IFMT == S_IFLNK (0o120000).
        let is_unix = (version_made_by >> 8) == 3;
        let is_symlink = is_unix && ((ext_attrs >> 16) & 0o170000) == 0o120000;

        let raw_name = String::from_utf8_lossy(&cd_bytes[name_start..name_end]).into_owned();
        let is_dir = raw_name.ends_with('/');
        // Strip trailing slash on directory entries so `validate_relative_path` checks path segments cleanly.
        let check_name = if is_dir {
            raw_name.trim_end_matches('/').to_owned()
        } else {
            raw_name.clone()
        };

        if !check_name.is_empty() {
            metas.push(ArchiveEntryMeta {
                raw_name: check_name,
                compressed_bytes: compressed,
                uncompressed_bytes: uncompressed,
                is_symlink,
                nesting_depth: 0,
            });
            is_dirs.push(is_dir);
        }

        if metas.len() > limits.max_entries {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                format!("archive entry count exceeds limit {}", limits.max_entries),
                false,
            ));
        }
        i = next;
    }

    validate_archive_entries(&metas, limits)?;

    let total_entries = metas.len();
    let total_uncompressed_bytes = metas
        .iter()
        .fold(0u64, |acc, m| acc.saturating_add(m.uncompressed_bytes));
    let truncated = total_entries > MAX_PREVIEW_ENTRIES;
    let entries = metas
        .into_iter()
        .zip(is_dirs)
        .take(MAX_PREVIEW_ENTRIES)
        .map(|(m, is_dir)| ArchiveEntrySummary {
            path: m.raw_name,
            compressed_bytes: m.compressed_bytes,
            uncompressed_bytes: m.uncompressed_bytes,
            is_dir,
        })
        .collect();

    Ok(ArchiveListing {
        format: "zip".to_owned(),
        total_entries,
        total_uncompressed_bytes,
        entries,
        truncated,
    })
}

/// Safely inspect a ZIP file's central directory from disk without extracting any content.
pub fn inspect_zip_file(path: &Path, limits: &ArchiveLimits) -> NexusResult<ArchiveListing> {
    let mut file = File::open(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else {
            NexusErrorCode::NotFound
        };
        NexusError::new(code, format!("cannot open archive: {e}"), false)
    })?;
    let file_len = file
        .metadata()
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?
        .len();
    if file_len < 22 {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "file too small to be a valid ZIP archive",
            false,
        ));
    }

    let tail_len = file_len.min(MAX_EOCD_SCAN as u64) as usize;
    file.seek(SeekFrom::Start(file_len - tail_len as u64))
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
    let mut tail = vec![0u8; tail_len];
    file.read_exact(&mut tail)
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;

    let eocd_pos = (0..=tail.len() - 22)
        .rev()
        .find(|&pos| &tail[pos..pos + 4] == b"PK\x05\x06")
        .ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "missing ZIP end-of-central-directory signature",
                false,
            )
        })?;
    let eocd = &tail[eocd_pos..];
    let cd_size = u64::from(u32::from_le_bytes([eocd[12], eocd[13], eocd[14], eocd[15]]));
    let cd_offset = u64::from(u32::from_le_bytes([eocd[16], eocd[17], eocd[18], eocd[19]]));

    if cd_size > MAX_CD_READ_BYTES {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!("ZIP central directory size {cd_size} exceeds cap {MAX_CD_READ_BYTES}"),
            false,
        ));
    }
    if cd_offset.saturating_add(cd_size) > file_len {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "ZIP central directory extends past end of file",
            false,
        ));
    }

    file.seek(SeekFrom::Start(cd_offset))
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
    let mut cd = vec![0u8; cd_size as usize];
    file.read_exact(&mut cd)
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
    inspect_zip_central_directory(&cd, limits)
}
