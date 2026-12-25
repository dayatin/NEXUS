//! Integration tests for offline visual/keyframe indexing, query routing, `min_score`
//! cutoff filtering, policy pausing, and graceful `ModelUnavailable` degradation (`Subphase 6.2.2`).

use nexus_api::EngineSession;
use nexus_documents::{OcrEngine, OcrResult};
use nexus_jobs::{ResourceSnapshot, ThermalState};
use nexus_kernel::{CancelToken, NexusResult};
use nexus_semantic::{
    MultiShardVectorStore, SIGLIP_DIM, SigLipLocalRunner, VectorSearchFilter, VectorShardKind,
    VisualEncoder,
};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

struct TestSigLip;

impl TestSigLip {
    fn basis(slot: usize) -> Vec<f32> {
        let mut v = vec![0.0f32; SIGLIP_DIM];
        v[slot] = 1.0;
        v
    }
}

impl VisualEncoder for TestSigLip {
    fn model_id(&self) -> &str {
        "siglip-base-patch16-224-int8"
    }

    fn dim(&self) -> usize {
        SIGLIP_DIM
    }

    fn encode_image(&self, bytes: &[u8], _cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        if bytes.starts_with(b"REDCAR") {
            Ok(Self::basis(10))
        } else if bytes.starts_with(b"PUPPY") {
            Ok(Self::basis(20))
        } else if bytes.starts_with(b"FOOTBALL") {
            Ok(Self::basis(30))
        } else {
            Ok(Self::basis(40))
        }
    }

    fn encode_text_query(&self, query: &str, _cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        match query.to_ascii_lowercase().as_str() {
            "red car" => Ok(Self::basis(10)),
            "puppy" => Ok(Self::basis(20)),
            "football" => Ok(Self::basis(30)),
            _ => Ok(Self::basis(700)),
        }
    }
}

struct TestOcr;
impl OcrEngine for TestOcr {
    fn recognize_image(
        &self,
        _image_bytes: &[u8],
        language: &str,
        _cancel: &CancelToken,
    ) -> NexusResult<OcrResult> {
        Ok(OcrResult {
            text: "Parking permit A-14".to_owned(),
            confidence: 0.9,
            language: language.to_owned(),
            untrusted: true,
        })
    }
}

