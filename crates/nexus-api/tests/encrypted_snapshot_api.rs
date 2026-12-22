//! Integration tests for `EngineSession` encrypted `NXBK` metadata snapshots (`GA-04`).

use nexus_api::{CollectionDto, EngineSession};
use nexus_crypto::Argon2Params;
use nexus_domain::CollectionKind;
use nexus_kernel::NexusErrorCode;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus-snap-api-{tag}-{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn export_and_verify_encrypted_metadata_snapshot_round_trip() {
    let dir = temp_dir("rt");
    let ws = dir.join("ws");
    fs::create_dir_all(&ws).unwrap();
    let snap = dir.join("backup.nxbk");
    let pass = b"vault-passphrase-2026";

    let mut engine = EngineSession::open_in_memory().unwrap();
    engine.add_root("r1", "Docs", &ws).unwrap();
    engine
        .create_collection(&CollectionDto {
            id: "c1".to_owned(),
            name: "Important".to_owned(),
            kind: CollectionKind::Manual,
            rule_json: None,
            created_at_ms: 0,
        })
        .unwrap();

    let sealed_len = engine
        .export_encrypted_metadata_snapshot(&snap, pass, Argon2Params::TEST_FAST)
        .expect("export");
    assert!(sealed_len > 64);
    assert!(snap.exists());

    // Passphrase must never appear in audit log or on-disk ciphertext.
    let raw_blob = fs::read(&snap).unwrap();
    assert!(!raw_blob.windows(pass.len()).any(|w| w == pass));
    let logs = engine.list_audit_log(20).unwrap();
    assert!(logs.iter().any(|l| l.action == "export_encrypted_snapshot"));
    assert!(logs.iter().all(|l| {
        !l.meta_json
            .as_deref()
            .unwrap_or("")
            .contains("vault-passphrase")
    }));

    // Refuses to overwrite existing snapshot file.
    assert_eq!(
        engine
            .export_encrypted_metadata_snapshot(&snap, pass, Argon2Params::TEST_FAST)
            .expect_err("no overwrite")
            .code,
        NexusErrorCode::Conflict
    );

    // Verify succeeds with right passphrase and fails with wrong passphrase.
    let plain_len = engine
        .verify_encrypted_metadata_snapshot(&snap, pass)
        .expect("verify ok");
    assert!(plain_len > 20);
    assert_eq!(
        engine
            .verify_encrypted_metadata_snapshot(&snap, b"wrong")
            .expect_err("wrong pass")
            .code,
        NexusErrorCode::PermissionDenied
    );

    let _ = fs::remove_dir_all(&dir);
}
