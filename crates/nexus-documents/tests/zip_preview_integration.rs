//! Tests for pure-safe ZIP central-directory listing & `EC-09` defenses (`S4-P4.2-02`).

use nexus_documents::{ArchiveLimits, inspect_zip_central_directory, inspect_zip_file};
use nexus_kernel::NexusErrorCode;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn cd_entry(
    name: &str,
    compressed: u32,
    uncompressed: u32,
    version_made_by: u16,
    ext_attrs: u32,
) -> Vec<u8> {
    let mut e = vec![0u8; 46];
    e[0..4].copy_from_slice(b"PK\x01\x02");
    e[4..6].copy_from_slice(&version_made_by.to_le_bytes());
    e[20..24].copy_from_slice(&compressed.to_le_bytes());
    e[24..28].copy_from_slice(&uncompressed.to_le_bytes());
    e[28..30].copy_from_slice(&(name.len() as u16).to_le_bytes());
    e[38..42].copy_from_slice(&ext_attrs.to_le_bytes());
    e.extend_from_slice(name.as_bytes());
    e
}

#[test]
fn zip_preview_allows_safe_listing_and_blocks_zip_slip_symlink_and_bombs() {
    let lim = ArchiveLimits::default();

    // Safe central directory + file-based EOCD round-trip
    let mut cd = Vec::new();
    cd.extend_from_slice(&cd_entry("docs/", 0, 0, 0, 0));
    cd.extend_from_slice(&cd_entry("docs/readme.md", 120, 400, 0, 0));

    let mut eocd = vec![0u8; 22];
    eocd[0..4].copy_from_slice(b"PK\x05\x06");
    eocd[8..10].copy_from_slice(&2u16.to_le_bytes());
    eocd[10..12].copy_from_slice(&2u16.to_le_bytes());
    eocd[12..16].copy_from_slice(&(cd.len() as u32).to_le_bytes());
    eocd[16..20].copy_from_slice(&0u32.to_le_bytes()); // cd offset = 0

    let mut zip_bytes = cd.clone();
    zip_bytes.extend_from_slice(&eocd);

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let path = std::env::temp_dir().join(format!("nexus_zip_preview_{nanos}.zip"));
    fs::write(&path, &zip_bytes).expect("write zip");

    let listing = inspect_zip_file(&path, &lim).expect("safe zip listing");
    assert_eq!(listing.format, "zip");
    assert_eq!(listing.total_entries, 2);
    assert_eq!(listing.total_uncompressed_bytes, 400);
    assert!(listing.entries[0].is_dir);
    assert_eq!(listing.entries[1].path, "docs/readme.md");
    assert!(!listing.truncated);
    let _ = fs::remove_file(&path);

    // Zip-slip traversal blocked
    let slip = cd_entry("../evil.exe", 10, 10, 0, 0);
    assert_eq!(
        inspect_zip_central_directory(&slip, &lim).unwrap_err().code,
        NexusErrorCode::PermissionDenied
    );

    // Unix symlink entry blocked (`host OS = 3`, `S_IFLNK = 0o120000`)
    let symlink = cd_entry("link", 10, 10, 3 << 8, 0o120777u32 << 16);
    assert_eq!(
        inspect_zip_central_directory(&symlink, &lim)
            .unwrap_err()
            .code,
        NexusErrorCode::PermissionDenied
    );

    // Decompression ratio bomb blocked (1024 -> 500 MiB)
    let bomb = cd_entry("bomb.bin", 1024, 500_000_000, 0, 0);
    assert!(inspect_zip_central_directory(&bomb, &lim).is_err());

    // Malformed truncated CD rejected
    assert_eq!(
        inspect_zip_central_directory(b"PK\x01\x02short", &lim)
            .unwrap_err()
            .code,
        NexusErrorCode::CorruptData
    );
}
