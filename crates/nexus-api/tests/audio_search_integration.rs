//! Integration tests for offline Whisper transcript indexing, optional CLAP audio-event
//! routing (`guitar`, `dog barking`, `applause`), timestamped locators, and honest fallback (`Subphase 6.2.3`).

use nexus_api::EngineSession;
use nexus_jobs::{ResourceSnapshot, ThermalState};
use nexus_kernel::{CancelToken, NexusResult};
use nexus_media::{Transcriber, TranscriptSegment};
use nexus_semantic::{
    AudioEventEncoder, CLAP_DIM, ClapLocalRunner, EmbeddingProvider, MultiShardVectorStore,
    VectorSearchFilter, VectorShardKind,
};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

struct TestStt;
impl Transcriber for TestStt {
    fn transcribe(
        &self,
        _path: &Path,
        _language: Option<&str>,
        _cancel: &CancelToken,
    ) -> NexusResult<Vec<TranscriptSegment>> {
        Ok(vec![
            TranscriptSegment {
                start_ms: 4_000,
                end_ms: 9_500,
                text: "Let us review the encryption protocol".to_owned(),
                confidence: 0.94,
                untrusted: true,
            },
            TranscriptSegment {
                start_ms: 62_000,
                end_ms: 68_000,
                text: "Acoustic guitar solo begins here".to_owned(),
                confidence: 0.91,
                untrusted: true,
            },
        ])
    }
}

struct TestTextEmbed;
impl EmbeddingProvider for TestTextEmbed {
    fn model_id(&self) -> &str {
        "bge-small-en-v1.5-int8"
    }

    fn dim(&self) -> usize {
        384
    }

    fn embed_batch(&self, texts: &[&str], _cancel: &CancelToken) -> NexusResult<Vec<Vec<f32>>> {
        Ok(texts
            .iter()
            .map(|t| {
                let mut v = vec![0.0f32; 384];
                if t.to_ascii_lowercase().contains("encryption") {
                    v[5] = 1.0;
                } else {
                    v[15] = 1.0;
                }
                v
            })
            .collect())
    }
}

struct TestClap;
impl TestClap {
    fn basis(slot: usize) -> Vec<f32> {
        let mut v = vec![0.0f32; CLAP_DIM];
        v[slot] = 1.0;
        v
    }
}

impl AudioEventEncoder for TestClap {
    fn model_id(&self) -> &str {
        "clap-htsat-unfused-int8"
    }

    fn dim(&self) -> usize {
        CLAP_DIM
    }

    fn encode_audio_clip(&self, bytes: &[u8], _cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        if bytes.starts_with(b"GUITAR") {
            Ok(Self::basis(1))
        } else if bytes.starts_with(b"BARK") {
            Ok(Self::basis(2))
        } else if bytes.starts_with(b"APPLAUSE") {
            Ok(Self::basis(3))
        } else {
            Ok(Self::basis(4))
        }
    }

    fn encode_text_query(&self, query: &str, _cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        match query.to_ascii_lowercase().as_str() {
            "guitar" => Ok(Self::basis(1)),
            "dog barking" => Ok(Self::basis(2)),
            "applause" => Ok(Self::basis(3)),
            _ => Ok(Self::basis(400)),
        }
    }
}

