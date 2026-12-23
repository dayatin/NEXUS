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
