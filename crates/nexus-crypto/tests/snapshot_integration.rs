//! Integration tests for pure-Rust `NXBK` encrypted snapshot backup/restore (`GA-03`).

use nexus_crypto::{
    Argon2Params, MAX_SNAPSHOT_BYTES, SNAPSHOT_MAGIC, open_snapshot, seal_snapshot,
};
use nexus_kernel::NexusErrorCode;

#[test]
fn snapshot_round_trip_and_unique_salts() {
    let payload = b"SQLite format 3\0fake-backup-payload-with-unicode-\xF0\x9F\x94\x92";
    let pass = b"correct-horse-battery-staple";

    let blob_a = seal_snapshot(payload, pass, Argon2Params::TEST_FAST).expect("seal a");
    let blob_b = seal_snapshot(payload, pass, Argon2Params::TEST_FAST).expect("seal b");

    assert_eq!(&blob_a[..4], SNAPSHOT_MAGIC);
    // Distinct random salts and nonces ensure ciphertexts never repeat.
    assert_ne!(blob_a, blob_b);

    let opened = open_snapshot(&blob_a, pass).expect("open a");
    assert_eq!(opened, payload);
}

#[test]
fn snapshot_rejects_wrong_passphrase_tamper_truncation_and_bad_headers() {
    let payload = b"sensitive metadata index snapshot";
    let pass = b"alpha-secret-pass";
    let blob = seal_snapshot(payload, pass, Argon2Params::TEST_FAST).expect("seal");

    // Wrong passphrase denied
    assert_eq!(
        open_snapshot(&blob, b"wrong-pass")
            .expect_err("wrong pass")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // Ciphertext bit-flip denied
    let mut flipped = blob.clone();
    let last = flipped.len() - 1;
    flipped[last] ^= 0x01;
    assert_eq!(
        open_snapshot(&flipped, pass).expect_err("tampered ct").code,
        NexusErrorCode::PermissionDenied
    );

    // Header KDF parameter tamper fails AAD/auth check (prevents downgrade attacks)
    let mut bad_iter = blob.clone();
    bad_iter[9] ^= 0x02;
    assert!(open_snapshot(&bad_iter, pass).is_err());

    // Bad magic & version rejected cleanly
    let mut bad_magic = blob.clone();
    bad_magic[0] = b'X';
    assert_eq!(
        open_snapshot(&bad_magic, pass).expect_err("bad magic").code,
        NexusErrorCode::CorruptData
    );

    let mut bad_ver = blob.clone();
    bad_ver[4] = 99;
    assert_eq!(
        open_snapshot(&bad_ver, pass).expect_err("bad ver").code,
        NexusErrorCode::CorruptData
    );

    // Truncated input rejected
    assert_eq!(
        open_snapshot(&blob[..16], pass)
            .expect_err("truncated")
            .code,
        NexusErrorCode::CorruptData
    );

    // Empty passphrase rejected
    assert_eq!(
        seal_snapshot(payload, b"", Argon2Params::TEST_FAST)
            .expect_err("empty pass seal")
            .code,
        NexusErrorCode::InvalidArgument
    );
    assert_eq!(
        open_snapshot(&blob, b"").expect_err("empty pass open").code,
        NexusErrorCode::InvalidArgument
    );

    // Oversized payload rejected before allocating KDF/ciphertext
    let huge = vec![0u8; MAX_SNAPSHOT_BYTES + 1];
    assert_eq!(
        seal_snapshot(&huge, pass, Argon2Params::TEST_FAST)
            .expect_err("oversized")
            .code,
        NexusErrorCode::ResourceLimit
    );
}
