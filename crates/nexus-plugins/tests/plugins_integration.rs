//! Integration tests for `nexus-plugins`: manifest signing, licensing & deny-by-default broker.

use nexus_crypto::DeviceKeypair;
use nexus_kernel::{API_VERSION, NexusErrorCode};
use nexus_plugins::{CapabilityBroker, PluginCapability, PluginManifest, SignedPluginPackage};

const VALID_SHA: &str = "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789";

fn sign_pkg(kp: &DeviceKeypair, manifest: PluginManifest) -> SignedPluginPackage {
    let sig = kp.sign(&manifest.canonical_signing_bytes());
    SignedPluginPackage {
        manifest,
        signature: sig,
    }
}

#[test]
fn signed_manifest_verification_and_deny_by_default_capability_broker() {
    let publisher = DeviceKeypair::generate().expect("pub");
    let untrusted = DeviceKeypair::generate().expect("untrusted");

    let valid_manifest = PluginManifest {
        id: "org.nexus.tag-helper".into(),
        version: "1.0.0".into(),
        api_version: API_VERSION,
        license_spdx: "MIT".into(),
        sha256_hex: VALID_SHA.into(),
        declared_capabilities: vec![
            PluginCapability::ReadRootMetadata,
            PluginCapability::EmitTagSuggestion,
        ],
        publisher_pubkey: publisher.public_key(),
    };

    let mut broker = CapabilityBroker::new(vec![publisher.public_key()]);

    // 1. Untrusted publisher rejected.
    let mut bad_pub = valid_manifest.clone();
    bad_pub.publisher_pubkey = untrusted.public_key();
    assert_eq!(
        broker
            .register_verified(sign_pkg(&untrusted, bad_pub))
            .expect_err("untrusted")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // 2. Tampered manifest signature rejected.
    let mut tampered = sign_pkg(&publisher, valid_manifest.clone());
    tampered.manifest.version = "9.9.9".into();
    assert_eq!(
        broker
            .register_verified(tampered)
            .expect_err("tampered")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // 3. Banned license rejected (NFR-LIC-01).
    let mut agpl = valid_manifest.clone();
    agpl.license_spdx = "AGPL-3.0-only".into();
    assert_eq!(
        broker
            .register_verified(sign_pkg(&publisher, agpl))
            .expect_err("agpl")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // 4. API version mismatch rejected.
    let mut bad_api = valid_manifest.clone();
    bad_api.api_version = API_VERSION + 1;
    assert_eq!(
        broker
            .register_verified(sign_pkg(&publisher, bad_api))
            .expect_err("api")
            .code,
        NexusErrorCode::InvalidArgument
    );

    // 5. Register valid signed plugin -> ZERO capabilities granted initially (deny-by-default).
    broker
        .register_verified(sign_pkg(&publisher, valid_manifest))
        .expect("register ok");
    assert_eq!(
        broker
            .check_access("org.nexus.tag-helper", PluginCapability::ReadRootMetadata)
            .expect_err("default deny")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // 6. Cannot grant undeclared capability (NetworkOutbound).
    assert_eq!(
        broker
            .grant_capability("org.nexus.tag-helper", PluginCapability::NetworkOutbound)
            .expect_err("undeclared")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // 7. Grant declared capability -> allowed; revoke -> immediately denied.
    broker
        .grant_capability("org.nexus.tag-helper", PluginCapability::ReadRootMetadata)
        .expect("grant ok");
    assert!(
        broker
            .check_access("org.nexus.tag-helper", PluginCapability::ReadRootMetadata)
            .is_ok()
    );
    assert!(broker.revoke_capability("org.nexus.tag-helper", PluginCapability::ReadRootMetadata));
    assert_eq!(
        broker
            .check_access("org.nexus.tag-helper", PluginCapability::ReadRootMetadata)
            .expect_err("revoked")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // 8. revoke_all clears remaining grants.
    broker
        .grant_capability("org.nexus.tag-helper", PluginCapability::EmitTagSuggestion)
        .expect("grant 2");
    assert!(broker.revoke_all("org.nexus.tag-helper"));
    assert!(
        broker
            .check_access("org.nexus.tag-helper", PluginCapability::EmitTagSuggestion)
            .is_err()
    );
}
