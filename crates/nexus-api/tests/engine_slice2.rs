//! Integration tests for `nexus-api` `EngineSession` Slice 2 (`S2-P2.2-02`).

use nexus_api::{CollectionDto, EngineSession, SearchRequestDto};
use nexus_domain::CollectionKind;
use nexus_kernel::NexusErrorCode;
use nexus_storage::collections::SmartCollectionRule;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus-api-{tag}-{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn engine_slice2_search_tags_collections_duplicates_and_previews() {
    let base = temp_dir("slice2");
    let root = base.join("library");
    fs::create_dir_all(&root).expect("mkdir");
    fs::write(root.join("alpha_report.md"), "# Quarterly\nNexus summary").expect("write md");
    fs::write(root.join("dup_a.txt"), "identical-bytes-payload").expect("write dup_a");
    fs::write(root.join("dup_b.txt"), "identical-bytes-payload").expect("write dup_b");
    fs::write(root.join("scan.pdf"), b"%PDF-1.4 mock").expect("write pdf");

    let mut engine = EngineSession::open_in_memory().expect("open engine");
    engine.open_search_in_ram().expect("open search");
    engine.add_root("r1", "Library", &root).expect("add root");
    let rep = engine.index_root("r1", true, None).expect("index");
    assert_eq!(rep.indexed, 4);

    // Sync outbox -> Tantivy search + exact path lookup
    let synced = engine.sync_search_outbox(50).expect("sync outbox");
    assert_eq!(synced.upserted, 4);
    assert_eq!(engine.search_doc_count().expect("doc count"), 4);

    let exact = engine
        .exact_path_lookup("alpha_report.md")
        .expect("exact")
        .expect("found");
    let hits = engine
        .search_files(&SearchRequestDto {
            text: "alpha".to_owned(),
            ext: Some("md".to_owned()),
            limit: 10,
            ..SearchRequestDto::default()
        })
        .expect("search");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].file_id, exact);

    let page = engine
        .search_files_page(
            &SearchRequestDto {
                text: "alpha".to_owned(),
                limit: 10,
                offset: 0,
                ..SearchRequestDto::default()
            },
            &nexus_kernel::CancelToken::new(),
        )
        .expect("search_files_page");
    assert_eq!(page.total_hits, 1);
    assert_eq!(page.hits.len(), 1);
    assert_eq!(page.hits[0].display_name, "alpha_report.md");
    assert_eq!(page.facets.by_ext[0].value, "md");
    assert_eq!(page.facets.by_ext[0].count, 1);

    // Tags + collections + smart collection
    engine.add_tag("finance", Some("teal")).expect("add tag");
    engine.attach_tag(exact, "finance").expect("attach");
    assert_eq!(
        engine.list_tags_for_file(exact).expect("tags"),
        vec!["finance".to_owned()]
    );
    assert!(engine.detach_tag(exact, "finance").expect("detach"));
    assert!(engine.list_tags_for_file(exact).expect("tags").is_empty());

    engine
        .create_collection(&CollectionDto {
            id: "c-md".to_owned(),
            name: "Markdown".to_owned(),
            kind: CollectionKind::Smart,
            rule_json: Some(r#"{"ext":"md"}"#.to_owned()),
            created_at_ms: 0,
        })
        .expect("create col");
    assert!(engine.get_collection("c-md").expect("get col").is_some());
    let cols = engine.list_collections().expect("list cols");
    assert_eq!(cols.len(), 1);
    assert_eq!(cols[0].id, "c-md");
    let matched = engine
        .eval_smart_collection(
            &SmartCollectionRule {
                ext: Some("md".to_owned()),
                ..SmartCollectionRule::default()
            },
            20,
        )
        .expect("eval smart");
    assert_eq!(matched.len(), 1);
    assert!(engine.delete_collection("c-md").expect("del col"));
    assert!(engine.list_collections().expect("empty cols").is_empty());

    // Exact SHA-256 duplicates
    let dupes = engine.find_duplicates().expect("dupes");
    assert_eq!(dupes.len(), 1);
    assert_eq!(dupes[0].files.len(), 2);
    assert_eq!(dupes[0].reclaimable_bytes, 23);

    // Rebuild parity
    assert_eq!(engine.rebuild_search_index().expect("rebuild"), 4);

    // Text preview succeeds with untrusted=true; binary PDF fails honestly!
    let preview = engine
        .extract_text_preview(exact, 64 * 1024)
        .expect("preview");
    assert!(preview.untrusted);
    assert_eq!(preview.headings, vec!["Quarterly".to_owned()]);
    assert!(!preview.chunks.is_empty());

    let pdf_id = engine
        .exact_path_lookup("scan.pdf")
        .expect("pdf lookup")
        .expect("pdf id");
    let err = engine
        .extract_text_preview(pdf_id, 64 * 1024)
        .expect_err("pdf text extraction unavailable honestly");
    assert_eq!(err.code, NexusErrorCode::ModelUnavailable);

    // Unified preview_file handles PDF header, PNG header, and text honestly (`S4-P4.2-01`).
    match engine
        .preview_file(pdf_id, 64 * 1024)
        .expect("pdf header preview")
    {
        nexus_api::FilePreviewDto::PdfHeader {
            version,
            is_page_count_exact,
            ..
        } => {
            assert_eq!(version, "1.4");
            assert!(!is_page_count_exact);
        }
        other => panic!("expected PdfHeader, got {other:?}"),
    }

    let mut png = vec![0u8; 24];
    png[0..8].copy_from_slice(b"\x89PNG\r\n\x1a\n");
    png[12..16].copy_from_slice(b"IHDR");
    png[16..20].copy_from_slice(&128u32.to_be_bytes());
    png[20..24].copy_from_slice(&64u32.to_be_bytes());
    fs::write(root.join("icon.png"), &png).expect("write png");
    engine.index_root("r1", true, None).expect("reindex png");
    engine.sync_search_outbox(50).expect("sync png");
    let png_id = engine
        .exact_path_lookup("icon.png")
        .expect("png")
        .expect("id");
    match engine.preview_file(png_id, 64 * 1024).expect("png preview") {
        nexus_api::FilePreviewDto::ImageHeader {
            format,
            width,
            height,
            safe_for_decode,
            ..
        } => {
            assert_eq!(
                (format.as_str(), width, height, safe_for_decode),
                ("png", 128, 64, true)
            );
        }
        other => panic!("expected ImageHeader, got {other:?}"),
    }

    let mut wav = vec![0u8; 44];
    wav[0..4].copy_from_slice(b"RIFF");
    wav[8..12].copy_from_slice(b"WAVE");
    wav[12..16].copy_from_slice(b"fmt ");
    wav[16..20].copy_from_slice(&16u32.to_le_bytes());
    wav[20..22].copy_from_slice(&1u16.to_le_bytes());
    wav[22..24].copy_from_slice(&1u16.to_le_bytes());
    wav[24..28].copy_from_slice(&16_000u32.to_le_bytes());
    wav[28..32].copy_from_slice(&32_000u32.to_le_bytes());
    wav[36..40].copy_from_slice(b"data");
    wav[40..44].copy_from_slice(&32_000u32.to_le_bytes());
    fs::write(root.join("clip.wav"), &wav).expect("write wav");

    let mut cd = vec![0u8; 46];
    cd[0..4].copy_from_slice(b"PK\x01\x02");
    cd[20..24].copy_from_slice(&10u32.to_le_bytes());
    cd[24..28].copy_from_slice(&20u32.to_le_bytes());
    cd[28..30].copy_from_slice(&5u16.to_le_bytes());
    cd.extend_from_slice(b"a.txt");
    let mut eocd = vec![0u8; 22];
    eocd[0..4].copy_from_slice(b"PK\x05\x06");
    eocd[12..16].copy_from_slice(&(cd.len() as u32).to_le_bytes());
    cd.extend_from_slice(&eocd);
    fs::write(root.join("bundle.zip"), &cd).expect("write zip");

    fs::write(root.join("report.docx"), b"not-yet-supported").expect("write docx");
    fs::write(
        root.join("captions.srt"),
        "1\n00:00:01,000 --> 00:00:03,000\nHello NEXUS subtitles\n",
    )
    .expect("write srt");

    engine.index_root("r1", true, None).expect("reindex av/zip");
    engine.sync_search_outbox(50).expect("sync av/zip");

    let srt_id = engine
        .exact_path_lookup("captions.srt")
        .expect("srt")
        .expect("id");
    match engine.preview_file(srt_id, 64 * 1024).expect("srt preview") {
        nexus_api::FilePreviewDto::Text(text) => {
            assert!(text.untrusted);
            assert!(
                text.chunks
                    .iter()
                    .any(|c| c.text.contains("Hello NEXUS subtitles"))
            );
        }
        other => panic!("expected Text preview for .srt, got {other:?}"),
    }

    let wav_id = engine
        .exact_path_lookup("clip.wav")
        .expect("wav")
        .expect("id");
    match engine.preview_file(wav_id, 64 * 1024).expect("wav preview") {
        nexus_api::FilePreviewDto::AudioVideoHeader {
            format,
            duration_ms,
            safe_for_decode,
            ..
        } => {
            assert_eq!(format, "wav");
            assert_eq!(duration_ms, Some(1_000));
            assert!(safe_for_decode);
        }
        other => panic!("expected AudioVideoHeader, got {other:?}"),
    }

    let zip_id = engine
        .exact_path_lookup("bundle.zip")
        .expect("zip")
        .expect("id");
    match engine.preview_file(zip_id, 64 * 1024).expect("zip preview") {
        nexus_api::FilePreviewDto::ArchiveListing {
            format,
            total_entries,
            entries,
            ..
        } => {
            assert_eq!(format, "zip");
            assert_eq!(total_entries, 1);
            assert_eq!(entries[0].path, "a.txt");
        }
        other => panic!("expected ArchiveListing, got {other:?}"),
    }

    let docx_id = engine
        .exact_path_lookup("report.docx")
        .expect("docx")
        .expect("id");
    // Post-GA-08: StoredOfficeExtractor attempts real ZIP/XML parsing; non-ZIP placeholder bytes yield CorruptData.
    assert_eq!(
        engine.preview_file(docx_id, 64 * 1024).unwrap_err().code,
        NexusErrorCode::CorruptData
    );

    let mut wav = vec![0u8; 44];
    wav[0..4].copy_from_slice(b"RIFF");
    wav[8..12].copy_from_slice(b"WAVE");
    wav[12..16].copy_from_slice(b"fmt ");
    wav[16..20].copy_from_slice(&16u32.to_le_bytes());
    wav[20..22].copy_from_slice(&1u16.to_le_bytes());
    wav[22..24].copy_from_slice(&1u16.to_le_bytes());
    wav[24..28].copy_from_slice(&16_000u32.to_le_bytes());
    wav[28..32].copy_from_slice(&32_000u32.to_le_bytes());
    wav[36..40].copy_from_slice(b"data");
    wav[40..44].copy_from_slice(&32_000u32.to_le_bytes());
    fs::write(root.join("clip.wav"), &wav).expect("write wav");

    let mut cd = vec![0u8; 46];
    cd[0..4].copy_from_slice(b"PK\x01\x02");
    cd[20..24].copy_from_slice(&10u32.to_le_bytes());
    cd[24..28].copy_from_slice(&20u32.to_le_bytes());
    cd[28..30].copy_from_slice(&5u16.to_le_bytes());
    cd.extend_from_slice(b"a.txt");
    let mut eocd = vec![0u8; 22];
    eocd[0..4].copy_from_slice(b"PK\x05\x06");
    eocd[12..16].copy_from_slice(&(cd.len() as u32).to_le_bytes());
    cd.extend_from_slice(&eocd);
    fs::write(root.join("bundle.zip"), &cd).expect("write zip");

    fs::write(root.join("report.docx"), b"not-yet-supported").expect("write docx");
    fs::write(
        root.join("captions.srt"),
        "1\n00:00:01,000 --> 00:00:03,000\nHello NEXUS subtitles\n",
    )
    .expect("write srt");

    engine.index_root("r1", true, None).expect("reindex av/zip");
    engine.sync_search_outbox(50).expect("sync av/zip");

    let srt_id = engine
        .exact_path_lookup("captions.srt")
        .expect("srt")
        .expect("id");
    match engine.preview_file(srt_id, 64 * 1024).expect("srt preview") {
        nexus_api::FilePreviewDto::Text(text) => {
            assert!(text.untrusted);
            assert!(
                text.chunks
                    .iter()
                    .any(|c| c.text.contains("Hello NEXUS subtitles"))
            );
        }
        other => panic!("expected Text preview for .srt, got {other:?}"),
    }

    let wav_id = engine
        .exact_path_lookup("clip.wav")
        .expect("wav")
        .expect("id");
    match engine.preview_file(wav_id, 64 * 1024).expect("wav preview") {
        nexus_api::FilePreviewDto::AudioVideoHeader {
            format,
            duration_ms,
            safe_for_decode,
            ..
        } => {
            assert_eq!(format, "wav");
            assert_eq!(duration_ms, Some(1_000));
            assert!(safe_for_decode);
        }
        other => panic!("expected AudioVideoHeader, got {other:?}"),
    }

    let zip_id = engine
        .exact_path_lookup("bundle.zip")
        .expect("zip")
        .expect("id");
    match engine.preview_file(zip_id, 64 * 1024).expect("zip preview") {
        nexus_api::FilePreviewDto::ArchiveListing {
            format,
            total_entries,
            entries,
            ..
        } => {
            assert_eq!(format, "zip");
            assert_eq!(total_entries, 1);
            assert_eq!(entries[0].path, "a.txt");
        }
        other => panic!("expected ArchiveListing, got {other:?}"),
    }

    let docx_id = engine
        .exact_path_lookup("report.docx")
        .expect("docx")
        .expect("id");
    // Post-GA-08: StoredOfficeExtractor attempts real ZIP/XML parsing; non-ZIP placeholder bytes yield CorruptData.
    assert_eq!(
        engine.preview_file(docx_id, 64 * 1024).unwrap_err().code,
        NexusErrorCode::CorruptData
    );

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_slice2_scoped_search_multi_root_modality_size_and_date() {
    let base = temp_dir("scoped-search");
    let root_a = base.join("root_a");
    let root_b = base.join("root_b");
    let root_c = base.join("root_c");
    fs::create_dir_all(&root_a).expect("mkdir a");
    fs::create_dir_all(&root_b).expect("mkdir b");
    fs::create_dir_all(&root_c).expect("mkdir c");

    fs::write(root_a.join("small_note.md"), "short").expect("write small");
    fs::write(root_a.join("big_report.txt"), vec![b'A'; 4096]).expect("write big a");
    fs::write(root_b.join("photo.png"), vec![0u8; 2048]).expect("write png b");
    fs::write(root_b.join("audio_clip.wav"), vec![0u8; 3072]).expect("write wav b");
    fs::write(root_c.join("excluded_big.txt"), vec![b'Z'; 5000]).expect("write big c");

    let mut engine = EngineSession::open_in_memory().expect("open engine");
    engine.open_search_in_ram().expect("open search");
    engine.add_root("ra", "Root A", &root_a).expect("add ra");
    engine.add_root("rb", "Root B", &root_b).expect("add rb");
    engine.add_root("rc", "Root C", &root_c).expect("add rc");
    engine.index_root("ra", false, None).expect("idx ra");
    engine.index_root("rb", false, None).expect("idx rb");
    engine.index_root("rc", false, None).expect("idx rc");
    let synced = engine.sync_search_outbox(50).expect("sync");
    assert_eq!(synced.upserted, 5);

    let cancel = nexus_kernel::CancelToken::new();

    // Multi-root allowlist (ra + rb excludes rc)
    let page = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                root_ids: vec!["ra".to_owned(), "rb".to_owned()],
                limit: 20,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("multi-root");
    assert_eq!(page.total_hits, 4);
    assert!(page.hits.iter().all(|h| h.root_id != "rc"));

    // Modality + size range (documents >= 1024 B inside ra+rb => only big_report.txt)
    let docs_big = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                root_ids: vec!["ra".to_owned(), "rb".to_owned()],
                modalities: vec!["documents".to_owned()],
                min_bytes: Some(1024),
                max_bytes: Some(4500),
                limit: 20,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("modality+size");
    assert_eq!(docs_big.total_hits, 1);
    assert_eq!(docs_big.hits[0].display_name, "big_report.txt");
    assert_eq!(docs_big.hits[0].size_bytes, 4096);
    assert!(docs_big.hits[0].mtime_ms > 0);

    // Modality filter: images + audio inside rb
    let media = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                root_ids: vec!["rb".to_owned()],
                modalities: vec!["images".to_owned(), "audio".to_owned()],
                limit: 20,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("media");
    assert_eq!(media.total_hits, 2);

    // Future modified_after_epoch yields 0 hits
    let future = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                modified_after_epoch: Some(4_102_444_800), // year 2100
                limit: 20,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("future cutoff");
    assert_eq!(future.total_hits, 0);

    // Thumbnail descriptor validates PNG header & reserves PDF render slot.
    let mut png_bytes = Vec::new();
    png_bytes.extend_from_slice(b"\x89PNG\r\n\x1a\n");
    png_bytes.extend_from_slice(&13u32.to_be_bytes());
    png_bytes.extend_from_slice(b"IHDR");
    png_bytes.extend_from_slice(&8u32.to_be_bytes());
    png_bytes.extend_from_slice(&6u32.to_be_bytes());
    png_bytes.extend_from_slice(&[8, 2, 0, 0, 0, 0, 0, 0, 0]);
    fs::write(root_b.join("photo.png"), png_bytes).expect("rewrite png");
    engine.index_root("rb", false, None).expect("reindex png");
    let photo_id = engine
        .exact_path_lookup("photo.png")
        .expect("photo lookup")
        .expect("photo id");
    let thumb = engine
        .get_or_generate_thumbnail(photo_id, 256)
        .expect("thumb dto");
    assert_eq!(thumb.kind, "image_source");
    assert_eq!((thumb.width, thumb.height), (Some(8), Some(6)));
    assert_eq!(thumb.cache_key.len(), 24);
    assert!(thumb.cache_path.ends_with(".png"));

    // Media timeline groups image items into YYYY-MM buckets with verified dimensions.
    let timeline = engine
        .list_media_timeline(&["rb".to_owned()], "images")
        .expect("timeline");
    assert_eq!(timeline.len(), 1);
    assert_eq!(timeline[0].month_key.len(), 7);
    assert!(timeline[0].month_key.contains('-'));
    assert_eq!(timeline[0].items.len(), 1);
    assert_eq!(timeline[0].items[0].display_name, "photo.png");
    assert_eq!(
        (timeline[0].items[0].width, timeline[0].items[0].height),
        (Some(8), Some(6))
    );
    assert_eq!(timeline[0].items[0].date_source, "mtime");

    // Media intelligence extracts real PCM16 WAV waveform peaks (zero fake data).
    let mut wav = Vec::new();
    let sample_rate: u32 = 8_000;
    let num_samples: usize = 96;
    let data_bytes = (num_samples * 2) as u32;
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    wav.extend_from_slice(b"WAVE");
    wav.extend_from_slice(b"fmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes()); // PCM
    wav.extend_from_slice(&1u16.to_le_bytes()); // mono
    wav.extend_from_slice(&sample_rate.to_le_bytes());
    wav.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_bytes.to_le_bytes());
    for i in 0..num_samples {
        let s: i16 = if i % 2 == 0 { 16_384 } else { -16_384 };
        wav.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(root_b.join("audio_clip.wav"), wav).expect("rewrite wav");
    let wav_id = engine
        .exact_path_lookup("audio_clip.wav")
        .expect("wav lookup")
        .expect("wav id");
    let intel = engine.get_media_intelligence(wav_id).expect("media intel");
    assert_eq!(intel.media_kind, "audio");
    assert_eq!(intel.sample_rate_hz, Some(8_000));
    assert_eq!(intel.channels, Some(1));
    assert_eq!(intel.waveform_peaks.len(), 48);
    assert!(
        intel
            .waveform_peaks
            .iter()
            .all(|p| *p >= 0.45 && *p <= 0.55)
    );
    assert!(intel.scene_boundaries.is_empty());

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_slice2_scoped_search_fused_merges_visual_and_audio_shards_with_badges() {
    let base = std::env::temp_dir().join(format!(
        "nexus_fused_{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let root = base.join("ws");
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("report.txt"), "Quarterly roadmap review").unwrap();
    fs::write(root.join("car_photo.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    fs::write(root.join("clip.mp4"), b"\x00\x00\x00\x18ftypmp42").unwrap();

    let mut engine = EngineSession::open_in_memory().unwrap();
    engine.open_search_in_ram().unwrap();
    engine.add_root("r1", "WS", &root).unwrap();
    engine.index_root("r1", true, None).unwrap();
    engine.sync_search_outbox(100).unwrap();

    let car_id = engine.exact_path_lookup("car_photo.png").unwrap().unwrap();
    let vid_id = engine.exact_path_lookup("clip.mp4").unwrap().unwrap();

    let shard_hits = vec![
        nexus_semantic::ShardVectorHit {
            shard: nexus_semantic::VectorShardKind::VisualSemantic,
            chunk_id: 1,
            file_id: nexus_kernel::FileId(car_id),
            root_id: nexus_kernel::RootId("r1".to_owned()),
            modality: nexus_semantic::ChunkModality::Image,
            score: 0.88,
            timestamp_ms: None,
        },
        nexus_semantic::ShardVectorHit {
            shard: nexus_semantic::VectorShardKind::VisualSemantic,
            chunk_id: 2,
            file_id: nexus_kernel::FileId(vid_id),
            root_id: nexus_kernel::RootId("r1".to_owned()),
            modality: nexus_semantic::ChunkModality::VideoScene,
            score: 0.81,
            timestamp_ms: Some(15_000),
        },
    ];

    let fused = engine
        .scoped_search_fused(
            &nexus_api::ScopedSearchQuery {
                query: "roadmap".to_owned(),
                limit: 10,
                ..Default::default()
            },
            &shard_hits,
            &nexus_kernel::CancelToken::new(),
        )
        .unwrap();
    assert!(
        fused
            .hits
            .iter()
            .any(|h| h.file_id == car_id && h.match_reason == "Visual Match")
    );
    assert!(fused.hits.iter().any(|h| {
        h.file_id == vid_id
            && h.match_reason == "Visual Match"
            && h.matched_timestamp_ms == Some(15_000)
    }));

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_zero_move_favourites_toggle_and_root_filter() {
    let base = temp_dir("favourites-811");
    let root_a = base.join("pics");
    let root_b = base.join("docs");
    fs::create_dir_all(&root_a).unwrap();
    fs::create_dir_all(&root_b).unwrap();
    let img_path = root_a.join("sunset.jpg");
    let doc_path = root_b.join("notes.md");
    fs::write(&img_path, b"img-bytes").unwrap();
    fs::write(&doc_path, b"# Notes").unwrap();

    let mut engine = EngineSession::open_in_memory().unwrap();
    engine.open_search_in_ram().unwrap();
    engine.add_root("r-pics", "Pictures", &root_a).unwrap();
    engine.add_root("r-docs", "Docs", &root_b).unwrap();
    engine.index_root("r-pics", true, None).unwrap();
    engine.index_root("r-docs", true, None).unwrap();
    engine.sync_search_outbox(50).unwrap();

    let img_id = engine.exact_path_lookup("sunset.jpg").unwrap().unwrap();
    let doc_id = engine.exact_path_lookup("notes.md").unwrap().unwrap();

    // Missing file returns NotFound honestly.
    let err = engine.set_favourite(999_999, true).unwrap_err();
    assert_eq!(err.code, NexusErrorCode::NotFound);

    // Zero-move toggle adds/lists/filters/removes without touching disk originals.
    assert!(engine.set_favourite(img_id, true).unwrap());
    assert!(engine.set_favourite(doc_id, true).unwrap());
    assert!(img_path.exists() && doc_path.exists());

    let all_favs = engine.list_favourites(&[], 50, 0).unwrap();
    assert_eq!(all_favs.len(), 2);
    assert!(
        all_favs
            .iter()
            .all(|f| f.tags.iter().any(|t| t == "favourite"))
    );

    let pics_only = engine
        .list_favourites(&["r-pics".to_owned()], 50, 0)
        .unwrap();
    assert_eq!(pics_only.len(), 1);
    assert_eq!(pics_only[0].id.0, img_id);

    assert!(!engine.set_favourite(img_id, false).unwrap());
    let remaining = engine.list_favourites(&[], 50, 0).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].id.0, doc_id);

    let audit = engine.list_audit_log(20).unwrap();
    assert!(audit.iter().any(|a| a.action == "favourite_add"));
    assert!(audit.iter().any(|a| a.action == "favourite_remove"));

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_slice2_timeline_paginates_past_500_and_search_matches_substrings() {
    let base = temp_dir("paginate-substring");
    let root = base.join("media");
    let games = root.join("Games");
    fs::create_dir_all(&games).expect("mkdir games");

    // Seed 520 filler files so Games/shot.png lands past MAX_PAGE_LIMIT (500).
    for i in 0..520 {
        fs::write(root.join(format!("filler_{i:04}.txt")), "x").expect("write filler");
    }
    fs::write(games.join("shot.png"), b"\x89PNG\r\n\x1a\n").expect("write png");
    fs::write(root.join("Mersal_2017_1080p.mp4"), b"fake").expect("write mp4");
    fs::write(
        root.join("photos-Passport_(35x45).png"),
        b"\x89PNG\r\n\x1a\n",
    )
    .expect("write passport");

    let mut engine = EngineSession::open(base.join("db.sqlite")).expect("open");
    engine
        .open_search_dir(base.join("tantivy"))
        .expect("open search");
    engine.add_root("r1", "Media", &root).expect("add root");
    engine.index_root("r1", false, None).expect("index");
    engine.sync_search_outbox(500).expect("sync 1");
    engine.sync_search_outbox(500).expect("sync 2");

    // Timeline MUST include Games/shot.png past row #500.
    let timeline = engine
        .list_media_timeline(&["r1".to_owned()], "images")
        .expect("timeline");
    let names: Vec<&str> = timeline
        .iter()
        .flat_map(|b| b.items.iter().map(|i| i.display_name.as_str()))
        .collect();
    assert!(
        names.contains(&"shot.png"),
        "expected shot.png past 500-row cap, got {names:?}"
    );

    // Substring search MUST match underscored/bracketed filenames & folder paths cleanly.
    let cancel = nexus_kernel::CancelToken::new();
    let res_mersal = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                query: "Mersal (2017)".to_owned(),
                limit: 10,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("search mersal");
    assert!(
        res_mersal
            .hits
            .iter()
            .any(|h| h.display_name == "Mersal_2017_1080p.mp4")
    );

    let res_pass = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                query: "passport".to_owned(),
                limit: 10,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("search passport");
    assert!(
        res_pass
            .hits
            .iter()
            .any(|h| h.display_name == "photos-Passport_(35x45).png")
    );

    let res_folder = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                query: "games".to_owned(),
                limit: 10,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("search folder");
    assert!(res_folder.hits.iter().any(|h| h.display_name == "shot.png"));

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_slice2_caches_exif_and_benchmarks_2000_row_sqlite_timeline() {
    use std::time::Instant;

    let base = temp_dir("exif-cache-bench");
    let root = base.join("photos");
    fs::create_dir_all(&root).expect("mkdir");

    // Synthetic JPEG with SOF0 (640x480) + little-endian EXIF DateTimeOriginal = 2024:05:15 08:30:00.
    let mut tiff = vec![0u8; 256];
    tiff[0..4].copy_from_slice(b"II\x2a\x00");
    tiff[4..8].copy_from_slice(&8u32.to_le_bytes());
    tiff[8..10].copy_from_slice(&2u16.to_le_bytes()); // 2 IFD0 entries
    // Model -> "Pixel 9\0" at 120
    tiff[120..128].copy_from_slice(b"Pixel 9\0");
    tiff[10..12].copy_from_slice(&0x0110u16.to_le_bytes());
    tiff[12..14].copy_from_slice(&2u16.to_le_bytes());
    tiff[14..18].copy_from_slice(&8u32.to_le_bytes());
    tiff[18..22].copy_from_slice(&120u32.to_le_bytes());
    // ExifIFD pointer -> 150
    tiff[22..24].copy_from_slice(&0x8769u16.to_le_bytes());
    tiff[24..26].copy_from_slice(&4u16.to_le_bytes());
    tiff[26..30].copy_from_slice(&1u32.to_le_bytes());
    tiff[30..34].copy_from_slice(&150u32.to_le_bytes());
    // ExifIFD: DateTimeOriginal -> "2024:05:15 08:30:00\0" at 180
    tiff[150..152].copy_from_slice(&1u16.to_le_bytes());
    tiff[180..200].copy_from_slice(b"2024:05:15 08:30:00\0");
    tiff[152..154].copy_from_slice(&0x9003u16.to_le_bytes());
    tiff[154..156].copy_from_slice(&2u16.to_le_bytes());
    tiff[156..160].copy_from_slice(&20u32.to_le_bytes());
    tiff[160..164].copy_from_slice(&180u32.to_le_bytes());

    let app1_len = (2 + 6 + tiff.len()) as u16;
    let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1];
    jpeg.extend_from_slice(&app1_len.to_be_bytes());
    jpeg.extend_from_slice(b"Exif\0\0");
    jpeg.extend_from_slice(&tiff);
    // Minimal SOF0 declaring 640x480
    jpeg.extend_from_slice(&[
        0xFF, 0xC0, 0x00, 0x0B, 0x08, 0x01, 0xE0, 0x02, 0x80, 0x01, 0x01, 0x11, 0x00,
    ]);
    fs::write(root.join("vacation.jpg"), &jpeg).expect("write exif jpeg");

    let mut engine = EngineSession::open(base.join("db.sqlite")).expect("open");
    engine
        .open_search_dir(base.join("tantivy"))
        .expect("search");
    engine.add_root("r1", "Photos", &root).expect("add root");
    engine.index_root("r1", false, None).expect("index");

    // Remove the original file to PROVE list_media_timeline reads strictly from SQLite cache!
    fs::remove_file(root.join("vacation.jpg")).expect("unlink after index");

    let timeline = engine
        .list_media_timeline(&["r1".to_owned()], "images")
        .expect("timeline");
    assert_eq!(timeline.len(), 1);
    assert_eq!(timeline[0].month_key, "2024-05");
    let item = &timeline[0].items[0];
    assert_eq!(item.date_source, "exif");
    assert_eq!(item.camera_model.as_deref(), Some("Pixel 9"));
    assert_eq!((item.width, item.height), (Some(640), Some(480)));

    // Benchmark 2,000 SQLite-cached media rows (no disk reads during timeline query).
    let mut store = nexus_storage::NexusStore::open(base.join("bench.sqlite"), 1_000).unwrap();
    store
        .upsert_root(&nexus_storage::repo::StorageRootRecord {
            id: nexus_kernel::RootId("r-bench".into()),
            label: "Bench".into(),
            canonical_uri: root.to_string_lossy().into_owned(),
            volume_uuid: None,
            availability: nexus_domain::Availability::Online,
            sync_enabled: false,
            created_at_ms: 1_000,
        })
        .unwrap();
    for i in 0..2_000u64 {
        let (fid, _) = store
            .upsert_file(
                &nexus_storage::repo::UpsertFileInput {
                    root_id: nexus_kernel::RootId("r-bench".into()),
                    rel_path: format!("Camera/IMG_{i:04}.jpg"),
                    display_name: format!("IMG_{i:04}.jpg"),
                    ext: "jpg".into(),
                    mime: "image/jpeg".into(),
                    size_bytes: 100_000 + i,
                    mtime_ms: 1_700_000_000_000 + (i as i64) * 60_000,
                    ctime_ms: None,
                    availability: nexus_domain::Availability::Online,
                },
                1_000,
            )
            .unwrap();
        store
            .upsert_media_metadata(&nexus_storage::media_meta::MediaMetadataRecord {
                file_id: fid.0,
                width: Some(4032),
                height: Some(3024),
                captured_at_ms: Some(1_700_000_000_000 + (i as i64) * 60_000),
                camera_model: Some("Pixel 9".into()),
                date_source: "exif".into(),
                updated_size_bytes: 100_000 + i,
                updated_mtime_ms: 1_700_000_000_000 + (i as i64) * 60_000,
                ..nexus_storage::media_meta::MediaMetadataRecord::default()
            })
            .unwrap();
    }
    drop(store);

    let bench_engine = EngineSession::open(base.join("bench.sqlite")).expect("open bench");
    let t0 = Instant::now();
    let bench_buckets = bench_engine
        .list_media_timeline(&["r-bench".to_owned()], "images")
        .expect("bench timeline");
    let elapsed_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let total_items: usize = bench_buckets.iter().map(|b| b.items.len()).sum();
    assert_eq!(total_items, 2_000);
    println!("BENCH_TIMELINE_2000_ROWS_MS={elapsed_ms:.2}");

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_slice2_persists_on_device_ocr_and_labels_with_honest_badges() {
    let base = temp_dir("on-device-annotations");
    let root = base.join("photos");
    fs::create_dir_all(&root).expect("mkdir");
    fs::write(root.join("IMG_9999.jpg"), b"\xff\xd8\xff\xe0").expect("write jpg");
    fs::write(root.join("Screenshot_01.png"), b"\x89PNG\r\n\x1a\n").expect("write png");

    let mut engine = EngineSession::open(base.join("db.sqlite")).expect("open");
    engine
        .open_search_dir(base.join("tantivy"))
        .expect("open search");
    engine.add_root("r1", "Photos", &root).expect("add root");
    engine.index_root("r1", false, None).expect("index");
    engine.sync_search_outbox(50).expect("sync");

    let car_id = engine.exact_path_lookup("IMG_9999.jpg").unwrap().unwrap();
    let rec_id = engine
        .exact_path_lookup("Screenshot_01.png")
        .unwrap()
        .unwrap();

    // Persist ML labels on IMG_9999.jpg (filename contains zero mention of "car").
    let ann_car = engine
        .persist_media_annotations(
            car_id,
            "",
            &["Red".to_owned(), "Car".to_owned(), "Car".to_owned()],
        )
        .expect("persist car labels");
    assert_eq!(ann_car.label_chunks_added, 1);
    assert_eq!(ann_car.ocr_chunks_added, 0);
    assert!(ann_car.search_updated);

    // Re-calling with identical payload is idempotent.
    let ann_dup = engine
        .persist_media_annotations(car_id, "", &["Red".to_owned(), "Car".to_owned()])
        .expect("persist dup");
    assert_eq!(ann_dup.label_chunks_added, 0);

    // Persist OCR text on Screenshot_01.png.
    let ann_ocr = engine
        .persist_media_annotations(rec_id, "Invoice #4092 Total $120.00", &[])
        .expect("persist ocr");
    assert_eq!(ann_ocr.ocr_chunks_added, 1);
    assert!(ann_ocr.search_updated);

    let cancel = nexus_kernel::CancelToken::new();
    let hit_car = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                query: "red car".to_owned(),
                limit: 10,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("search red car");
    assert_eq!(hit_car.hits.len(), 1);
    assert_eq!(hit_car.hits[0].display_name, "IMG_9999.jpg");
    assert_eq!(hit_car.hits[0].match_reason, "On-Device Label");

    let hit_inv = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                query: "invoice".to_owned(),
                limit: 10,
                ..nexus_api::ScopedSearchQuery::default()
            },
            &cancel,
        )
        .expect("search invoice");
    assert_eq!(hit_inv.hits.len(), 1);
    assert_eq!(hit_inv.hits[0].display_name, "Screenshot_01.png");
    assert_eq!(hit_inv.hits[0].match_reason, "OCR Text");

    let _ = fs::remove_dir_all(&base);
}

#[test]
fn engine_slice2_locked_folder_gates_gallery_folders_and_search_without_moving() {
    let base = temp_dir("locked-folders-1521");
    let root = base.join("media");
    let priv_dir = root.join("Private");
    let pub_dir = root.join("Public");
    fs::create_dir_all(&priv_dir).unwrap();
    fs::create_dir_all(&pub_dir).unwrap();

    let priv_file = priv_dir.join("secret_doc.png");
    let pub_file = pub_dir.join("beach.png");
    let priv_bytes = b"\x89PNG\r\n\x1a\nprivate-secret";
    fs::write(&priv_file, priv_bytes).unwrap();
    fs::write(&pub_file, b"\x89PNG\r\n\x1a\npublic-beach").unwrap();

    let mut engine = EngineSession::open_in_memory().unwrap();
    engine.open_search_in_ram().unwrap();
    engine.add_root("r1", "Media", &root).unwrap();
    engine.index_root("r1", true, None).unwrap();
    engine.sync_search_outbox(100).unwrap();

    // Lock Private folder with PIN.
    let locked = engine.lock_folder("r1", "Private", "2580").unwrap();
    assert!(!locked.is_unlocked);
    // Original file is untouched and unmoved on disk!
    assert_eq!(fs::read(&priv_file).unwrap(), priv_bytes);

    let cancel = nexus_kernel::CancelToken::new();
    // Excluded from Folders summary, Gallery Timeline, and Search.
    let folders = engine.list_folder_summaries(&[], true, "recent").unwrap();
    assert!(folders.iter().all(|f| f.rel_path != "Private"));
    let timeline = engine.list_media_timeline(&[], "image").unwrap();
    assert!(
        timeline
            .iter()
            .flat_map(|b| b.items.iter())
            .all(|i| i.display_name != "secret_doc.png")
    );
    let search_locked = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                query: "secret_doc".to_owned(),
                limit: 10,
                ..Default::default()
            },
            &cancel,
        )
        .unwrap();
    assert!(search_locked.hits.is_empty());

    // Wrong PIN rejected cleanly.
    assert!(
        !engine
            .unlock_folder_session("r1", "Private", "0000")
            .unwrap()
    );
    // Valid PIN unlocks for this session.
    assert!(
        engine
            .unlock_folder_session("r1", "Private", "2580")
            .unwrap()
    );
    assert!(
        engine
            .list_folder_summaries(&[], true, "recent")
            .unwrap()
            .iter()
            .any(|f| f.rel_path == "Private")
    );
    let search_unlocked = engine
        .scoped_search(
            &nexus_api::ScopedSearchQuery {
                query: "secret_doc".to_owned(),
                limit: 10,
                ..Default::default()
            },
            &cancel,
        )
        .unwrap();
    assert_eq!(search_unlocked.hits.len(), 1);

    // Relock hides it again immediately.
    assert!(engine.relock_folder("r1", "Private").unwrap());
    assert!(
        engine
            .list_folder_summaries(&[], true, "recent")
            .unwrap()
            .iter()
            .all(|f| f.rel_path != "Private")
    );

    // Audit log records lock/unlock/denied/relock without ever storing PIN plaintext.
    let audit = engine.list_audit_log(30).unwrap();
    for action in [
        "folder_lock",
        "folder_unlock_denied",
        "folder_unlock",
        "folder_relock",
    ] {
        assert!(audit.iter().any(|a| a.action == action), "missing {action}");
    }
    for entry in &audit {
        assert!(!entry.meta_json.as_deref().unwrap_or("").contains("2580"));
    }

    let _ = fs::remove_dir_all(&base);
}
