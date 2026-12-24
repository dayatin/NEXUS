//! Integration tests for `nexus-storage` canonical SQLite WAL engine.

use nexus_domain::Availability;
use nexus_kernel::RootId;
use nexus_storage::NexusStore;
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn sample_root(id: &str) -> StorageRootRecord {
    StorageRootRecord {
        id: RootId(id.into()),
        label: "Primary Docs".into(),
        canonical_uri: "file:///docs".into(),
        volume_uuid: Some("vol-123".into()),
        availability: Availability::Online,
        sync_enabled: false,
        created_at_ms: 1_000,
    }
}

#[test]
fn migration_creates_all_21_tables_and_is_idempotent() {
    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    assert_eq!(store.schema_version().expect("version"), 4);
    let tables = store.table_names().expect("tables");
    assert_eq!(tables.len(), 21, "tables: {tables:?}");
    for expected in [
        "storage_roots",
        "files",
        "file_identities",
        "file_hashes",
        "tags",
        "file_tags",
        "collections",
        "chunks",
        "kg_entities",
        "kg_edges",
        "jobs",
        "edit_sessions",
        "consent_grants",
        "audit_log",
        "sync_devices",
        "sync_state",
        "search_outbox",
        "schema_migrations",
        "hidden_folders",
        "media_metadata",
        "locked_folders",
    ] {
        assert!(tables.contains(&expected.to_string()), "missing {expected}");
    }
    assert_eq!(store.migrate(2_000).expect("re-migrate"), 4);
    assert!(store.integrity_check().expect("integrity"));
}

#[test]
fn locked_folders_argon2id_verify_reject_wrong_pin_and_remove() {
    use nexus_crypto::Argon2Params;

    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    store.upsert_root(&sample_root("root-1")).expect("root");
    let rec = store
        .lock_folder_with_params(
            "root-1",
            "Private\\Vault",
            "4829",
            Argon2Params::TEST_FAST,
            2_000,
        )
        .expect("lock");
    assert_eq!(rec.rel_path, "Private/Vault");
    assert_eq!(store.list_locked_folders().expect("list").len(), 1);

    // Wrong PIN rejected cleanly.
    assert!(
        !store
            .verify_locked_folder_pin_with_params(
                "root-1",
                "Private/Vault",
                "0000",
                Argon2Params::TEST_FAST,
            )
            .expect("verify wrong")
    );
    // Short PIN rejected cleanly without leaking internals.
    assert!(
        store
            .lock_folder_with_params("root-1", "Bad", "12", Argon2Params::TEST_FAST, 2_000)
            .is_err()
    );
    // Traversal rejected cleanly.
    assert!(
        store
            .lock_folder_with_params(
                "root-1",
                "../escape",
                "4829",
                Argon2Params::TEST_FAST,
                2_000
            )
            .is_err()
    );
    // Valid PIN accepted.
    assert!(
        store
            .verify_locked_folder_pin_with_params(
                "root-1",
                "Private/Vault",
                "4829",
                Argon2Params::TEST_FAST,
            )
            .expect("verify ok")
    );
    // Remove refuses wrong PIN, removes on valid PIN.
    assert!(
        !store
            .remove_folder_lock_with_params(
                "root-1",
                "Private/Vault",
                "9999",
                Argon2Params::TEST_FAST,
            )
            .expect("remove wrong")
    );
    assert_eq!(store.list_locked_folders().expect("still locked").len(), 1);
    assert!(
        store
            .remove_folder_lock_with_params(
                "root-1",
                "Private/Vault",
                "4829",
                Argon2Params::TEST_FAST,
            )
            .expect("remove ok")
    );
    assert!(store.list_locked_folders().expect("unlocked").is_empty());
}

#[test]
fn media_metadata_upsert_freshness_batch_and_cascade_work() {
    use nexus_storage::media_meta::MediaMetadataRecord;

    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    store.upsert_root(&sample_root("r1")).expect("root");
    let (fid, _) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "Camera/IMG_1.jpg".into(),
                display_name: "IMG_1.jpg".into(),
                ext: "jpg".into(),
                mime: "image/jpeg".into(),
                size_bytes: 2048,
                mtime_ms: 5000,
                ctime_ms: None,
                availability: Availability::Online,
            },
            1000,
        )
        .expect("file");

    assert!(
        store
            .needs_media_metadata_refresh(fid, 2048, 5000)
            .expect("needs refresh")
    );
    let rec = MediaMetadataRecord {
        file_id: fid.0,
        width: Some(4032),
        height: Some(3024),
        duration_ms: None,
        captured_at_ms: Some(1_780_000_000_000),
        camera_make: Some("Google".into()),
        camera_model: Some("Pixel 9".into()),
        lens_model: Some("24mm".into()),
        gps_lat: Some(12.97),
        gps_lon: Some(77.59),
        orientation: Some(1),
        date_source: "exif".into(),
        updated_size_bytes: 2048,
        updated_mtime_ms: 5000,
    };
    store.upsert_media_metadata(&rec).expect("upsert");
    assert!(
        !store
            .needs_media_metadata_refresh(fid, 2048, 5000)
            .expect("fresh")
    );
    assert!(
        store
            .needs_media_metadata_refresh(fid, 2048, 6000)
            .expect("stale")
    );
    assert_eq!(
        store.get_media_metadata(fid).expect("get"),
        Some(rec.clone())
    );
    assert_eq!(
        store.list_media_metadata_map().expect("batch").get(&fid.0),
        Some(&rec)
    );
}

