//! Key lifecycle, rotation, revocation, AAD tampering, keystore honesty & wipe tests (`S8-P8.1-01`).

use nexus_crypto::{
    Argon2Params, KeyLifecycleState, OsKeystore, UnavailableKeystore, VaultEnvelope,
    best_effort_wipe_file, generate_random_key,
};
use nexus_kernel::NexusErrorCode;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn vault_envelope_seal_unwrap_rotate_revoke_and_aad_guards() {
    let dek = generate_random_key().expect("dek");
    let mut v1 = VaultEnvelope::seal_dek(
        "backup-primary",
        1,
        b"correct horse battery",
        &dek,
        Argon2Params::TEST_FAST,
    )
    .expect("seal v1");
    assert_eq!(v1.state, KeyLifecycleState::Active);

    // Wrong passphrase denied
    assert_eq!(
        v1.unwrap_dek(b"wrong passphrase")
            .expect_err("wrong pass")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // Tampered key_id breaks AAD binding
    let mut swapped = v1.clone();
    swapped.key_id = "other-key".to_owned();
    assert_eq!(
        swapped
            .unwrap_dek(b"correct horse battery")
            .expect_err("aad swap")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // Rotation preserves DEK under new passphrase & version 2
    let v2 = v1
        .rotate(
            b"correct horse battery",
            b"new strong passphrase",
            Argon2Params::TEST_FAST,
        )
        .expect("rotate");
    assert_eq!(v1.state, KeyLifecycleState::Rotated);
    assert_eq!(v2.version, 2);
    assert_eq!(v2.state, KeyLifecycleState::Active);
    let recovered_dek = v2.unwrap_dek(b"new strong passphrase").expect("unwrap v2");
    assert_eq!(recovered_dek.as_bytes(), dek.as_bytes());

    // Revocation immediately blocks future unwrap
    v1.revoke();
    assert_eq!(v1.state, KeyLifecycleState::Revoked);
    assert_eq!(
        v1.unwrap_dek(b"correct horse battery")
            .expect_err("revoked")
            .code,
        NexusErrorCode::PermissionDenied
    );
}

#[test]
fn unavailable_keystore_is_honest_and_wipe_removes_file() {
    let ks = UnavailableKeystore;
    assert_eq!(
        ks.store_secret("nexus", "dek", b"secret")
            .expect_err("honest")
            .code,
        NexusErrorCode::ModelUnavailable
    );
    assert_eq!(
        ks.load_secret("nexus", "dek").expect_err("honest").code,
        NexusErrorCode::ModelUnavailable
    );
    assert_eq!(
        ks.delete_secret("nexus", "dek").expect_err("honest").code,
        NexusErrorCode::ModelUnavailable
    );

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let path = std::env::temp_dir().join(format!("nexus-wipe-{nanos}.tmp"));
    fs::write(&path, b"sensitive ephemeral bytes").expect("write");
    assert!(path.exists());
    best_effort_wipe_file(&path).expect("wipe");
    assert!(!path.exists());
}
