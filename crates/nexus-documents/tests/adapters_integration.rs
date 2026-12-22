//! Integration tests for SPDX-clean PDF/OCR CLI adapters & stored Office XML extractor (`S4-P4.3-01`).

use nexus_documents::{
    CliOcrEngine, CliPdfExtractor, OcrEngine, OfficeExtractor, PdfExtractor, StoredOfficeExtractor,
    sanitize_ocr_language, strip_xml_to_plain_text,
};
use nexus_kernel::{CancelToken, NexusErrorCode};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const DOCX_MIME: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

fn build_single_entry_zip(name: &str, payload: &[u8], method: u16) -> Vec<u8> {
    let mut local = Vec::new();
    local.extend_from_slice(b"PK\x03\x04");
    local.extend_from_slice(&20u16.to_le_bytes()); // version
    local.extend_from_slice(&0u16.to_le_bytes()); // flags
    local.extend_from_slice(&method.to_le_bytes()); // method
    local.extend_from_slice(&0u32.to_le_bytes()); // time/date
    local.extend_from_slice(&0u32.to_le_bytes()); // crc
    local.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    local.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    local.extend_from_slice(&(name.len() as u16).to_le_bytes());
    local.extend_from_slice(&0u16.to_le_bytes()); // extra len
    local.extend_from_slice(name.as_bytes());
    local.extend_from_slice(payload);

    let cd_offset = local.len() as u32;
    let mut cd = Vec::new();
    cd.extend_from_slice(b"PK\x01\x02");
    cd.extend_from_slice(&20u16.to_le_bytes()); // made by
    cd.extend_from_slice(&20u16.to_le_bytes()); // needed
    cd.extend_from_slice(&0u16.to_le_bytes()); // flags
    cd.extend_from_slice(&method.to_le_bytes()); // method
    cd.extend_from_slice(&0u32.to_le_bytes()); // time/date
    cd.extend_from_slice(&0u32.to_le_bytes()); // crc
    cd.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    cd.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
    cd.extend_from_slice(&0u16.to_le_bytes()); // extra
    cd.extend_from_slice(&0u16.to_le_bytes()); // comment
    cd.extend_from_slice(&0u16.to_le_bytes()); // disk
    cd.extend_from_slice(&0u16.to_le_bytes()); // int attrs
    cd.extend_from_slice(&0u32.to_le_bytes()); // ext attrs
    cd.extend_from_slice(&0u32.to_le_bytes()); // local offset
    cd.extend_from_slice(name.as_bytes());

    let mut eocd = vec![0u8; 22];
    eocd[0..4].copy_from_slice(b"PK\x05\x06");
    eocd[8..10].copy_from_slice(&1u16.to_le_bytes());
    eocd[10..12].copy_from_slice(&1u16.to_le_bytes());
    eocd[12..16].copy_from_slice(&(cd.len() as u32).to_le_bytes());
    eocd[16..20].copy_from_slice(&cd_offset.to_le_bytes());

    local.extend_from_slice(&cd);
    local.extend_from_slice(&eocd);
    local
}

#[test]
fn ocr_language_sanitizer_blocks_flag_injection() {
    assert_eq!(sanitize_ocr_language("eng+fra").unwrap(), "eng+fra");
    assert_eq!(sanitize_ocr_language("chi_sim").unwrap(), "chi_sim");
    for bad in ["", "--psm", "eng;whoami", "eng fra", "-l"] {
        assert_eq!(
            sanitize_ocr_language(bad).unwrap_err().code,
            NexusErrorCode::InvalidArgument,
            "expected rejection for '{bad}'"
        );
    }
}

#[test]
fn missing_cli_backends_degrade_honestly_to_model_unavailable() {
    let cancel = CancelToken::new();
    let pdf = CliPdfExtractor {
        binary: "nexus-nonexistent-pdftotext-bin".to_owned(),
        ..CliPdfExtractor::default()
    };
    assert!(!pdf.is_available());
    assert_eq!(
        pdf.extract_pdf(Path::new("dummy.pdf"), &cancel)
            .unwrap_err()
            .code,
        NexusErrorCode::ModelUnavailable
    );
    assert_eq!(
        pdf.extract_tables(Path::new("dummy.pdf"), &cancel)
            .unwrap_err()
            .code,
        NexusErrorCode::ModelUnavailable
    );

    let ocr = CliOcrEngine {
        binary: "nexus-nonexistent-tesseract-bin".to_owned(),
    };
    assert!(!ocr.is_available());
    assert_eq!(
        ocr.recognize_image(b"img", "eng", &cancel)
            .unwrap_err()
            .code,
        NexusErrorCode::ModelUnavailable
    );
}

#[test]
fn stored_office_extractor_reads_docx_xml_and_rejects_deflate_or_zip_slip() {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_office_{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");

    let xml = br#"<?xml version="1.0"?><w:document><w:body><w:p><w:r><w:t>Hello &amp; Welcome</w:t></w:r></w:p><w:p><w:r><w:t>Second line</w:t></w:r></w:p></w:body></w:document>"#;
    let stored_path = dir.join("stored.docx");
    fs::write(
        &stored_path,
        build_single_entry_zip("word/document.xml", xml, 0),
    )
    .expect("write stored docx");

    let extractor = StoredOfficeExtractor::default();
    let doc = extractor
        .extract_office(&stored_path, DOCX_MIME, &CancelToken::new())
        .expect("extract stored docx");
    assert!(doc.untrusted);
    assert_eq!(doc.chunks.len(), 1);
    assert!(doc.chunks[0].text.contains("Hello & Welcome"));
    assert!(doc.chunks[0].text.contains("Second line"));

    // XML stripping entity decode & XXE safety sanity check
    let stripped = strip_xml_to_plain_text(
        "<!DOCTYPE x [<!ENTITY a SYSTEM 'file:///etc/passwd'>]><w:p><w:t>&a; safe &lt;ok&gt;</w:t></w:p>",
    );
    assert!(stripped.contains("safe <ok>"));
    assert!(!stripped.contains("root:"));

    // Corrupt DEFLATE method=8 stream safely reports CorruptData (no panic)
    let corrupt_deflate_path = dir.join("corrupt_deflate.docx");
    fs::write(
        &corrupt_deflate_path,
        build_single_entry_zip("word/document.xml", b"not-valid-deflate", 8),
    )
    .expect("write corrupt deflate docx");
    assert_eq!(
        extractor
            .extract_office(&corrupt_deflate_path, DOCX_MIME, &CancelToken::new())
            .unwrap_err()
            .code,
        NexusErrorCode::CorruptData
    );

    // Unsupported compression method=12 (BZIP2) honestly reports ModelUnavailable
    let bzip_path = dir.join("bzip.docx");
    fs::write(
        &bzip_path,
        build_single_entry_zip("word/document.xml", xml, 12),
    )
    .expect("write bzip docx");
    assert_eq!(
        extractor
            .extract_office(&bzip_path, DOCX_MIME, &CancelToken::new())
            .unwrap_err()
            .code,
        NexusErrorCode::ModelUnavailable
    );

    // Zip-slip rejected before touching entry payload
    let slip_path = dir.join("evil.docx");
    fs::write(&slip_path, build_single_entry_zip("../evil.xml", b"x", 0)).expect("write slip");
    assert_eq!(
        extractor
            .extract_office(&slip_path, DOCX_MIME, &CancelToken::new())
            .unwrap_err()
            .code,
        NexusErrorCode::PermissionDenied
    );

    let _ = fs::remove_dir_all(&dir);
}