#[test]
fn hidden_folders_persist_reject_traversal_and_match_ancestors() {
    use nexus_storage::hidden_folders::is_folder_or_ancestor_hidden;
    use std::collections::HashSet;

    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    store.upsert_root(&sample_root("r1")).expect("root");

    assert!(
        store
            .hide_folder("r1", "../escape", "user_hidden", 10)
            .is_err()
    );
    let rec = store
        .hide_folder("r1", r"WhatsApp\Statuses\", "user_hidden", 1_500)
        .expect("hide");
    assert_eq!(rec.rel_path, "WhatsApp/Statuses");

    let list = store.list_hidden_folders().expect("list");
    assert_eq!(list.len(), 1);
    let set: HashSet<(String, String)> =
        list.into_iter().map(|h| (h.root_id, h.rel_path)).collect();
    assert!(is_folder_or_ancestor_hidden(
        "r1",
        "WhatsApp/Statuses",
        &set
    ));
    assert!(is_folder_or_ancestor_hidden(
        "r1",
        "WhatsApp/Statuses/Sub",
        &set
    ));
    assert!(!is_folder_or_ancestor_hidden("r1", "WhatsApp/Media", &set));
    assert!(!is_folder_or_ancestor_hidden(
        "r2",
        "WhatsApp/Statuses",
        &set
    ));

    assert!(
        store
            .unhide_folder("r1", "WhatsApp/Statuses")
            .expect("unhide")
    );
    assert!(
        !store
            .unhide_folder("r1", "WhatsApp/Statuses")
            .expect("unhide again")
    );
    assert!(store.list_hidden_folders().expect("empty").is_empty());
}

#[test]
fn unicode_nfc_normalization_and_atomic_outbox_work() {
    let mut store = NexusStore::open_in_memory(1_000).expect("open");
    store.upsert_root(&sample_root("r1")).expect("root");

    // NFD "cafe\u{0301}" should normalize to NFC "café" in display_name_nfc.
    let (fid, gen1) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "Notes/cafe\u{0301}_年度报告.md".into(),
                display_name: "cafe\u{0301}_年度报告.md".into(),
                ext: "md".into(),
                mime: "text/markdown".into(),
                size_bytes: 512,
                mtime_ms: 1_001,
                ctime_ms: Some(1_000),
                availability: Availability::Online,
            },
            1_002,
        )
        .expect("insert");
    assert_eq!(gen1, 1);
    assert_eq!(
        store.display_name_nfc(fid).expect("nfc").as_deref(),
        Some("café_年度报告.md")
    );

    // Update increments generation & enqueues second outbox entry.
    let (fid2, gen2) = store
        .upsert_file(
            &UpsertFileInput {
                root_id: RootId("r1".into()),
                rel_path: "Notes/cafe\u{0301}_年度报告.md".into(),
                display_name: "cafe\u{0301}_年度报告.md".into(),
                ext: "md".into(),
                mime: "text/markdown".into(),
                size_bytes: 1024,
                mtime_ms: 1_005,
                ctime_ms: Some(1_000),
                availability: Availability::Online,
            },
            1_006,
        )
        .expect("update");
    assert_eq!(fid2, fid);
    assert_eq!(gen2, 2);

    // Soft-delete emits outbox delete entry.
    assert!(store.mark_file_deleted(fid, 1_010).expect("delete"));
    assert!(store.get_file(fid).expect("get").is_none());

    let pending = store.pending_outbox(10).expect("pending");
    assert_eq!(pending.len(), 3);
    assert_eq!(pending[0].op, "upsert");
    assert_eq!(pending[0].generation, 1);
    assert_eq!(pending[1].op, "upsert");
    assert_eq!(pending[1].generation, 2);
    assert_eq!(pending[2].op, "delete");
    assert_eq!(pending[2].generation, 3);

    let seqs: Vec<i64> = pending.iter().map(|e| e.seq).collect();
    assert_eq!(store.mark_outbox_processed(&seqs, 1_020).expect("mark"), 3);
    assert!(store.pending_outbox(10).expect("empty").is_empty());
}

