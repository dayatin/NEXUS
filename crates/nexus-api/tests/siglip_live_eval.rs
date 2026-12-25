//! Opt-in live real-corpus SigLIP evaluation & `min_score` calibration harness (`Subphase 18.4`).
//!
//! Marked `#[ignore]` so standard offline CI/unit runs never fail when the ~220 MB opt-in
//! `Visual Search Pack` (`onnxruntime.dll` + INT8 ONNX SigLIP + `tokenizer.json`) is not installed.
//!
//! Run manually after installing verified artifacts:
//! ```powershell
//! $env:NEXUS_LIVE_SIGLIP_DIR = "$env:LOCALAPPDATA\NEXUS\models\visual-search"
//! $env:NEXUS_LIVE_PHOTOS_DIR = "C:\path\to\labeled\photos"
//! cargo test -p nexus-api --features nexus-semantic/siglip-ort --test siglip_live_eval -- --ignored --nocapture
//! ```

use nexus_kernel::CancelToken;
use nexus_semantic::{SigLipLocalRunner, VisualEncoder, cosine_f32};
use std::fs;
use std::path::PathBuf;

#[test]
#[ignore = "requires verified local ONNX Runtime dylib + INT8 SigLIP ONNX weights + labeled photos"]
fn live_siglip_real_photo_eval_and_min_score_calibration() {
    let pack_dir = PathBuf::from(
        std::env::var("NEXUS_LIVE_SIGLIP_DIR")
            .expect("set NEXUS_LIVE_SIGLIP_DIR to verified visual-search pack directory"),
    );
    let photos_dir = PathBuf::from(
        std::env::var("NEXUS_LIVE_PHOTOS_DIR")
            .expect("set NEXUS_LIVE_PHOTOS_DIR to directory of real test photos"),
    );

    let report = nexus_ai::verify_pack_checksums(&pack_dir);
    assert_eq!(
        report.status,
        nexus_ai::PackVerificationStatus::Verified,
        "pack must pass real SHA-256 verification before loading: {}",
        report.detail
    );

    let runner = SigLipLocalRunner::new(&pack_dir);
    let cancel = CancelToken::new();

    let mut image_vecs = Vec::new();
    for entry in fs::read_dir(&photos_dir)
        .expect("read photos dir")
        .flatten()
    {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .map(str::to_ascii_lowercase)
            .unwrap_or_default();
        if !matches!(ext.as_str(), "jpg" | "jpeg" | "png" | "webp" | "bmp") {
            continue;
        }
        let bytes = fs::read(&p).expect("read image");
        let emb = runner.encode_image(&bytes, &cancel).expect("encode image");
        image_vecs.push((p.file_name().unwrap().to_string_lossy().into_owned(), emb));
    }
    assert!(
        !image_vecs.is_empty(),
        "no supported images found in photos dir"
    );

    let queries = [
        "green",
        "red car",
        "yellow t-shirt",
        "puppy",
        "football",
        "submarines on mars",
    ];
    println!(
        "=== Live SigLIP Cosine Similarity Matrix ({} images) ===",
        image_vecs.len()
    );
    for q in queries {
        let qv = runner.encode_text_query(q, &cancel).expect("encode query");
        let mut ranked: Vec<(f32, &str)> = image_vecs
            .iter()
            .map(|(name, iv)| (cosine_f32(&qv, iv), name.as_str()))
            .collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("Query '{q}': {:?}", &ranked[..ranked.len().min(5)]);
    }

    // End-to-end EngineSession + i8 NXV1 persistence + reopen + calibrated min_score (0.025).
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("nexus_siglip_e2e_{nanos}"));
    let db_dir = base.join("db");
    let tantivy_dir = base.join("tantivy");
    let models_dir = base.join("models");
    let vectors_dir = base.join("vectors");
    fs::create_dir_all(&db_dir).unwrap();
    fs::create_dir_all(&models_dir).unwrap();

    let healthy = nexus_jobs::ResourceSnapshot {
        on_ac_power: true,
        battery_pct: 100,
        thermal: nexus_jobs::ThermalState::Nominal,
        ram_free_pct: 70,
        metered_network: false,
        offline: true,
        disk_free_bytes: 10 * 1024 * 1024 * 1024,
        cache_used_bytes: 0,
        cache_cap_bytes: 512 * 1024 * 1024,
    };

    let db_path = db_dir.join("nexus.sqlite");
    {
        let mut engine = nexus_api::EngineSession::open(&db_path).unwrap();
        engine.set_multimodal_dirs(Some(vectors_dir.clone()), Some(models_dir.clone()));
        engine.open_search_dir(&tantivy_dir).unwrap();
        engine
            .add_root("r-live", "LivePhotos", &photos_dir)
            .unwrap();
        engine.index_root("r-live", true, None).unwrap();
        engine.sync_search_outbox(100).unwrap();
        let idx_res = engine
            .index_visual_images_with_encoder("r-live", &healthy, 32, &runner)
            .unwrap();
        assert_eq!(idx_res.visual_vectors_indexed, image_vecs.len());
    }

    {
        let mut reopened = nexus_api::EngineSession::open(&db_path).unwrap();
        reopened.set_multimodal_dirs(Some(vectors_dir), Some(models_dir));
        reopened.open_search_dir(&tantivy_dir).unwrap();

        let expected = [
            ("green", "inv_88.jpg"),
            ("red car", "x9a7f.jpg"),
            ("yellow t-shirt", "doc_002.jpg"),
            ("puppy", "z04_receipt.jpg"),
        ];
        for (q, expected_file) in expected {
            let page = reopened
                .scoped_search_with_visual_encoder(
                    &nexus_api::ScopedSearchQuery {
                        query: q.to_owned(),
                        limit: 5,
                        ..Default::default()
                    },
                    &runner,
                    &cancel,
                )
                .unwrap();
            assert_eq!(
                page.hits.first().map(|h| h.display_name.as_str()),
                Some(expected_file),
                "expected top-1 for '{q}' to be '{expected_file}', got {:?}",
                page.hits
            );
            assert_eq!(page.hits[0].match_reason, "Visual Match");
            println!(
                "E2E NXV1 '{q}' -> {} ({}, rrf={:.4})",
                page.hits[0].display_name, page.hits[0].match_reason, page.hits[0].score
            );
        }

        for absent in ["football", "submarines on mars"] {
            let page = reopened
                .scoped_search_with_visual_encoder(
                    &nexus_api::ScopedSearchQuery {
                        query: absent.to_owned(),
                        limit: 5,
                        ..Default::default()
                    },
                    &runner,
                    &cancel,
                )
                .unwrap();
            assert!(
                page.hits.is_empty(),
                "expected [] for absent query '{absent}', got {:?}",
                page.hits
            );
            println!("E2E NXV1 absent '{absent}' -> []");
        }
    }

    let _ = fs::remove_dir_all(&base);
}
