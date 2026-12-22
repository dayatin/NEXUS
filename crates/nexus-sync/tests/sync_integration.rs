//! Integration tests for `nexus-sync`: zero-knowledge E2E, revocation, resumable & conflict copies.

use nexus_crypto::{DeviceKeypair, generate_random_key, sha256_bytes};
use nexus_kernel::NexusErrorCode;
use nexus_sync::{
    DeviceRegistry, InMemoryRelay, PushFileRequest, SyncAction, SyncTransport, decrypt_file_chunks,
    open_signed_manifest, push_file_if_enabled, resolve_sync_state,
};

#[test]
fn two_device_zero_knowledge_e2e_sync_and_revocation() {
    let root_key = generate_random_key().expect("root key");
    let dev_a = DeviceKeypair::generate().expect("dev a");
    let dev_b = DeviceKeypair::generate().expect("dev b");

    let mut reg = DeviceRegistry::new();
    reg.register("laptop-a", "Laptop A", dev_a.public_key(), 1000)
        .expect("reg a");
    reg.register("phone-b", "Phone B", dev_b.public_key(), 1001)
        .expect("reg b");

    let mut relay = InMemoryRelay::new();
    let secret_name = "secret_tax_return_2026.pdf";
    let secret_tag = "top_secret_tag";
    let secret_body = b"SUPER_CONFIDENTIAL_BINARY_PAYLOAD_XYZ_0123456789";

    // 1. Selective sync OFF blocks upload completely (0 chunks, 0 manifests).
    let off = push_file_if_enabled(
        &mut relay,
        &reg,
        &root_key,
        &dev_a,
        &PushFileRequest {
            sync_enabled: false,
            root_id: "root-docs",
            opaque_file_id: "obj-0001",
            rel_path: secret_name,
            mtime_ms: 2000,
            tags: vec![secret_tag.into()],
            version: 1,
            plaintext: secret_body,
            chunk_size: 16,
            device_id: "laptop-a",
        },
    );
    assert_eq!(
        off.expect_err("sync off").code,
        NexusErrorCode::PermissionDenied
    );
    assert_eq!(relay.chunk_count(), 0);
    assert_eq!(relay.manifest_count(), 0);

    // 2. Selective sync ON uploads encrypted chunks + signed encrypted manifest.
    let summary = push_file_if_enabled(
        &mut relay,
        &reg,
        &root_key,
        &dev_a,
        &PushFileRequest {
            sync_enabled: true,
            root_id: "root-docs",
            opaque_file_id: "obj-0001",
            rel_path: secret_name,
            mtime_ms: 2000,
            tags: vec![secret_tag.into()],
            version: 1,
            plaintext: secret_body,
            chunk_size: 16,
            device_id: "laptop-a",
        },
    )
    .expect("push ok");
    assert_eq!(summary.chunks_uploaded, 3);
    assert_eq!(summary.chunks_skipped, 0);

    // 3. Zero-knowledge check: relay NEVER sees plaintext filename, tag, or body bytes.
    let server_bytes = relay.dump_server_visible_bytes();
    let server_lossy = String::from_utf8_lossy(&server_bytes);
    assert!(!server_lossy.contains(secret_name));
    assert!(!server_lossy.contains(secret_tag));
    assert!(!server_lossy.contains("SUPER_CONFIDENTIAL"));

    // 4. Device B downloads, verifies Ed25519 signature, decrypts manifest & chunks.
    let manifests = relay.list_manifests("root-docs");
    assert_eq!(manifests.len(), 1);
    let meta = open_signed_manifest(&reg, &root_key, &manifests[0]).expect("open manifest");
    assert_eq!(meta.rel_path, secret_name);
    assert_eq!(meta.tags, vec![secret_tag]);

    let chunks: Vec<_> = meta
        .chunk_ids
        .iter()
        .map(|cid| relay.get_chunk(cid).expect("chunk present"))
        .collect();
    let decrypted = decrypt_file_chunks(
        &root_key,
        "root-docs",
        &chunks,
        &meta.content_hash,
        meta.version,
    )
    .expect("decrypt ok");
    assert_eq!(decrypted, secret_body);

    // 5. Reordered chunks rejected cleanly by positional AAD / order check.
    let mut swapped = chunks.clone();
    swapped.swap(0, 1);
    assert_eq!(
        decrypt_file_chunks(
            &root_key,
            "root-docs",
            &swapped,
            &meta.content_hash,
            meta.version
        )
        .expect_err("reordered")
        .code,
        NexusErrorCode::CorruptData
    );

    // 6. Revoking Device A immediately blocks future uploads and invalidates manifest acceptance (EC-18).
    assert!(reg.revoke("laptop-a", 3000));
    assert_eq!(
        open_signed_manifest(&reg, &root_key, &manifests[0])
            .expect_err("revoked manifest")
            .code,
        NexusErrorCode::PermissionDenied
    );
    assert_eq!(
        push_file_if_enabled(
            &mut relay,
            &reg,
            &root_key,
            &dev_a,
            &PushFileRequest {
                sync_enabled: true,
                root_id: "root-docs",
                opaque_file_id: "obj-0002",
                rel_path: "other.bin",
                mtime_ms: 3001,
                tags: vec![],
                version: 1,
                plaintext: b"abc",
                chunk_size: 16,
                device_id: "laptop-a",
            },
        )
        .expect_err("revoked push")
        .code,
        NexusErrorCode::PermissionDenied
    );
}

#[test]
fn explicit_non_crdt_binary_conflict_copy_matrix() {
    let base = sha256_bytes(b"v0");
    let local = sha256_bytes(b"v1-local");
    let remote = sha256_bytes(b"v1-remote");

    // Same hash -> NoOp.
    assert_eq!(
        resolve_sync_state(
            "a.pdf",
            &base,
            Some(&base),
            Some(&base),
            "dev1",
            "20261222T1200Z"
        )
        .unwrap(),
        SyncAction::NoOp
    );
    // Only local changed -> Upload.
    assert_eq!(
        resolve_sync_state(
            "a.pdf",
            &local,
            Some(&base),
            Some(&base),
            "dev1",
            "20261222T1200Z"
        )
        .unwrap(),
        SyncAction::Upload
    );
    // Only remote changed -> Download.
    assert_eq!(
        resolve_sync_state(
            "a.pdf",
            &base,
            Some(&remote),
            Some(&base),
            "dev1",
            "20261222T1200Z"
        )
        .unwrap(),
        SyncAction::Download
    );
    // Concurrent edits -> explicit ConflictCopy preserving both versions (EC-17).
    assert_eq!(
        resolve_sync_state(
            "docs/a.pdf",
            &local,
            Some(&remote),
            Some(&base),
            "laptop-a",
            "20261222T1200Z"
        )
        .unwrap(),
        SyncAction::ConflictCopy {
            conflict_rel_path: "docs/a (conflict laptop-a 20261222T1200Z).pdf".into()
        }
    );
    // Unsafe device_id rejected.
    assert_eq!(
        resolve_sync_state(
            "a.pdf",
            &local,
            Some(&remote),
            Some(&base),
            "../bad",
            "20261222T1200Z"
        )
        .expect_err("unsafe")
        .code,
        NexusErrorCode::InvalidArgument
    );
}
