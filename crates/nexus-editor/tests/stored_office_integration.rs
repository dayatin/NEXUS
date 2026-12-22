//! Round-trip & security tests for `StoredOfficeEditor` (`S6-P6.2-02`).

use nexus_documents::StoredOfficeExtractor;
use nexus_documents::providers::OfficeExtractor;
use nexus_editor::formats::{
    DocumentFormatEditor, EditingTier, UnavailableFormatEditor, format_support_registry,
};
use nexus_editor::stored_office::{
    StoredOfficeEditor, build_deflated_zip_from_parts, build_stored_zip_from_parts, crc32_ieee,
};
use nexus_kernel::{CancelToken, NexusErrorCode};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn make_deflate_zip(entry_name: &str) -> Vec<u8> {
    let mut out = Vec::new();
    let name = entry_name.as_bytes();
    let fake_payload = b"compressed";
    let local_offset = 0u32;

    // Local header with compression method 8 (DEFLATE)
    out.extend_from_slice(b"PK\x03\x04");
    out.extend_from_slice(&20u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes()); // DEFLATE
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(fake_payload.len() as u32).to_le_bytes());
    out.extend_from_slice(&100u32.to_le_bytes());
    out.extend_from_slice(&(name.len() as u16).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(name);
    out.extend_from_slice(fake_payload);

    let cd_offset = out.len() as u32;
    let mut cd = Vec::new();
    cd.extend_from_slice(b"PK\x01\x02");
    cd.extend_from_slice(&20u16.to_le_bytes());
    cd.extend_from_slice(&20u16.to_le_bytes());
    cd.extend_from_slice(&0u16.to_le_bytes());
    cd.extend_from_slice(&8u16.to_le_bytes()); // DEFLATE
    cd.extend_from_slice(&0u16.to_le_bytes());
    cd.extend_from_slice(&0u16.to_le_bytes());
    cd.extend_from_slice(&0u32.to_le_bytes());
    cd.extend_from_slice(&(fake_payload.len() as u32).to_le_bytes());
    cd.extend_from_slice(&100u32.to_le_bytes());
    cd.extend_from_slice(&(name.len() as u16).to_le_bytes());
    cd.extend_from_slice(&0u16.to_le_bytes());
    cd.extend_from_slice(&0u16.to_le_bytes());
    cd.extend_from_slice(&0u16.to_le_bytes());
    cd.extend_from_slice(&0u16.to_le_bytes());
    cd.extend_from_slice(&0u32.to_le_bytes());
    cd.extend_from_slice(&local_offset.to_le_bytes());
    cd.extend_from_slice(name);

    let cd_size = cd.len() as u32;
    out.extend_from_slice(&cd);
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[test]
fn stored_docx_odt_xlsx_round_trip_and_xml_escaping() {
    let cancel = CancelToken::new();
    let docx_bytes = build_stored_zip_from_parts(&[
        ("[Content_Types].xml", b"<Types/>"),
        (
            "word/document.xml",
            b"<w:document><w:body><w:p><w:r><w:t>Draft Title</w:t></w:r></w:p></w:body></w:document>",
        ),
    ]);
    let edited = StoredOfficeEditor::docx()
        .apply_patch(
            &docx_bytes,
            r#"{"part":"word/document.xml","find":"Draft Title","replace":"Final <Q1> & Review"}"#,
            &cancel,
        )
        .expect("patch docx");

    // Re-extract via StoredOfficeExtractor to verify container & XML round-trip
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let tmp = std::env::temp_dir().join(format!("nexus-stored-docx-{nanos}.docx"));
    fs::write(&tmp, &edited).expect("write");
    let extracted = StoredOfficeExtractor::default()
        .extract_office(
            &tmp,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            &cancel,
        )
        .expect("extract edited docx");
    let _ = fs::remove_file(&tmp);
    assert!(extracted.untrusted);
    assert!(extracted.chunks[0].text.contains("Final <Q1> & Review"));

    // ODT round-trip
    let odt_bytes = build_stored_zip_from_parts(&[(
        "content.xml",
        b"<office:text><text:p>Old ODT</text:p></office:text>",
    )]);
    let edited_odt = StoredOfficeEditor::odt()
        .apply_patch(
            &odt_bytes,
            r#"{"part":"content.xml","find":"Old ODT","replace":"New ODT"}"#,
            &cancel,
        )
        .expect("patch odt");
    assert!(
        edited_odt
            .windows(b"New ODT".len())
            .any(|w| w == b"New ODT")
    );

    // XLSX sharedStrings round-trip
    let xlsx_bytes = build_stored_zip_from_parts(&[(
        "xl/sharedStrings.xml",
        b"<sst><si><t>Pending</t></si></sst>",
    )]);
    let edited_xlsx = StoredOfficeEditor::xlsx()
        .apply_patch(
            &xlsx_bytes,
            r#"{"part":"xl/sharedStrings.xml","find":"Pending","replace":"Approved"}"#,
            &cancel,
        )
        .expect("patch xlsx");
    assert!(
        edited_xlsx
            .windows(b"Approved".len())
            .any(|w| w == b"Approved")
    );

    // Standard IEEE CRC-32 test vector
    assert_eq!(crc32_ieee(b"123456789"), 0xCBF4_3926);
}

#[test]
fn stored_office_security_blocks_macros_xxe_zipslip_deflate_and_keeps_registry_honest() {
    let cancel = CancelToken::new();

    // 1. Macro-bearing archive refused
    let macro_docx = build_stored_zip_from_parts(&[
        ("word/document.xml", b"<w:p>Hello</w:p>"),
        ("word/vbaProject.bin", b"macro-bytes"),
    ]);
    assert_eq!(
        StoredOfficeEditor::docx()
            .apply_patch(
                &macro_docx,
                r#"{"part":"word/document.xml","find":"Hello","replace":"World"}"#,
                &cancel,
            )
            .expect_err("must block VBA macro")
            .code,
        NexusErrorCode::PermissionDenied
    );

    // 2. XXE DTD/ENTITY refused
    let xxe_docx = build_stored_zip_from_parts(&[(
        "word/document.xml",
        b"<!DOCTYPE foo [<!ENTITY xxe SYSTEM \"file:///etc/passwd\">]><w:p>Hi</w:p>",
    )]);
    assert_eq!(
        StoredOfficeEditor::docx()
            .apply_patch(
                &xxe_docx,
                r#"{"part":"word/document.xml","find":"Hi","replace":"Bye"}"#,
                &cancel,
            )
            .expect_err("must block XXE")
            .code,
        NexusErrorCode::CorruptData
    );

    // 3. Zip-slip entry blocked by EC-09 validator
    let slip = build_stored_zip_from_parts(&[
        ("../evil.txt", b"pwn"),
        ("word/document.xml", b"<w:p>Hi</w:p>"),
    ]);
    assert!(
        StoredOfficeEditor::docx()
            .apply_patch(
                &slip,
                r#"{"part":"word/document.xml","find":"Hi","replace":"Bye"}"#,
                &cancel,
            )
            .is_err()
    );

    // 4. Corrupt DEFLATE entry returns CorruptData (zero panics)
    let corrupt_deflate = make_deflate_zip("word/document.xml");
    assert_eq!(
        StoredOfficeEditor::docx()
            .apply_patch(
                &corrupt_deflate,
                r#"{"part":"word/document.xml","find":"Hi","replace":"Bye"}"#,
                &cancel,
            )
            .expect_err("must reject corrupt DEFLATE")
            .code,
        NexusErrorCode::CorruptData
    );

    // 4b. Real DEFLATE-compressed .docx round-trip editing preserves sibling entries & CRC (GA-05)
    let deflated_docx = build_deflated_zip_from_parts(&[
        ("[Content_Types].xml", b"<Types/>"),
        (
            "word/document.xml",
            b"<w:document><w:body><w:p><w:r><w:t>Compressed Draft</w:t></w:r></w:p></w:body></w:document>",
        ),
    ])
    .expect("build deflated docx");
    let patched_deflated = StoredOfficeEditor::docx()
        .apply_patch(
            &deflated_docx,
            r#"{"part":"word/document.xml","find":"Compressed Draft","replace":"Verified DEFLATE <OK> & Safe"}"#,
            &cancel,
        )
        .expect("patch deflated docx");
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let tmp_def = std::env::temp_dir().join(format!("nexus-deflated-docx-{nanos}.docx"));
    fs::write(&tmp_def, &patched_deflated).expect("write patched deflated docx");
    let extracted_def = StoredOfficeExtractor::default()
        .extract_office(
            &tmp_def,
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            &cancel,
        )
        .expect("extract patched deflated docx");
    let _ = fs::remove_file(&tmp_def);
    assert!(
        extracted_def.chunks[0]
            .text
            .contains("Verified DEFLATE <OK> & Safe")
    );

    // 5. PDF stays honestly ReadOnly; Office XML reports StructuredEdit post-GA-05
    let pdf_err = UnavailableFormatEditor::new("pdf", "AGPL MuPDF banned")
        .apply_patch(b"%PDF-1.4", "{}", &cancel)
        .expect_err("pdf unavailable");
    assert_eq!(pdf_err.code, NexusErrorCode::ModelUnavailable);
    let pdf_info = format_support_registry()
        .iter()
        .find(|f| f.format_id == "pdf")
        .expect("registered");
    assert_eq!(pdf_info.current_tier, EditingTier::ReadOnly);
    for fmt in ["docx", "odt", "xlsx"] {
        let info = format_support_registry()
            .iter()
            .find(|f| f.format_id == fmt)
            .expect("registered");
        assert_eq!(info.current_tier, EditingTier::StructuredEdit);
    }
}
