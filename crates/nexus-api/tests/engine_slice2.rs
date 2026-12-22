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

    engine.index_root("r1", true, None).expect("reindex av/zip");
    engine.sync_search_outbox(50).expect("sync av/zip");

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

    engine.index_root("r1", true, None).expect("reindex av/zip");
    engine.sync_search_outbox(50).expect("sync av/zip");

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
