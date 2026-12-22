//! Bounded, cancellable, symlink-loop-safe read-only directory discovery (`EC-01/02/03`).

use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// Configuration bounds for directory discovery.
#[derive(Clone, Debug)]
pub struct DiscoveryOptions {
    /// Maximum recursion depth (`0` = root directory only).
    pub max_depth: usize,
    /// Maximum number of discovered file entries.
    pub max_entries: usize,
    /// Whether to follow directory symlinks (defaults to `false` for safety).
    pub follow_symlinks: bool,
}

impl Default for DiscoveryOptions {
    fn default() -> Self {
        Self {
            max_depth: 32,
            max_entries: 100_000,
            follow_symlinks: false,
        }
    }
}

/// Metadata snapshot of a discovered file (original file never modified).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredEntry {
    /// POSIX-style path relative to storage root.
    pub rel_path: String,
    /// Filename preserving raw Unicode.
    pub display_name: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Modification Unix timestamp in milliseconds.
    pub mtime_ms: i64,
}

/// Entry skipped gracefully during discovery (permission error, symlink, etc.).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkippedEntry {
    /// Best-effort relative path.
    pub rel_path: String,
    /// Reason skipped (`symlink_skipped`, `symlink_loop`, `permission_denied`, `io_error`).
    pub reason: String,
}

/// Summary returned by [`discover_root`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveryReport {
    /// Discovered regular files.
    pub entries: Vec<DiscoveredEntry>,
    /// Entries skipped safely without aborting discovery.
    pub skipped: Vec<SkippedEntry>,
    /// True if stopped because `CancelToken` fired.
    pub cancelled: bool,
    /// True if stopped because `max_entries` cap was reached.
    pub truncated: bool,
}

/// Walk `root` read-only, enforcing bounds, cancellation, permission resilience, and symlink safety.
pub fn discover_root(
    root: &Path,
    options: &DiscoveryOptions,
    cancel: &CancelToken,
) -> NexusResult<DiscoveryReport> {
    let canonical_root = fs::canonicalize(root).map_err(|e| {
        let code = if e.kind() == io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else {
            NexusErrorCode::NotFound
        };
        NexusError::new(code, format!("cannot access root directory: {e}"), false)
    })?;
    if !canonical_root.is_dir() {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!(
                "storage root path is not a directory: {}",
                canonical_root.display()
            ),
            false,
        ));
    }

    let mut report = DiscoveryReport::default();
    let mut visited_dirs: HashSet<PathBuf> = HashSet::new();
    visited_dirs.insert(canonical_root.clone());

    let mut stack: Vec<(PathBuf, usize)> = vec![(canonical_root.clone(), 0)];
    while let Some((dir, depth)) = stack.pop() {
        if cancel.is_cancelled() {
            report.cancelled = true;
            break;
        }
        let read_dir = match fs::read_dir(&dir) {
            Ok(rd) => rd,
            Err(e) => {
                report.skipped.push(SkippedEntry {
                    rel_path: to_rel_posix(&canonical_root, &dir),
                    reason: classify_io_err(&e),
                });
                continue;
            }
        };

        for item in read_dir {
            if cancel.is_cancelled() {
                report.cancelled = true;
                return Ok(report);
            }

            let entry = match item {
                Ok(e) => e,
                Err(e) => {
                    report.skipped.push(SkippedEntry {
                        rel_path: to_rel_posix(&canonical_root, &dir),
                        reason: classify_io_err(&e),
                    });
                    continue;
                }
            };
            let path = entry.path();
            let rel_path = to_rel_posix(&canonical_root, &path);

            let ft = match entry.file_type() {
                Ok(ft) => ft,
                Err(e) => {
                    report.skipped.push(SkippedEntry {
                        rel_path,
                        reason: classify_io_err(&e),
                    });
                    continue;
                }
            };

            if ft.is_symlink() {
                if !options.follow_symlinks {
                    report.skipped.push(SkippedEntry {
                        rel_path,
                        reason: "symlink_skipped".to_string(),
                    });
                    continue;
                }
                match fs::canonicalize(&path) {
                    Ok(target) if target.is_dir() => {
                        if !target.starts_with(&canonical_root) {
                            report.skipped.push(SkippedEntry {
                                rel_path,
                                reason: "symlink_escape".to_string(),
                            });
                            continue;
                        }
                        if depth >= options.max_depth {
                            continue;
                        }
                        if !visited_dirs.insert(target.clone()) {
                            report.skipped.push(SkippedEntry {
                                rel_path,
                                reason: "symlink_loop".to_string(),
                            });
                            continue;
                        }
                        stack.push((target, depth + 1));
                    }
                    _ => {
                        report.skipped.push(SkippedEntry {
                            rel_path,
                            reason: "symlink_unresolvable".to_string(),
                        });
                    }
                }
                continue;
            }

            if ft.is_dir() {
                if depth < options.max_depth {
                    let canon = match fs::canonicalize(&path) {
                        Ok(c) => c,
                        Err(e) => {
                            report.skipped.push(SkippedEntry {
                                rel_path,
                                reason: classify_io_err(&e),
                            });
                            continue;
                        }
                    };
                    // Guard against directory junctions / reparse points resolving outside root
                    // even on platforms where `ft.is_symlink()` may be false.
                    if !canon.starts_with(&canonical_root) {
                        report.skipped.push(SkippedEntry {
                            rel_path,
                            reason: "symlink_escape".to_string(),
                        });
                        continue;
                    }
                    if visited_dirs.insert(canon.clone()) {
                        stack.push((canon, depth + 1));
                    } else {
                        report.skipped.push(SkippedEntry {
                            rel_path,
                            reason: "symlink_loop".to_string(),
                        });
                    }
                }
                continue;
            }

            if !ft.is_file() {
                continue;
            }

            if report.entries.len() >= options.max_entries {
                report.truncated = true;
                return Ok(report);
            }

            let meta = match entry.metadata() {
                Ok(m) => m,
                Err(e) => {
                    report.skipped.push(SkippedEntry {
                        rel_path,
                        reason: classify_io_err(&e),
                    });
                    continue;
                }
            };

            let display_name = entry.file_name().to_string_lossy().into_owned();
            let ext = path
                .extension()
                .map(|s| s.to_string_lossy().to_ascii_lowercase())
                .unwrap_or_default();
            let mtime_ms = meta
                .modified()
                .ok()
                .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);

            report.entries.push(DiscoveredEntry {
                rel_path,
                display_name,
                ext,
                size_bytes: meta.len(),
                mtime_ms,
            });
        }
    }

    Ok(report)
}

fn to_rel_posix(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn classify_io_err(e: &io::Error) -> String {
    if e.kind() == io::ErrorKind::PermissionDenied {
        "permission_denied".to_string()
    } else {
        format!("io_error:{}", e.kind())
    }
}