#[test]
fn root_cascade_audit_log_and_wal_disk_persistence() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_storage_test_{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    let db_path = dir.join("nexus.sqlite");

    let fid = {
        let mut store = NexusStore::open(&db_path, 1_000).expect("open disk");
        store.upsert_root(&sample_root("r1")).expect("root");
        let (fid, _) = store
            .upsert_file(
                &UpsertFileInput {
                    root_id: RootId("r1".into()),
                    rel_path: "تقرير_المشروع.pdf".into(),
                    display_name: "تقرير_المشروع.pdf".into(),
                    ext: "pdf".into(),
                    mime: "application/pdf".into(),
                    size_bytes: 4096,
                    mtime_ms: 1_001,
                    ctime_ms: None,
                    availability: Availability::Online,
                },
                1_002,
            )
            .expect("file");
        store
            .append_audit("user", "add_root", Some("r1"), "ok", None, 1_003)
            .expect("audit");
        fid
    };

    // Reopen persisted WAL DB and verify durability, FK cascade & audit history.
    let mut reopened = NexusStore::open(&db_path, 2_000).expect("reopen");
    assert!(reopened.integrity_check().expect("integrity"));
    let f = reopened
        .get_file(fid)
        .expect("get")
        .expect("persisted file");
    assert_eq!(f.display_name, "تقرير_المشروع.pdf");
    assert_eq!(reopened.recent_audit(5).expect("audit").len(), 1);
    assert!(
        reopened
            .set_root_availability(&RootId("r1".into()), Availability::OfflineDrive)
            .expect("avail")
    );
    assert_eq!(
        reopened.list_roots().expect("roots")[0].availability,
        Availability::OfflineDrive
    );
    assert!(reopened.remove_root(&RootId("r1".into())).expect("rm root"));
    assert!(reopened.get_file(fid).expect("cascaded").is_none());
    drop(reopened);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn encrypted_db_hides_plaintext_rejects_wrong_key_and_migrates() {
    use nexus_crypto::generate_random_key;
    use nexus_storage::encryption::is_plaintext_sqlite_file;

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_sqlcipher_{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    let enc_path = dir.join("vault.sqlite");
    let mig_path = dir.join("plain_then_enc.sqlite");
    let secret_name = "UltraSecretProjectNeedle_9941.pdf";

    let key = generate_random_key().expect("key");
    let wrong_key = generate_random_key().expect("wrong key");

    // 1. Fresh encrypted DB writes rows cleanly, rejects wrong key, hides plaintext bytes on disk.
    {
        let mut store = NexusStore::open_encrypted(&enc_path, &key, 1_000).expect("open enc");
        assert!(store.is_encrypted());
        store.upsert_root(&sample_root("enc-r1")).expect("root");
        store
            .upsert_file(
                &UpsertFileInput {
                    root_id: RootId("enc-r1".into()),
                    rel_path: secret_name.into(),
                    display_name: secret_name.into(),
                    ext: "pdf".into(),
                    mime: "application/pdf".into(),
                    size_bytes: 4096,
                    mtime_ms: 1_000,
                    ctime_ms: None,
                    availability: Availability::Online,
                },
                1_000,
            )
            .expect("file");
        assert!(store.integrity_check().expect("integrity"));
    }

    assert!(!is_plaintext_sqlite_file(&enc_path).expect("not plaintext"));
    let raw_bytes = fs::read(&enc_path).expect("read raw");
    assert!(
        !raw_bytes
            .windows(secret_name.len())
            .any(|w| w == secret_name.as_bytes()),
        "raw encrypted DB bytes must not contain plaintext filename!"
    );
    let wrong = NexusStore::open_encrypted(&enc_path, &wrong_key, 2_000);
    assert!(wrong.is_err(), "wrong key must fail closed");

    let reopened = NexusStore::open_encrypted(&enc_path, &key, 2_000).expect("reopen enc");
    assert!(reopened.is_encrypted());
    assert_eq!(reopened.list_roots().expect("roots").len(), 1);
    drop(reopened);

    // 2. Migrate an existing plaintext DB safely with verified .plaintext.bak rollback file.
    {
        let mut plain = NexusStore::open(&mig_path, 1_000).expect("open plain");
        assert!(!plain.is_encrypted());
        plain.upsert_root(&sample_root("mig-r1")).expect("root");
        plain
            .upsert_file(
                &UpsertFileInput {
                    root_id: RootId("mig-r1".into()),
                    rel_path: secret_name.into(),
                    display_name: secret_name.into(),
                    ext: "pdf".into(),
                    mime: "application/pdf".into(),
                    size_bytes: 2048,
                    mtime_ms: 1_000,
                    ctime_ms: None,
                    availability: Availability::Online,
                },
                1_000,
            )
            .expect("file");
    }
    assert!(is_plaintext_sqlite_file(&mig_path).expect("plaintext before"));

    let backup =
        NexusStore::migrate_plaintext_to_encrypted(&mig_path, &key, 2_000).expect("migrate");
    assert!(
        backup.exists(),
        "verified plaintext backup must remain for rollback"
    );
    assert!(!is_plaintext_sqlite_file(&mig_path).expect("encrypted after"));
    let mig_raw = fs::read(&mig_path).expect("read migrated raw");
    assert!(
        !mig_raw
            .windows(secret_name.len())
            .any(|w| w == secret_name.as_bytes()),
        "migrated DB must not leak plaintext filename!"
    );
    let mig_reopen = NexusStore::open_encrypted(&mig_path, &key, 3_000).expect("open migrated");
    assert!(mig_reopen.integrity_check().expect("migrated integrity"));
    assert_eq!(mig_reopen.list_roots().expect("migrated roots").len(), 1);
    drop(mig_reopen);

    let _ = fs::remove_dir_all(&dir);
}