#[test]
fn audio_search_indexes_transcripts_locators_and_clap_events_honestly() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let base = std::env::temp_dir().join(format!("nexus_audio_test_{nanos}"));
    let root = base.join("audio");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("talk.wav"), b"GUITAR").unwrap();
    fs::write(root.join("park.wav"), b"BARK").unwrap();
    fs::write(root.join("encore.wav"), b"APPLAUSE").unwrap();

    let mut engine = EngineSession::open_in_memory().unwrap();
    engine.open_search_in_ram().unwrap();
    engine.add_root("r-aud", "Audio", &root).unwrap();
    engine.index_root("r-aud", true, None).unwrap();
    engine.sync_search_outbox(100).unwrap();

    let talk_id = engine.exact_path_lookup("talk.wav").unwrap().unwrap();
    let park_id = engine.exact_path_lookup("park.wav").unwrap().unwrap();
    let encore_id = engine.exact_path_lookup("encore.wav").unwrap().unwrap();

    let mut vectors = MultiShardVectorStore::new(base.join("vectors")).unwrap();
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
    let critical = ResourceSnapshot {
        thermal: ThermalState::Critical,
        ..healthy
    };

    // 1. Policy pauses execution when thermal is critical.
    let paused = engine
        .index_audio_media_with_backends(
            talk_id,
            b"GUITAR",
            &critical,
            2,
            &mut vectors,
            Some(&TestStt),
            Some(&TestTextEmbed),
            Some(&TestClap),
        )
        .unwrap();
    assert_eq!(paused.status, "paused");

    // 2. Missing CLAP weights report unavailable honestly.
    let missing_clap = ClapLocalRunner::new(base.join("missing-clap"));
    let unavail = engine
        .index_audio_media_with_backends::<TestStt, TestTextEmbed, _>(
            talk_id,
            b"GUITAR",
            &healthy,
            2,
            &mut vectors,
            None,
            None,
            Some(&missing_clap),
        )
        .unwrap();
    assert_eq!(unavail.status, "unavailable");
    assert_eq!(unavail.audio_event_vectors_indexed, 0);

    // 3. Index spoken transcripts + text_semantic + CLAP audio events.
    let res = engine
        .index_audio_media_with_backends(
            talk_id,
            b"GUITAR",
            &healthy,
            2,
            &mut vectors,
            Some(&TestStt),
            Some(&TestTextEmbed),
            Some(&TestClap),
        )
        .unwrap();
    assert_eq!(res.status, "indexed");
    assert_eq!(res.transcript_chunks_indexed, 2);
    assert_eq!(res.text_vectors_indexed, 2);
    assert_eq!(res.audio_event_vectors_indexed, 1);

    engine
        .index_audio_media_with_backends::<TestStt, TestTextEmbed, _>(
            park_id,
            b"BARK",
            &healthy,
            2,
            &mut vectors,
            None,
            None,
            Some(&TestClap),
        )
        .unwrap();
    engine
        .index_audio_media_with_backends::<TestStt, TestTextEmbed, _>(
            encore_id,
            b"APPLAUSE",
            &healthy,
            2,
            &mut vectors,
            None,
            None,
            Some(&TestClap),
        )
        .unwrap();

    // 4. Timestamped locators persisted and returned in chronological order.
    let locs = engine.list_media_locators(talk_id).unwrap();
    assert_eq!(locs.len(), 2);
    assert_eq!(locs[0].start_ms, 4_000);
    assert_eq!(locs[0].end_ms, 9_500);
    assert_eq!(locs[1].start_ms, 62_000);

    // 5. CLAP audio-event routing + calibrated min_score noise cutoff.
    let filter = VectorSearchFilter {
        limit: 5,
        ..Default::default()
    };
    let cancel = CancelToken::new();
    let clap = TestClap;
    assert_eq!(
        vectors
            .search_shard(
                VectorShardKind::AudioEvent,
                &clap.encode_text_query("guitar", &cancel).unwrap(),
                &filter,
                None
            )
            .unwrap()[0]
            .file_id
            .0,
        talk_id
    );
    assert_eq!(
        vectors
            .search_shard(
                VectorShardKind::AudioEvent,
                &clap.encode_text_query("dog barking", &cancel).unwrap(),
                &filter,
                None
            )
            .unwrap()[0]
            .file_id
            .0,
        park_id
    );
    assert_eq!(
        vectors
            .search_shard(
                VectorShardKind::AudioEvent,
                &clap.encode_text_query("applause", &cancel).unwrap(),
                &filter,
                None
            )
            .unwrap()[0]
            .file_id
            .0,
        encore_id
    );
    assert!(
        vectors
            .search_shard(
                VectorShardKind::AudioEvent,
                &clap.encode_text_query("helicopter", &cancel).unwrap(),
                &filter,
                None
            )
            .unwrap()
            .is_empty()
    );

    let _ = fs::remove_dir_all(&base);
}
