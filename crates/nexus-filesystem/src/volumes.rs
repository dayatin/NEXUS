//! Pure-safe cross-platform volume/drive detection and non-destructive root permission probes.
//!
//! Uses only `std` (zero `unsafe`, zero new dependencies) and reports honest capability/type
//! classifications — never fabricating removable/fixed status where the OS API is unavailable
//! without FFI, and never writing probe files inside user directories.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Coarse volume classification reported honestly from OS mount metadata.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeKind {
    /// Primary/internal fixed filesystem mount (e.g., `/`).
    Fixed,
    /// Removable mount point heuristic (e.g., `/Volumes/*`, `/media/*`, `/run/media/*`).
    Removable,
    /// Network filesystem mount (`nfs`, `cifs`, `smb`, etc.).
    Network,
    /// Kind could not be determined safely via `std` alone (e.g., Windows without `GetDriveTypeW`).
    Unknown,
}

impl VolumeKind {
    /// Canonical lowercase wire string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::Removable => "removable",
            Self::Network => "network",
            Self::Unknown => "unknown",
        }
    }
}

/// Non-destructive accessibility state observed on a volume or mount point.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VolumeAccess {
    /// Mount directory can be enumerated and metadata indicates non-readonly permissions.
    ReadWrite,
    /// Mount directory can be enumerated, but OS metadata marks it read-only.
    ReadOnly,
    /// Enumeration failed with `PermissionDenied`.
    PermissionDenied,
    /// Mount point is missing or currently unavailable.
    Unavailable,
}

impl VolumeAccess {
    /// Canonical lowercase wire string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ReadWrite => "read_write",
            Self::ReadOnly => "read_only",
            Self::PermissionDenied => "permission_denied",
            Self::Unavailable => "unavailable",
        }
    }
}

/// Observed local storage volume or mount point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VolumeInfo {
    /// Stable normalized identifier (e.g., `win:C`, `posix:/`).
    pub id: String,
    /// Human-readable label (e.g., `C:\`, `/`, `USB_DRIVE`).
    pub label: String,
    /// Mount path on the local host filesystem.
    pub mount_path: PathBuf,
    /// Coarse volume classification (`Unknown` when safe `std` cannot distinguish).
    pub kind: VolumeKind,
    /// Observed read/write accessibility (non-destructive probe).
    pub access: VolumeAccess,
    /// True when the mount path exists and is currently reachable as a directory.
    pub available: bool,
    /// True only when heuristic/mount evidence indicates a removable mount.
    pub is_removable: bool,
}

/// Non-destructive OS permission probe result for a candidate or registered storage root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootPermissionStatus {
    /// True when the path exists on disk.
    pub exists: bool,
    /// True when the path resolves to a directory.
    pub is_dir: bool,
    /// True when `std::fs::read_dir` succeeds without error.
    pub readable: bool,
    /// Best-effort indicator from OS metadata (`!permissions.readonly()`); never writes probe files.
    pub writable: bool,
    /// Diagnostic reason when inaccessible or caveat when writable is heuristic.
    pub reason: Option<String>,
}

/// Non-destructively probe whether `path` exists, is a directory, is readable, and appears writable.
///
/// Never creates, modifies, or deletes files inside `path`.
pub fn probe_root_permissions(path: &Path) -> RootPermissionStatus {
    let meta = match fs::metadata(path) {
        Ok(m) => m,
        Err(e) => {
            let (exists, reason) = match e.kind() {
                io::ErrorKind::NotFound => (false, "not_found".to_owned()),
                io::ErrorKind::PermissionDenied => (true, "permission_denied".to_owned()),
                other => (false, format!("io_error:{other:?}")),
            };
            return RootPermissionStatus {
                exists,
                is_dir: false,
                readable: false,
                writable: false,
                reason: Some(reason),
            };
        }
    };

    if !meta.is_dir() {
        return RootPermissionStatus {
            exists: true,
            is_dir: false,
            readable: false,
            writable: false,
            reason: Some("not_a_directory".to_owned()),
        };
    }

    let readable = match fs::read_dir(path) {
        Ok(_) => true,
        Err(e) => {
            let reason = if e.kind() == io::ErrorKind::PermissionDenied {
                "permission_denied".to_owned()
            } else {
                format!("read_dir_error:{:?}", e.kind())
            };
            return RootPermissionStatus {
                exists: true,
                is_dir: true,
                readable: false,
                writable: false,
                reason: Some(reason),
            };
        }
    };

    let readonly = meta.permissions().readonly();
    RootPermissionStatus {
        exists: true,
        is_dir: true,
        readable,
        writable: !readonly,
        reason: if readonly {
            Some("read_only".to_owned())
        } else {
            Some("write_acl_not_probed".to_owned())
        },
    }
}