#[test]
fn visual_search_routes_queries_keyframes_min_score_and_honest_fallback() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("nexus_vis_test_{nanos}"));
    let root = base.join("media");
    let vec_dir = base.join("vectors");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("car.png"), b"REDCAR").unwrap();
    fs::write(root.join("dog.jpg"), b"PUPPY").unwrap();
    fs::write(root.join("match.mp4"), b"MP4").unwrap();

    let mut engine = EngineSession::open_in_memory().unwrap();
    engine.open_search_in_ram().unwrap();
    engine.add_root("r-vis", "Media", &root).unwrap();
    engine.index_root("r-vis", true, None).unwrap();
    engine.sync_search_outbox(100).unwrap();

    let car_id = engine.exact_path_lookup("car.png").unwrap().unwrap();
    let dog_id = engine.exact_path_lookup("dog.jpg").unwrap().unwrap();
    let vid_id = engine.exact_path_lookup("match.mp4").unwrap().unwrap();

    let mut vectors = MultiShardVectorStore::new(&vec_dir).unwrap();
    let encoder = TestSigLip;
    let ocr = TestOcr;
    let cancel = CancelToken::new();

    let healthy = ResourceSnapshot {
        on_ac_power: true,
        battery_pct: 100,
        thermal: ThermalState::Nominal,
        ram_free_pct: 70,
        metered_network: false,
        offline: true,
        disk_free_bytes: 10 * 1024 * 1024 * 1024,
        cache_used_bytes: 0,
        cache_cap_bytes: 512 * 1024 * 1024,
    };
    let low_battery = ResourceSnapshot {
        on_ac_power: false,
        battery_pct: 10,
        ..healthy
    };

    // 1. Policy pauses visual indexing under low battery.
    let paused = engine
        .index_visual_media_with_backends(
            car_id,
            &[(0, b"REDCAR")],
            &[],
            0,
            &low_battery,
            2,
            &mut vectors,
            &encoder,
            Some(&ocr),
        )
        .unwrap();
    assert_eq!(paused.status, "paused");
    assert_eq!(paused.visual_vectors_indexed, 0);

    // 2. Graceful honest degradation when Visual Search Pack is not installed.
    let missing_runner = SigLipLocalRunner::new(base.join("missing-pack"));
    let unavail = engine
        .index_visual_media_with_backends::<_, TestOcr>(
            car_id,
            &[(0, b"REDCAR")],
            &[],
            0,
            &healthy,
            2,
            &mut vectors,
            &missing_runner,
            None,
        )
        .unwrap();
    assert_eq!(unavail.status, "unavailable");
    assert_eq!(unavail.visual_vectors_indexed, 0);

    // 3. Index two images (with OCR) and a video with scene_boundaries keyframes.
    let r_car = engine
        .index_visual_media_with_backends(
            car_id,
            &[(0, b"REDCAR")],
            &[],
            0,
            &healthy,
            2,
            &mut vectors,
            &encoder,
            Some(&ocr),
        )
        .unwrap();
    assert_eq!(r_car.visual_vectors_indexed, 1);
    assert_eq!(r_car.ocr_chunks_indexed, 1);

    engine
        .index_visual_media_with_backends::<_, TestOcr>(
            dog_id,
            &[(0, b"PUPPY")],
            &[],
            0,
            &healthy,
            2,
            &mut vectors,
            &encoder,
            None,
        )
        .unwrap();

    let r_vid = engine
        .index_visual_media_with_backends::<_, TestOcr>(
            vid_id,
            &[(0, b"INTRO"), (15_000, b"FOOTBALL")],
            &[0, 15_000],
            20_000,
            &healthy,
            2,
            &mut vectors,
            &encoder,
            None,
        )
        .unwrap();
    assert_eq!(r_vid.visual_vectors_indexed, 2);

    // 4. Verify "red car", "puppy", and "football" routing + exact video timestamp_ms.
    let filter = VectorSearchFilter {
        limit: 5,
        ..Default::default()
    };
    let red_car_hits = vectors
        .search_shard(
            VectorShardKind::VisualSemantic,
            &encoder.encode_text_query("red car", &cancel).unwrap(),
            &filter,
            None,
        )
        .unwrap();
    assert_eq!(red_car_hits.len(), 1);
    assert_eq!(red_car_hits[0].file_id.0, car_id);

    let puppy_hits = vectors
        .search_shard(
            VectorShardKind::VisualSemantic,
            &encoder.encode_text_query("puppy", &cancel).unwrap(),
            &filter,
            None,
        )
        .unwrap();
    assert_eq!(puppy_hits.len(), 1);
    assert_eq!(puppy_hits[0].file_id.0, dog_id);

    let football_hits = vectors
        .search_shard(
            VectorShardKind::VisualSemantic,
            &encoder.encode_text_query("football", &cancel).unwrap(),
            &filter,
            None,
        )
        .unwrap();
    assert_eq!(football_hits.len(), 1);
    assert_eq!(football_hits[0].file_id.0, vid_id);
    assert_eq!(football_hits[0].timestamp_ms, Some(15_000));

    // 5. Unrelated noise query returns [] via calibrated min_score cutoff.
    let noise_hits = vectors
        .search_shard(
            VectorShardKind::VisualSemantic,
            &encoder
                .encode_text_query("submarines on mars", &cancel)
                .unwrap(),
            &filter,
            None,
        )
        .unwrap();
    assert!(noise_hits.is_empty());

    let _ = fs::remove_dir_all(&base);
}

fn build_solid_bmp_24(width: u32, height: u32, r: u8, g: u8, b: u8) -> Vec<u8> {
    let row_stride = ((width as usize) * 3).div_ceil(4) * 4;
    let pixel_bytes = row_stride * (height as usize);
    let file_size = 54 + pixel_bytes;
    let mut out = Vec::with_capacity(file_size);
    // BITMAPFILEHEADER (14 bytes)
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());
    // BITMAPINFOHEADER (40 bytes)
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&24u16.to_le_bytes()); // bpp
    out.extend_from_slice(&0u32.to_le_bytes()); // BI_RGB
    out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    for _ in 0..height {
        for _ in 0..width {
            // BMP stores BGR
            out.push(b);
            out.push(g);
            out.push(r);
        }
        let pad = row_stride - (width as usize) * 3;
        out.resize(out.len() + pad, 0);
    }
    out
}

