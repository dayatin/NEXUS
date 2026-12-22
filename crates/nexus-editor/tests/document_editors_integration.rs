//! Integration tests for `nexus-editor` document editors, formula safety, and format honesty.

use nexus_editor::{
    CsvDocument, DEFAULT_MAX_SESSION_BYTES, DEFAULT_MAX_UNDO_HISTORY, DocumentFormatEditor,
    EditSession, EditingTier, LineEnding, TextDocument, UnavailableFormatEditor,
    format_support_registry,
};
use nexus_kernel::{CancelToken, NexusErrorCode};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_doc_ed_{label}_{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn text_and_markdown_preserve_bom_crlf_frontmatter_and_reject_binary() {
    let original = b"\xEF\xBB\xBF---\r\ntitle: Spec\r\n---\r\nLine 1\r\nLine 2\r\n";
    let mut doc = TextDocument::parse(original).expect("parse");
    assert!(doc.meta().has_utf8_bom);
    assert_eq!(doc.meta().line_ending, LineEnding::CrLf);
    assert!(doc.meta().trailing_newline);
    // Clean round-trip is byte-for-byte identical.
    assert_eq!(doc.to_bytes(), original);

    // Updating frontmatter keeps body lines and CRLF + BOM intact.
    doc.set_markdown_frontmatter("title: Updated Spec\ntags: [nexus]");
    doc.replace_line(4, "Line 1 edited").expect("replace line");
    let expected =
        b"\xEF\xBB\xBF---\r\ntitle: Updated Spec\r\ntags: [nexus]\r\n---\r\nLine 1 edited\r\nLine 2\r\n";
    assert_eq!(doc.to_bytes(), expected);

    // Binary spoof rejected cleanly.
    assert_eq!(
        TextDocument::parse(b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR")
            .expect_err("binary")
            .code,
        NexusErrorCode::CorruptData
    );
}

#[test]
fn csv_tsv_round_trip_leading_zeros_formula_guard_and_session_integration() {
    let root = temp_dir("csv");
    let path = root.join("ledger.csv");
    let original =
        b"\xEF\xBB\xBFid,note,amount\r\n\"00123\",\"hello, \"\"world\"\"\",=SUM(A1:A2)\r\n";
    fs::write(&path, original).expect("seed");

    let mut session = EditSession::open(
        "csv-1",
        &root,
        "ledger.csv",
        DEFAULT_MAX_SESSION_BYTES,
        DEFAULT_MAX_UNDO_HISTORY,
    )
    .expect("open");
    let mut csv = CsvDocument::parse(session.buffer(), ',').expect("parse csv");
    assert!(csv.has_utf8_bom());
    assert_eq!(csv.line_ending(), LineEnding::CrLf);
    assert_eq!(csv.rows()[1][0], "00123");
    assert_eq!(csv.rows()[1][1], "hello, \"world\"");
    assert_eq!(csv.formula_injection_cells(), vec![(1, 2)]);

    // Raw round-trip preserves exact bytes including leading zeros and quotes.
    assert_eq!(csv.to_bytes(false), original);

    // Safe export neutralizes formula-injection cell cleanly.
    csv.set_cell(1, 0, "00456").expect("set cell");
    csv.apply_to_session(&mut session, true);
    assert!(session.is_dirty());
    session.save(&root).expect("save");
    let saved = fs::read_to_string(&path).expect("read saved");
    assert!(saved.contains("00456"));
    assert!(saved.contains("'=SUM(A1:A2)"));

    // Undo restores previous buffer inside session.
    assert!(session.undo());
    assert_eq!(session.buffer(), original);

    // Unclosed quote fails with CorruptData.
    assert_eq!(
        CsvDocument::parse(b"a,b\n\"unclosed", ',')
            .expect_err("unclosed")
            .code,
        NexusErrorCode::CorruptData
    );

    // TSV delimiter preserved cleanly.
    let tsv = CsvDocument::parse(b"k\tv\n001\tval\n", '\t').expect("tsv");
    assert_eq!(tsv.to_bytes(false), b"k\tv\n001\tval\n");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn format_registry_honesty_and_unavailable_binary_editors() {
    let reg = format_support_registry();
    assert!(!reg.is_empty());
    // Post-GA-05: UTF-8 txt/md/csv/tsv hold FullRoundTrip; Office XML holds StructuredEdit; PDF stays ReadOnly.
    for id in ["txt", "md", "csv", "tsv"] {
        let info = reg
            .iter()
            .find(|f| f.format_id == id)
            .expect("format present");
        assert_eq!(info.current_tier, EditingTier::FullRoundTrip);
    }
    for id in ["docx", "odt", "xlsx"] {
        let info = reg
            .iter()
            .find(|f| f.format_id == id)
            .expect("format present");
        assert_eq!(info.current_tier, EditingTier::StructuredEdit);
    }
    let pdf_info = reg
        .iter()
        .find(|f| f.format_id == "pdf")
        .expect("pdf present");
    assert_eq!(pdf_info.current_tier, EditingTier::ReadOnly);

    let pdf_ed = UnavailableFormatEditor::new("pdf", "no PDF engine linked");
    assert_eq!(pdf_ed.current_tier(), EditingTier::ReadOnly);
    assert_eq!(
        pdf_ed
            .apply_patch(b"%PDF-1.7", "{}", &CancelToken::new())
            .expect_err("unavailable")
            .code,
        NexusErrorCode::ModelUnavailable
    );
}
