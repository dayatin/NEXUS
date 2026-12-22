//! Cross-instance persistent zero-knowledge `DiskRelay` & adversarial sync tests (`S8-P8.2-01`).

use nexus_crypto::{DeviceKeypair, EncryptedEnvelope, generate_random_key, sha256_bytes};
use nexus_kernel::NexusErrorCode;
use nexus_sync::{
    DeviceRegistry, DiskRelay, EncryptedChunk, PushFileRequest, SyncAction, SyncTransport,
    decrypt_file_chunks, format_sync_conflict_path, open_signed_manifest, push_file_if_enabled,
    resolve_sync_state,
};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus-disk-relay-{tag}-{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn disk_relay_persists_opaque_nxe1_across_reopen_with_zero_plaintext_leakage() {
    let dir = temp_dir("persist");
    let root_key = generate_random_key().expect("key");
    let kp_a = DeviceKeypair::generate().expect("kp_a");
    let mut reg = DeviceRegistry::new();
    reg.register("dev-a", "Laptop A", kp_a.public_key(), 100)
        .expect("register");

    let secret_body = b"TOP-SECRET-QUARTERLY-FINANCIAL-DATA-2026".repeat(4);
    let secret_path = "private/q4_payroll.pdf";
    let secret_tag = "ultra-confidential-tag";

    // Device A pushes encrypted chunks + signed manifest
    {
        let mut relay_a = DiskRelay::open(&dir).expect("open relay a");
        let summary = push_file_if_enabled(
            &mut relay_a,
            &reg,
            &root_key,
            &kp_a,
            &PushFileRequest {
                sync_enabled: true,
                root_id: "root-1",
                opaque_file_id: "obj_9f2a1c",
                rel_path: secret_path,
                mtime_ms: 1734860000000,
                tags: vec![secret_tag.to_owned()],
                version: 1,
                plaintext: &secret_body,
                chunk_size: 48,
                device_id: "dev-a",
            },
        )
        .expect("push");
        assert!(summary.chunks_uploaded >= 3);
        assert_eq!(summary.chunks_skipped, 0);
        assert!(relay_a.chunk_count() >= 3);
    }

    // Verify ZERO plaintext bytes exist anywhere on relay disk
    fn collect_bytes(dir: &std::path::Path, acc: &mut Vec<u8>) {
        for e in fs::read_dir(dir).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                collect_bytes(&p, acc);
            } else {
                acc.extend_from_slice(&fs::read(&p).unwrap());
            }
        }
    }
    let mut disk_bytes = Vec::new();
    collect_bytes(&dir, &mut disk_bytes);
    assert!(
        !disk_bytes
            .windows(b"TOP-SECRET".len())
            .any(|w| w == b"TOP-SECRET")
    );
    assert!(
        !disk_bytes
            .windows(b"q4_payroll".len())
            .any(|w| w == b"q4_payroll")
    );
    assert!(
        !disk_bytes
            .windows(secret_tag.len())
            .any(|w| w == secret_tag.as_bytes())
    );

    // Reopen fresh DiskRelay instance (simulating separate process / Device B pull)
    let relay_b = DiskRelay::open(&dir).expect("open relay b");
    let manifests = relay_b.list_manifests("root-1");
    assert_eq!(manifests.len(), 1);
    let meta = open_signed_manifest(&reg, &root_key, &manifests[0]).expect("verify manifest");
    assert_eq!(meta.rel_path, secret_path);
    assert_eq!(meta.tags, vec![secret_tag.to_owned()]);

    let enc_chunks: Vec<EncryptedChunk> = meta
        .chunk_ids
        .iter()
        .map(|id| relay_b.get_chunk(id).expect("chunk present"))
        .collect();
    let decrypted = decrypt_file_chunks(
        &root_key,
        "root-1",
        &enc_chunks,
        &sha256_bytes(&secret_body),
        meta.version,
    )
    .expect("decrypt");
    assert_eq!(decrypted, secret_body);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn disk_relay_rejects_traversal_unauthenticated_tampering_and_revoked_device() {
    let dir = temp_dir("adversarial");
    let root_key = generate_random_key().expect("key");
    let kp = DeviceKeypair::generate().expect("kp");
    let mut reg = DeviceRegistry::new();
    reg.register("dev-1", "Device 1", kp.public_key(), 100)
        .expect("reg");

    let mut relay = DiskRelay::open(&dir).expect("open");

    // 1. Refuse short / unauthenticated chunk payload
    let fake_chunk = EncryptedChunk {
        chunk_id: [7u8; 32],
        chunk_index: 0,
        envelope: EncryptedEnvelope {
            version: 1,
            nonce: [0u8; 24],
            ciphertext: b"tiny".to_vec(),
        },
    };
    assert_eq!(
        relay.put_chunk(fake_chunk).expect_err("unauth").code,
        NexusErrorCode::InvalidArgument
    );

    // 2. Refuse path traversal in root_id / opaque_file_id
    assert_eq!(
        push_file_if_enabled(
            &mut relay,
            &reg,
            &root_key,
            &kp,
            &PushFileRequest {
                sync_enabled: true,
                root_id: "../escape",
                opaque_file_id: "obj_1",
                rel_path: "a.txt",
                mtime_ms: 1,
                tags: vec![],
                version: 1,
                plaintext: b"hello world",
                chunk_size: 1024,
                device_id: "dev-1",
            },
        )
        .expect_err("traversal")
        .code,
        NexusErrorCode::InvalidArgument
    );

    // 3. Push valid file then tamper stored ciphertext byte -> integrity/AEAD rejects!
    push_file_if_enabled(
        &mut relay,
        &reg,
        &root_key,
        &kp,
        &PushFileRequest {
            sync_enabled: true,
            root_id: "root-ok",
            opaque_file_id: "obj_tamper",
            rel_path: "doc.bin",
            mtime_ms: 10,
            tags: vec![],
            version: 1,
            plaintext: b"authentic bytes",
            chunk_size: 1024,
            device_id: "dev-1",
        },
    )
    .expect("push ok");
    let manifest = relay.list_manifests("root-ok").pop().expect("manifest");
    let meta = open_signed_manifest(&reg, &root_key, &manifest).expect("meta");
    let cid = meta.chunk_ids[0];
    let mut chunk = relay.get_chunk(&cid).expect("get");
    chunk.envelope.ciphertext[0] ^= 0xFF;
    let err = decrypt_file_chunks(
        &root_key,
        "root-ok",
        &[chunk],
        &sha256_bytes(b"authentic bytes"),
        1,
    )
    .expect_err("tampered");
    assert!(matches!(
        err.code,
        NexusErrorCode::CorruptData | NexusErrorCode::PermissionDenied
    ));

    // 4. Revoked device rejected on push
    assert!(reg.revoke("dev-1", 200));
    assert_eq!(
        push_file_if_enabled(
            &mut relay,
            &reg,
            &root_key,
            &kp,
            &PushFileRequest {
                sync_enabled: true,
                root_id: "root-ok",
                opaque_file_id: "obj_revoked",
                rel_path: "b.txt",
                mtime_ms: 20,
                tags: vec![],
                version: 2,
                plaintext: b"should fail",
                chunk_size: 1024,
                device_id: "dev-1",
            },
        )
        .expect_err("revoked")
        .code,
        NexusErrorCode::PermissionDenied
    );

    // 5. Binary divergence writes explicit conflict copy (never CRDT-merged!)
    let action = resolve_sync_state(
        "scans/doc.pdf",
        &[1u8; 32],
        Some(&[2u8; 32]),
        Some(&[3u8; 32]),
        "dev-1",
        "20261222T1500Z",
    )
    .expect("resolve");
    assert!(matches!(action, SyncAction::ConflictCopy { .. }));
    assert!(
        format_sync_conflict_path("scans/doc.pdf", "dev-1", "20261222T1500Z")
            .expect("path")
            .contains("conflict")
    );

    let _ = fs::remove_dir_all(&dir);
}