/// Check whether an existing registered root URI is currently online and readable.
pub fn check_root_availability(canonical_uri: &str) -> (bool, RootPermissionStatus) {
    let status = probe_root_permissions(Path::new(canonical_uri));
    let online = status.exists && status.is_dir && status.readable;
    (online, status)
}

/// Decode octal escape sequences used by Linux `/proc/self/mounts` (e.g. `\040` → space).
pub fn unescape_proc_mount_field(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 3 < bytes.len() {
            let d0 = bytes[i + 1];
            let d1 = bytes[i + 2];
            let d2 = bytes[i + 3];
            if (b'0'..=b'7').contains(&d0)
                && (b'0'..=b'7').contains(&d1)
                && (b'0'..=b'7').contains(&d2)
            {
                let val = ((d0 - b'0') << 6) | ((d1 - b'0') << 3) | (d2 - b'0');
                out.push(val);
                i += 4;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Parse Linux `/proc/self/mounts` text into structured [`VolumeInfo`] entries.
///
/// Exposed publicly for deterministic cross-OS unit testing.
pub fn parse_proc_mounts(content: &str) -> Vec<VolumeInfo> {
    const PSEUDO_FS: &[&str] = &[
        "proc",
        "sysfs",
        "devtmpfs",
        "devpts",
        "tmpfs",
        "cgroup",
        "cgroup2",
        "pstore",
        "securityfs",
        "debugfs",
        "tracefs",
        "configfs",
        "fusectl",
        "mqueue",
        "hugetlbfs",
        "autofs",
        "efivarfs",
        "bpf",
        "binfmt_misc",
        "overlay",
        "squashfs",
        "nsfs",
        "rpc_pipefs",
    ];

    let mut volumes = Vec::new();
    let mut seen_paths = std::collections::HashSet::new();

    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let (_device, Some(mount_raw), Some(fstype), Some(opts)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        if PSEUDO_FS.contains(&fstype) {
            continue;
        }
        let mount_str = unescape_proc_mount_field(mount_raw);
        if !seen_paths.insert(mount_str.clone()) {
            continue;
        }
        let mount_path = PathBuf::from(&mount_str);
        let is_network = fstype.starts_with("nfs")
            || fstype == "cifs"
            || fstype.starts_with("smb")
            || fstype == "sshfs"
            || fstype == "davfs";
        let is_removable = !is_network
            && (mount_str.starts_with("/media/") || mount_str.starts_with("/run/media/"));
        let kind = if is_network {
            VolumeKind::Network
        } else if is_removable {
            VolumeKind::Removable
        } else if mount_str == "/" || mount_str.starts_with("/home") {
            VolumeKind::Fixed
        } else {
            VolumeKind::Unknown
        };
        let label = if mount_str == "/" {
            "/".to_owned()
        } else {
            mount_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| mount_str.clone())
        };
        let readonly_opt = opts.split(',').any(|o| o == "ro");
        let access = if readonly_opt {
            VolumeAccess::ReadOnly
        } else {
            VolumeAccess::ReadWrite
        };
        volumes.push(VolumeInfo {
            id: format!("posix:{mount_str}"),
            label,
            mount_path,
            kind,
            access,
            available: true,
            is_removable,
        });
    }
    volumes
}

/// Enumerate locally visible storage volumes/mounts using safe `std` APIs.
///
/// On Windows, probes drive letters `C:` through `Z:` (skipping legacy `A:`/`B:` floppy letters)
/// and honestly reports `VolumeKind::Unknown` because `GetDriveTypeW` requires FFI.
/// On Linux, parses `/proc/self/mounts` and refreshes live accessibility on each entry.
/// On macOS, reports `/` and visible entries under `/Volumes`.
/// On sandboxed mobile/Web targets, returns an empty list (use OS document pickers).
pub fn discover_volumes() -> Vec<VolumeInfo> {
    discover_volumes_platform()
}

#[cfg(windows)]
fn discover_volumes_platform() -> Vec<VolumeInfo> {
    let mut volumes = Vec::new();
    for letter in b'C'..=b'Z' {
        let ch = letter as char;
        let mount_str = format!("{ch}:\\");
        let mount_path = PathBuf::from(&mount_str);
        let status = probe_root_permissions(&mount_path);
        if !status.exists && status.reason.as_deref() == Some("not_found") {
            continue;
        }
        let access = if !status.exists || !status.is_dir {
            VolumeAccess::Unavailable
        } else if !status.readable {
            if status.reason.as_deref() == Some("permission_denied") {
                VolumeAccess::PermissionDenied
            } else {
                VolumeAccess::Unavailable
            }
        } else if status.writable {
            VolumeAccess::ReadWrite
        } else {
            VolumeAccess::ReadOnly
        };
        volumes.push(VolumeInfo {
            id: format!("win:{ch}"),
            label: mount_str,
            mount_path,
            kind: VolumeKind::Unknown,
            access,
            available: status.exists && status.is_dir && status.readable,
            is_removable: false,
        });
    }
    volumes
}

#[cfg(target_os = "linux")]
fn discover_volumes_platform() -> Vec<VolumeInfo> {
    let Ok(content) = fs::read_to_string("/proc/self/mounts") else {
        return Vec::new();
    };
    let mut volumes = parse_proc_mounts(&content);
    for vol in &mut volumes {
        let status = probe_root_permissions(&vol.mount_path);
        vol.available = status.exists && status.is_dir && status.readable;
        vol.access = if !status.exists || !status.is_dir {
            VolumeAccess::Unavailable
        } else if !status.readable {
            VolumeAccess::PermissionDenied
        } else if !status.writable || vol.access == VolumeAccess::ReadOnly {
            VolumeAccess::ReadOnly
        } else {
            VolumeAccess::ReadWrite
        };
    }
    volumes
}

#[cfg(target_os = "macos")]
fn discover_volumes_platform() -> Vec<VolumeInfo> {
    let mut volumes = Vec::new();
    let root_path = PathBuf::from("/");
    let root_status = probe_root_permissions(&root_path);
    volumes.push(VolumeInfo {
        id: "posix:/".to_owned(),
        label: "/".to_owned(),
        mount_path: root_path,
        kind: VolumeKind::Fixed,
        access: status_to_access(&root_status),
        available: root_status.exists && root_status.is_dir && root_status.readable,
        is_removable: false,
    });
    if let Ok(entries) = fs::read_dir("/Volumes") {
        for entry in entries.flatten() {
            let path = entry.path();
            if fs::symlink_metadata(&path)
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(true)
            {
                continue;
            }
            let status = probe_root_permissions(&path);
            let label = entry.file_name().to_string_lossy().into_owned();
            let id = format!("posix:{}", path.to_string_lossy());
            volumes.push(VolumeInfo {
                id,
                label,
                mount_path: path,
                kind: VolumeKind::Unknown,
                access: status_to_access(&status),
                available: status.exists && status.is_dir && status.readable,
                is_removable: false,
            });
        }
    }
    volumes
}

#[cfg(target_os = "macos")]
fn status_to_access(status: &RootPermissionStatus) -> VolumeAccess {
    if !status.exists || !status.is_dir {
        VolumeAccess::Unavailable
    } else if !status.readable {
        VolumeAccess::PermissionDenied
    } else if status.writable {
        VolumeAccess::ReadWrite
    } else {
        VolumeAccess::ReadOnly
    }
}

#[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
fn discover_volumes_platform() -> Vec<VolumeInfo> {
    Vec::new()
}
