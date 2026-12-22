//! Integration tests for `nexus-documents` extraction, chunking, archive guard & provider traits.

use nexus_documents::{
    ArchiveEntryMeta, ArchiveLimits, DocumentWarning, ExtractionLimits, OcrEngine, OfficeExtractor,
    PdfExtractor, UnavailableBackend, compute_span_hash, extract_text_document,
    validate_archive_entries,
};
use nexus_domain::CitationLocator;
use nexus_kernel::{CancelToken, NexusErrorCode};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let d = std::env::temp_dir().join(format!("nexus_doc_test_{tag}_{nanos}"));
    fs::create_dir_all(&d).expect("mkdir");
    d
}

#[test]
fn markdown_outline_code_fence_safety_unicode_and_span_hash() {
    let root = temp_dir("md");
    let md = "---\ntitle: Spec\n---\n# Architecture\nIntro café 年度报告 🚀\n```bash\n# NOT a heading\necho hi\n```\n## Security\nArabic تقرير_المشروع\n";
    fs::write(root.join("spec.md"), md.as_bytes()).expect("write");

    let doc = extract_text_document(
        &root,
        "spec.md",
        "text/markdown",
        &ExtractionLimits {
            max_bytes: 1024 * 1024,
            max_chunks: 50,
            max_chunk_chars: 90,
            overlap_lines: 1,
        },
        &CancelToken::new(),
    )
    .expect("extract");

    assert!(doc.untrusted);
    assert!(doc.has_frontmatter);
    assert_eq!(doc.headings.len(), 2);
    assert_eq!(doc.headings[0].text, "Architecture");
    assert_eq!(doc.headings[1].text, "Security");
    assert!(doc.chunks.len() >= 2);
    for ch in &doc.chunks {
        assert!(ch.untrusted);
        assert_eq!(ch.span_hash, compute_span_hash(&ch.text));
        assert!(matches!(
            ch.locator,
            CitationLocator::LineRange { start, end } if start >= 1 && end >= start
        ));
    }

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn csv_formula_injection_warning_binary_spoof_size_cap_and_cancel() {
    let root = temp_dir("sec");
    fs::write(
        root.join("sheet.csv"),
        b"name,formula\nalice,=CMD|' /C calc'!A0\nbob,42\n",
    )
    .expect("csv");
    let doc = extract_text_document(
        &root,
        "sheet.csv",
        "text/csv",
        &ExtractionLimits::default(),
        &CancelToken::new(),
    )
    .expect("extract csv");
    assert_eq!(doc.row_count, Some(3));
    assert!(
        doc.warnings
            .contains(&DocumentWarning::FormulaInjectionRisk { row: 2 })
    );

    fs::write(root.join("evil.txt"), b"hello\0world\0bin").expect("bin");
    let err = extract_text_document(
        &root,
        "evil.txt",
        "text/plain",
        &ExtractionLimits::default(),
        &CancelToken::new(),
    )
    .unwrap_err();
    assert_eq!(err.code, NexusErrorCode::CorruptData);

    fs::write(root.join("big.txt"), "line\n".repeat(100).as_bytes()).expect("big");
    let trunc = extract_text_document(
        &root,
        "big.txt",
        "text/plain",
        &ExtractionLimits {
            max_bytes: 32,
            ..ExtractionLimits::default()
        },
        &CancelToken::new(),
    )
    .expect("trunc");
    assert!(trunc.warnings.contains(&DocumentWarning::TruncatedSizeCap));

    let tok = CancelToken::new();
    tok.cancel();
    let ce = extract_text_document(
        &root,
        "big.txt",
        "text/plain",
        &ExtractionLimits::default(),
        &tok,
    )
    .unwrap_err();
    assert_eq!(ce.code, NexusErrorCode::Cancelled);

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn archive_guard_blocks_zip_slip_symlinks_bombs_and_allows_safe_entries() {
    let limits = ArchiveLimits::default();
    let safe = vec![
        ArchiveEntryMeta {
            raw_name: "docs/report.pdf".into(),
            compressed_bytes: 5_000,
            uncompressed_bytes: 12_000,
            is_symlink: false,
            nesting_depth: 0,
        },
        ArchiveEntryMeta {
            raw_name: "notes/café_年度报告.md".into(),
            compressed_bytes: 200,
            uncompressed_bytes: 400,
            is_symlink: false,
            nesting_depth: 1,
        },
    ];
    validate_archive_entries(&safe, &limits).expect("safe entries allowed");

    let mut bad = safe.clone();
    bad[0].raw_name = "../../etc/shadow".into();
    assert_eq!(
        validate_archive_entries(&bad, &limits).unwrap_err().code,
        NexusErrorCode::PermissionDenied
    );

    let mut sym = safe.clone();
    sym[0].is_symlink = true;
    assert_eq!(
        validate_archive_entries(&sym, &limits).unwrap_err().code,
        NexusErrorCode::PermissionDenied
    );

    let bomb = vec![ArchiveEntryMeta {
        raw_name: "bomb.xml".into(),
        compressed_bytes: 2_048,
        uncompressed_bytes: 200 * 1024 * 1024,
        is_symlink: false,
        nesting_depth: 0,
    }];
    assert_eq!(
        validate_archive_entries(&bomb, &limits).unwrap_err().code,
        NexusErrorCode::CorruptData
    );

    let nested = vec![ArchiveEntryMeta {
        raw_name: "a.zip".into(),
        compressed_bytes: 100,
        uncompressed_bytes: 200,
        is_symlink: false,
        nesting_depth: 5,
    }];
    assert_eq!(
        validate_archive_entries(&nested, &limits).unwrap_err().code,
        NexusErrorCode::ResourceLimit
    );

    let many_limits = ArchiveLimits {
        max_entries: 1,
        ..ArchiveLimits::default()
    };
    assert_eq!(
        validate_archive_entries(&safe, &many_limits)
            .unwrap_err()
            .code,
        NexusErrorCode::ResourceLimit
    );
}

#[test]
fn unavailable_backends_report_model_unavailable_honestly() {
    let b = UnavailableBackend;
    let tok = CancelToken::new();
    assert_eq!(
        b.extract_pdf(Path::new("a.pdf"), &tok).unwrap_err().code,
        NexusErrorCode::ModelUnavailable
    );
    assert_eq!(
        b.extract_tables(Path::new("a.pdf"), &tok).unwrap_err().code,
        NexusErrorCode::ModelUnavailable
    );
    assert_eq!(
        b.extract_office(Path::new("a.docx"), "application/octet-stream", &tok)
            .unwrap_err()
            .code,
        NexusErrorCode::ModelUnavailable
    );
    assert_eq!(
        b.recognize_image(b"img", "en", &tok).unwrap_err().code,
        NexusErrorCode::ModelUnavailable
    );
}

#[test]
fn pdf_header_inspector_parses_version_pages_encrypt_and_rejects_invalid() {
    use nexus_documents::parse_pdf_header;

    let sample = b"%PDF-1.7\n1 0 obj << /Type /Pages /Count 2 >> endobj\n\
        2 0 obj << /Type /Page >> endobj\n\
        3 0 obj << /Type\n/Page >> endobj\n\
        4 0 obj << /Encrypt 5 0 R >> endobj\n";
    let info = parse_pdf_header(sample, sample.len() as u64 + 500).expect("pdf header");
    assert_eq!(info.version, "1.7");
    assert!(info.encrypted_hint);
    assert_eq!(info.estimated_pages, 2);
    assert!(!info.is_page_count_exact);
    assert!(info.truncated);

    let err = parse_pdf_header(b"not a pdf", 9).expect_err("must reject invalid");
    assert_eq!(err.code, NexusErrorCode::CorruptData);
}