#[test]
fn real_bmp_content_retrieval_persistence_permissions_and_fused_filters() {
    use nexus_api::ScopedSearchQuery;
    use nexus_kernel::{FileId, NexusErrorCode, RootId};
    use nexus_semantic::{ChunkModality, ShardVectorHit};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("nexus_vis_real_{nanos}"));
    let db_dir = base.join("db");
    let tantivy_dir = base.join("tantivy");
    let root = base.join("media");
    fs::create_dir_all(&db_dir).unwrap();
    fs::create_dir_all(root.join("Private")).unwrap();
    fs::create_dir_all(root.join("Hidden")).unwrap();

    // Real 24-bit BI_RGB BMP pixels with completely UNRELATED filenames.
    fs::write(
        root.join("x9a7f.bmp"),
        build_solid_bmp_24(16, 16, 30, 195, 45),
    )
    .unwrap(); // green
    fs::write(
        root.join("doc_002.bmp"),
        build_solid_bmp_24(16, 16, 240, 225, 25),
    )
    .unwrap(); // yellow
    fs::write(
        root.join("inv_88.bmp"),
        build_solid_bmp_24(16, 16, 220, 25, 25),
    )
    .unwrap(); // red
    fs::write(
        root.join("Private").join("secret_99.bmp"),
        build_solid_bmp_24(16, 16, 240, 225, 25),
    )
    .unwrap(); // yellow inside locked folder
    fs::write(
        root.join("Hidden").join("h_12.bmp"),
        build_solid_bmp_24(16, 16, 220, 25, 25),
    )
    .unwrap(); // red inside hidden folder
    fs::write(root.join("clip_01.mp4"), b"MP4HEADER").unwrap();

    let db_path = db_dir.join("nexus.sqlite");
    let cancel = CancelToken::new();

    // 1. Open persistent DB in <base>/db/nexus.sqlite and confirm sibling vectors dir.
    let (green_id, yellow_id, red_id, locked_id, hidden_id, vid_id) = {
        let mut engine = EngineSession::open(&db_path).unwrap();
        let status = engine.get_multimodal_index_status().unwrap();
        if std::env::var_os("NEXUS_VECTORS_DIR").is_none() {
            let expected_vec = base.join("vectors");
            assert_eq!(
                std::path::PathBuf::from(&status.vectors_dir),
                expected_vec,
                "vectors dir should derive as sibling <dataDir>/vectors rather than temp_dir"
            );
        }

        engine.open_search_dir(&tantivy_dir).unwrap();
        engine.add_root("r-real", "RealMedia", &root).unwrap();
        engine.index_root("r-real", true, None).unwrap();
        engine.sync_search_outbox(100).unwrap();

        let green_id = engine.exact_path_lookup("x9a7f.bmp").unwrap().unwrap();
        let yellow_id = engine.exact_path_lookup("doc_002.bmp").unwrap().unwrap();
        let red_id = engine.exact_path_lookup("inv_88.bmp").unwrap().unwrap();
        let locked_id = engine
            .exact_path_lookup("Private/secret_99.bmp")
            .unwrap()
            .unwrap();
        let hidden_id = engine
            .exact_path_lookup("Hidden/h_12.bmp")
            .unwrap()
            .unwrap();
        let vid_id = engine.exact_path_lookup("clip_01.mp4").unwrap().unwrap();

        // 2. Verify unrelated-filename retrieval strictly by pixel color content.
        let green_page = engine
            .scoped_search(
                &ScopedSearchQuery {
                    query: "green".to_owned(),
                    limit: 10,
                    ..Default::default()
                },
                &cancel,
            )
            .unwrap();
        assert_eq!(green_page.hits.len(), 1);
        assert_eq!(green_page.hits[0].file_id, green_id);
        assert_eq!(green_page.hits[0].match_reason, "Color Match");

        // 3. Incremental re-indexing must NOT duplicate color chunks.
        engine.index_root("r-real", true, None).unwrap();
        engine.sync_search_outbox(100).unwrap();
        let dup_check = engine
            .persist_color_tags(green_id, &["green".to_owned()])
            .unwrap();
        assert_eq!(dup_check.label_chunks_added, 0);

        (green_id, yellow_id, red_id, locked_id, hidden_id, vid_id)
    };

    // 4. Persistence across close/reopen (no re-index!) + permission enforcement on lexical & fused vector hits.
    {
        let mut reopened = EngineSession::open(&db_path).unwrap();
        reopened.open_search_dir(&tantivy_dir).unwrap();

        reopened.lock_folder("r-real", "Private", "2468").unwrap();
        reopened.hide_folder("r-real", "Hidden").unwrap();

        let yellow_page = reopened
            .scoped_search(
                &ScopedSearchQuery {
                    query: "yellow".to_owned(),
                    limit: 10,
                    ..Default::default()
                },
                &cancel,
            )
            .unwrap();
        let yellow_ids: Vec<u64> = yellow_page.hits.iter().map(|h| h.file_id).collect();
        assert_eq!(yellow_ids, vec![yellow_id]);
        assert!(!yellow_ids.contains(&locked_id));

        let red_page = reopened
            .scoped_search(
                &ScopedSearchQuery {
                    query: "red".to_owned(),
                    limit: 10,
                    ..Default::default()
                },
                &cancel,
            )
            .unwrap();
        let red_ids: Vec<u64> = red_page.hits.iter().map(|h| h.file_id).collect();
        assert_eq!(red_ids, vec![red_id]);
        assert!(!red_ids.contains(&hidden_id));

        // 5. Fused vector-only hits must enforce locked/hidden folders, modality, and size filters.
        let root_id = RootId("r-real".to_owned());
        let vector_hits = vec![
            ShardVectorHit {
                shard: VectorShardKind::VisualSemantic,
                chunk_id: 1,
                file_id: FileId(green_id),
                root_id: root_id.clone(),
                modality: ChunkModality::Image,
                score: 0.90,
                timestamp_ms: None,
            },
            ShardVectorHit {
                shard: VectorShardKind::VisualSemantic,
                chunk_id: 2,
                file_id: FileId(locked_id),
                root_id: root_id.clone(),
                modality: ChunkModality::Image,
                score: 0.95,
                timestamp_ms: None,
            },
            ShardVectorHit {
                shard: VectorShardKind::VisualSemantic,
                chunk_id: 3,
                file_id: FileId(hidden_id),
                root_id: root_id.clone(),
                modality: ChunkModality::Image,
                score: 0.94,
                timestamp_ms: None,
            },
            ShardVectorHit {
                shard: VectorShardKind::VisualSemantic,
                chunk_id: 4,
                file_id: FileId(vid_id),
                root_id,
                modality: ChunkModality::VideoScene,
                score: 0.93,
                timestamp_ms: Some(5_000),
            },
        ];

        let fused = reopened
            .scoped_search_fused(
                &ScopedSearchQuery {
                    query: "unrelated_semantic_probe".to_owned(),
                    modalities: vec!["images".to_owned()],
                    min_bytes: Some(54),
                    limit: 10,
                    ..Default::default()
                },
                &vector_hits,
                &cancel,
            )
            .unwrap();
        assert_eq!(fused.hits.len(), 1);
        assert_eq!(fused.hits[0].file_id, green_id);
        assert_eq!(fused.hits[0].match_reason, "Visual Match");
    }

    // 6. Confirm SigLipLocalRunner honestly reports ModelUnavailable even when weights file exists.
    let fake_pack = base.join("siglip-pack");
    fs::create_dir_all(&fake_pack).unwrap();
    fs::write(fake_pack.join("model.onnx"), b"stub").unwrap();
    let runner = SigLipLocalRunner::new(&fake_pack);
    let img_err = runner.encode_image(b"pixels", &cancel).unwrap_err();
    assert_eq!(img_err.code, NexusErrorCode::ModelUnavailable);
    let txt_err = runner
        .encode_text_query("yellow t-shirt", &cancel)
        .unwrap_err();
    assert_eq!(txt_err.code, NexusErrorCode::ModelUnavailable);

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn subphase_18_3_verified_gate_multimodal_search_and_delete_pruning() {
    use nexus_api::ScopedSearchQuery;
    use nexus_kernel::{FileId, RootId};
    use nexus_semantic::{ChunkModality, VectorRecord};

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("nexus_vis_183_{nanos}"));
    let db_dir = base.join("db");
    let tantivy_dir = base.join("tantivy");
    let models_dir = base.join("models");
    let vectors_dir = base.join("vectors");
    let pack_dir = models_dir.join("visual-search");
    let root = base.join("media");
    fs::create_dir_all(&db_dir).unwrap();
    fs::create_dir_all(&root).unwrap();

    let car_path = root.join("img_0091.png");
    fs::write(&car_path, b"REDCAR").unwrap();
    fs::write(root.join("note.txt"), b"ordinary text").unwrap();

    let db_path = db_dir.join("nexus.sqlite");
    let cancel = CancelToken::new();

    // 1. Seed a real vector shard and verify EngineSession auto-opens it & enforces SHA-256 gating.
    let car_id = {
        let mut engine = EngineSession::open(&db_path).unwrap();
        engine.set_multimodal_dirs(Some(vectors_dir.clone()), Some(models_dir.clone()));
        engine.open_search_dir(&tantivy_dir).unwrap();
        engine.add_root("r-183", "Media", &root).unwrap();
        engine.index_root("r-183", true, None).unwrap();
        engine.sync_search_outbox(100).unwrap();

        let car_id = engine.exact_path_lookup("img_0091.png").unwrap().unwrap();

        // Populate visual_semantic.nxv1 directly on disk then reload through EngineSession.
        let mut store = MultiShardVectorStore::open_dir(&vectors_dir).unwrap();
        store
            .upsert(
                VectorShardKind::VisualSemantic,
                "siglip-base-patch16-224-int8",
                VectorRecord {
                    chunk_id: 1,
                    file_id: FileId(car_id),
                    root_id: &RootId("r-183".to_owned()),
                    modality: ChunkModality::Image,
                    embedding: &TestSigLip::basis(10),
                },
                None,
            )
            .unwrap();
        store.save_all().unwrap();
        engine.open_multishard_vectors(&vectors_dir).unwrap();
        assert_eq!(
            engine.get_multimodal_index_status().unwrap().visual_vectors,
            1
        );

        // Verified pack gate: missing -> None, unverified -> None, mismatch -> None, verified -> Some!
        assert!(engine.verified_siglip_runner().is_none());
        fs::create_dir_all(&pack_dir).unwrap();
        let model_file = pack_dir.join("vision_model_int8.onnx");
        fs::write(&model_file, b"onnx-stub").unwrap();
        assert!(engine.verified_siglip_runner().is_none()); // unverified
        fs::write(
            pack_dir.join("SHA256SUM"),
            "0000000000000000000000000000000000000000000000000000000000000000  vision_model_int8.onnx\n",
        )
        .unwrap();
        assert!(engine.verified_siglip_runner().is_none()); // mismatch
        let digest = nexus_ai::compute_file_sha256_hex(&model_file).unwrap();
        fs::write(
            pack_dir.join("SHA256SUM"),
            format!("{digest}  vision_model_int8.onnx\n"),
        )
        .unwrap();
        assert!(engine.verified_siglip_runner().is_some()); // verified!

        // Without compiled siglip-ort runtime, scoped_search_multimodal degrades cleanly to lexical.
        let fallback = engine
            .scoped_search_multimodal(
                &ScopedSearchQuery {
                    query: "red car".to_owned(),
                    limit: 10,
                    ..Default::default()
                },
                &cancel,
            )
            .unwrap();
        assert!(fallback.hits.is_empty());

        // With an active encoder, scoped_search_with_visual_encoder retrieves img_0091.png as Visual Match.
        let hit_page = engine
            .scoped_search_with_visual_encoder(
                &ScopedSearchQuery {
                    query: "red car".to_owned(),
                    modalities: vec!["images".to_owned()],
                    limit: 10,
                    ..Default::default()
                },
                &TestSigLip,
                &cancel,
            )
            .unwrap();
        assert_eq!(hit_page.hits.len(), 1);
        assert_eq!(hit_page.hits[0].file_id, car_id);
        assert_eq!(hit_page.hits[0].match_reason, "Visual Match");

        // Deleting the file from disk + re-running index_root auto-prunes its vector from NXV1!
        fs::remove_file(&car_path).unwrap();
        let summary = engine.index_root("r-183", true, None).unwrap();
        assert_eq!(summary.removed, 1);
        assert_eq!(
            engine.get_multimodal_index_status().unwrap().visual_vectors,
            0
        );

        // Subphase 18.4: incremental batch indexer skips hidden/locked folders & already-indexed files.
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
        let low_battery = nexus_jobs::ResourceSnapshot {
            on_ac_power: false,
            battery_pct: 10,
            ..healthy
        };
        fs::write(root.join("new_dog.jpg"), b"PUPPY").unwrap();
        fs::create_dir_all(root.join("Hidden")).unwrap();
        fs::write(root.join("Hidden").join("skip.jpg"), b"REDCAR").unwrap();
        engine.hide_folder("r-183", "Hidden").unwrap();
        engine.index_root("r-183", true, None).unwrap();
        let paused = engine
            .index_visual_images_with_encoder("r-183", &low_battery, 10, &TestSigLip)
            .unwrap();
        assert_eq!(paused.status, "paused");
        assert_eq!(paused.visual_vectors_indexed, 0);
        let first = engine
            .index_visual_images_with_encoder("r-183", &healthy, 10, &TestSigLip)
            .unwrap();
        assert_eq!(first.visual_vectors_indexed, 1);
        let second = engine
            .index_visual_images_with_encoder("r-183", &healthy, 10, &TestSigLip)
            .unwrap();
        assert_eq!(second.visual_vectors_indexed, 0);
        car_id
    };

    // 2. Reopen session and confirm incremental vector persisted cleanly on disk.
    let mut reopened = EngineSession::open(&db_path).unwrap();
    reopened.set_multimodal_dirs(Some(vectors_dir), Some(models_dir));
    assert_eq!(
        reopened
            .get_multimodal_index_status()
            .unwrap()
            .visual_vectors,
        1
    );
    let _ = car_id;

    let _ = fs::remove_dir_all(&base);
}
