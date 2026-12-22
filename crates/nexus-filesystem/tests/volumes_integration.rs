//! Integration and cross-OS parser tests for `nexus_filesystem::volumes` (`S3-P3.1-01`).

use nexus_filesystem::{
    VolumeAccess, VolumeKind, discover_volumes, parse_proc_mounts, probe_root_permissions,
    unescape_proc_mount_field,
};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn proc_mounts_parser_handles_escapes_filters_and_classifications() {
    assert_eq!(
        unescape_proc_mount_field(r"/media/u/My\040Drive"),
        "/media/u/My Drive"
    );
    assert_eq!(unescape_proc_mount_field(r"a\134b"), r"a\b");

    let sample = "\
proc /proc proc rw,nosuid,nodev 0 0
sysfs /sys sysfs rw 0 0
tmpfs /run tmpfs rw 0 0
/dev/nvme0n1p2 / ext4 rw,relatime 0 0
/dev/nvme0n1p3 /home ext4 rw,relatime 0 0
/dev/sda1 /media/user/My\\040USB exfat ro,nosuid 0 0
server:/exports/data /mnt/nas nfs4 rw 0 0
/dev/nvme0n1p2 / ext4 rw,relatime 0 0
";
    let vols = parse_proc_mounts(sample);
    assert_eq!(vols.len(), 4);

    assert_eq!(vols[0].id, "posix:/");
    assert_eq!(vols[0].kind, VolumeKind::Fixed);
    assert_eq!(vols[0].access, VolumeAccess::ReadWrite);
    assert!(!vols[0].is_removable);

    assert_eq!(vols[1].id, "posix:/home");
    assert_eq!(vols[1].kind, VolumeKind::Fixed);

    assert_eq!(vols[2].label, "My USB");
    assert_eq!(vols[2].kind, VolumeKind::Removable);
    assert_eq!(vols[2].access, VolumeAccess::ReadOnly);
    assert!(vols[2].is_removable);

    assert_eq!(vols[3].label, "nas");
    assert_eq!(vols[3].kind, VolumeKind::Network);
    assert!(!vols[3].is_removable);
}

#[test]
fn discover_volumes_finds_at_least_one_accessible_host_volume() {
    let vols = discover_volumes();
    #[cfg(any(windows, target_os = "linux", target_os = "macos"))]
    {
        assert!(!vols.is_empty(), "expected at least one local volume");
        assert!(vols.iter().any(|v| v.available));
        for v in &vols {
            assert!(!v.id.is_empty());
            assert!(!v.label.is_empty());
        }
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        assert!(vols.is_empty());
    }
}

#[test]
fn probe_root_permissions_is_non_destructive_and_accurate() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus-vol-probe-{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    let file_path = dir.join("sample.txt");
    fs::write(&file_path, "hello").expect("write");

    let dir_status = probe_root_permissions(&dir);
    assert!(dir_status.exists);
    assert!(dir_status.is_dir);
    assert!(dir_status.readable);
    assert_eq!(
        fs::read_dir(&dir).expect("readdir").count(),
        1,
        "probe must not create temporary files inside user directory"
    );

    let file_status = probe_root_permissions(&file_path);
    assert!(file_status.exists);
    assert!(!file_status.is_dir);
    assert!(!file_status.readable);
    assert_eq!(file_status.reason.as_deref(), Some("not_a_directory"));

    let missing_status = probe_root_permissions(&dir.join("does_not_exist"));
    assert!(!missing_status.exists);
    assert!(!missing_status.readable);
    assert_eq!(missing_status.reason.as_deref(), Some("not_found"));

    let _ = fs::remove_dir_all(&dir);
}
