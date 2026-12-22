//! Root-containment and path-traversal guards (`EC-10`).

use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs;
use std::path::{Component, Path, PathBuf};

const RESERVED_WIN_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

fn is_windows_reserved_name(segment: &str) -> bool {
    let trimmed = segment.trim_end_matches([' ', '.']);
    let stem = trimmed.split('.').next().unwrap_or("");
    let upper = stem.to_ascii_uppercase();
    RESERVED_WIN_NAMES.contains(&upper.as_str())
}

/// Validate a root-relative path string and return normalized POSIX segments.
///
/// Rejects empty strings, null bytes, leading separators, Windows drive prefixes,
/// UNC prefixes, `.`/`..` segments, and Windows reserved device names.
pub fn validate_relative_path(rel: &str) -> NexusResult<Vec<String>> {
    if rel.is_empty() {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "relative path must not be empty",
            false,
        ));
    }
    if rel.contains('\0') {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "path must not contain null bytes",
            false,
        ));
    }
    if rel.starts_with('/') || rel.starts_with('\\') {
        return Err(NexusError::new(
            NexusErrorCode::PermissionDenied,
            "absolute path rejected; path must be relative to storage root",
            false,
        ));
    }
    // Reject Windows drive letter prefixes (e.g. "C:foo" or "C:/foo").
    let bytes = rel.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err(NexusError::new(
            NexusErrorCode::PermissionDenied,
            "drive-prefixed path rejected; path must be relative to storage root",
            false,
        ));
    }

    let normalized = rel.replace('\\', "/");
    let mut segments = Vec::new();
    for raw in normalized.split('/') {
        if raw.is_empty() || raw == "." {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "invalid empty or dot segment in relative path",
                false,
            ));
        }
        if raw == ".." {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                "parent traversal ('..') rejected",
                false,
            ));
        }
        if is_windows_reserved_name(raw) {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("reserved Windows device name rejected: '{raw}'"),
                false,
            ));
        }
        segments.push(raw.to_string());
    }

    if segments.is_empty() {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "relative path must contain at least one segment",
            false,
        ));
    }
    Ok(segments)
}

/// Resolve `rel` safely inside `canonical_root`, verifying no symlink escape occurs.
pub fn resolve_within_root(canonical_root: &Path, rel: &str) -> NexusResult<PathBuf> {
    let root = fs::canonicalize(canonical_root).map_err(|e| {
        NexusError::new(
            NexusErrorCode::NotFound,
            format!("cannot canonicalize storage root: {e}"),
            false,
        )
    })?;
    let segments = validate_relative_path(rel)?;
    let mut candidate = root.clone();
    for seg in &segments {
        candidate.push(seg);
    }

    // Check existing path or nearest existing ancestor against symlink escape.
    if candidate.exists() {
        let resolved = fs::canonicalize(&candidate).map_err(|e| {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("cannot resolve target path: {e}"),
                false,
            )
        })?;
        if !resolved.starts_with(&root) {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                "resolved path escapes storage root boundary",
                false,
            ));
        }
        return Ok(resolved);
    }

    // For a not-yet-existing file, verify parent directory stays inside root.
    if let Some(parent) = candidate.parent()
        && parent.exists()
    {
        let resolved_parent = fs::canonicalize(parent).map_err(|e| {
            NexusError::new(
                NexusErrorCode::PermissionDenied,
                format!("cannot resolve parent directory: {e}"),
                false,
            )
        })?;
        if !resolved_parent.starts_with(&root) {
            return Err(NexusError::new(
                NexusErrorCode::PermissionDenied,
                "parent directory escapes storage root boundary",
                false,
            ));
        }
        let mut safe = resolved_parent;
        if let Some(Component::Normal(name)) = candidate.components().next_back() {
            safe.push(name);
        }
        return Ok(safe);
    }

    Ok(candidate)
}
