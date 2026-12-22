//! Integration tests for `nexus-crypto`: AEAD, AAD binding, Argon2id, key wrapping & Ed25519.

use nexus_crypto::{
    Argon2Params, DeviceKeypair, EncryptedEnvelope, RECOVERY_WARNING, derive_key_argon2id,
    generate_random_key, generate_salt_16, open_aead, seal_aead, sha256_bytes, unwrap_root_key,
    verify_device_signature, wrap_root_key,
};
use nexus_kernel::NexusErrorCode;

#[test]
fn aead_envelope_round_trip_unique_nonces_and_aad_integrity() {
    let key = generate_random_key().expect("key");
    let other_key = generate_random_key().expect("other key");
    let plaintext = b"confidential NEXUS chunk payload";
    let aad = b"root-main:chunk-42:v1";

    let e1 = seal_aead(&key, plaintext, aad).expect("seal 1");
    let e2 = seal_aead(&key, plaintext, aad).expect("seal 2");
    // Unique CSPRNG nonces per encryption.
    assert_ne!(e1.nonce, e2.nonce);
    assert_ne!(e1.ciphertext, e2.ciphertext);

    // Wire serialization round-trip.
    let wire = e1.to_bytes();
    let parsed = EncryptedEnvelope::from_bytes(&wire).expect("parse wire");
    assert_eq!(open_aead(&key, &parsed, aad).expect("open"), plaintext);

    // Wrong key fails authentication.
    assert_eq!(
        open_aead(&other_key, &parsed, aad)
            .expect_err("wrong key")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // Mismatched AAD fails authentication.
    assert_eq!(
        open_aead(&key, &parsed, b"root-main:chunk-43:v1")
            .expect_err("aad mismatch")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // Tampered ciphertext fails authentication.
    let mut tampered = parsed.clone();
    tampered.ciphertext[0] ^= 0x01;
    assert_eq!(
        open_aead(&key, &tampered, aad).expect_err("tampered").code,
        NexusErrorCode::PermissionDenied
    );

    // Secret Debug redaction check.
    let dbg = format!("{key:?}");
    assert!(dbg.contains("REDACTED"));
}

#[test]
fn argon2id_kdf_and_root_key_wrapping_prevent_cross_root_transplant() {
    let salt1 = generate_salt_16().expect("salt1");
    let salt2 = generate_salt_16().expect("salt2");

    let k1 = derive_key_argon2id(
        b"correct horse battery staple",
        &salt1,
        Argon2Params::TEST_FAST,
    )
    .expect("k1");
    let k1_again = derive_key_argon2id(
        b"correct horse battery staple",
        &salt1,
        Argon2Params::TEST_FAST,
    )
    .expect("k1 again");
    let k_diff_salt = derive_key_argon2id(
        b"correct horse battery staple",
        &salt2,
        Argon2Params::TEST_FAST,
    )
    .expect("diff salt");
    let k_wrong_pw = derive_key_argon2id(b"wrong passphrase", &salt1, Argon2Params::TEST_FAST)
        .expect("wrong pw");

    assert_eq!(k1.as_bytes(), k1_again.as_bytes());
    assert_ne!(k1.as_bytes(), k_diff_salt.as_bytes());
    assert_ne!(k1.as_bytes(), k_wrong_pw.as_bytes());

    let root_key = generate_random_key().expect("root key");
    let wrapped = wrap_root_key(&k1, &root_key, "root-alpha").expect("wrap");

    let unwrapped = unwrap_root_key(&k1, &wrapped, "root-alpha").expect("unwrap");
    assert_eq!(unwrapped.as_bytes(), root_key.as_bytes());

    // Wrong passphrase fails unwrap (EC-18).
    assert_eq!(
        unwrap_root_key(&k_wrong_pw, &wrapped, "root-alpha")
            .expect_err("wrong pw unwrap")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // Cross-root transplant fails AAD verification.
    assert_eq!(
        unwrap_root_key(&k1, &wrapped, "root-beta")
            .expect_err("transplant")
            .code,
        NexusErrorCode::PermissionDenied
    );

    assert!(RECOVERY_WARNING.contains("cannot be reset or recovered"));
}

#[test]
fn ed25519_device_identity_sign_verify_and_sha256() {
    let kp1 = DeviceKeypair::generate().expect("kp1");
    let kp2 = DeviceKeypair::generate().expect("kp2");
    assert!(format!("{kp1:?}").contains("REDACTED"));

    let msg = b"sync-manifest-v1";
    let sig = kp1.sign(msg);
    assert!(verify_device_signature(&kp1.public_key(), msg, &sig).is_ok());

    // Tampered message rejected.
    assert_eq!(
        verify_device_signature(&kp1.public_key(), b"sync-manifest-v2", &sig)
            .expect_err("tampered msg")
            .code,
        NexusErrorCode::PermissionDenied
    );
    // Wrong public key rejected.
    assert_eq!(
        verify_device_signature(&kp2.public_key(), msg, &sig)
            .expect_err("wrong pubkey")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // Known SHA-256 vector for empty input.
    let empty_hash = sha256_bytes(b"");
    assert_eq!(empty_hash[..4], [0xe3, 0xb0, 0xc4, 0x42]);
}
