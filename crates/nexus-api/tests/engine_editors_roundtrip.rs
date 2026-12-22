//! End-to-end `EngineSession` golden round-trip verification for TXT, Markdown, CSV & TSV (`S6-P6.2-01`).

use nexus_api::EngineSession;
use nexus_kernel::NexusErrorCode;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn temp_dir(tag: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus-api-roundtrip-{tag}-{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn engine_text_markdown_csv_tsv_golden_round_trips() {
    let base = temp_dir("p6201");
    let root = base.join("docs");
    fs::create_dir_all(&root).expect("mkdir");

    // 1. UTF-8 BOM + CRLF + trailing newline TXT
    let txt_bytes = b"\xEF\xBB\xBFline one\r\nline two\r\n".to_vec();
    fs::write(root.join("crlf.txt"), &txt_bytes).expect("write txt");

    // 2. Markdown with BOM + CRLF + Unicode NFC/NFD preserved
    let md_bytes = b"\xEF\xBB\xBF# Caf\xC3\xA9 & Cafe\xCC\x81\r\nBody line\r\n".to_vec();
    fs::write(root.join("note.md"), &md_bytes).expect("write md");

    // 3. CSV with BOM + CRLF + leading zeros + quoted multiline + embedded quote + formula risk
    let csv_bytes =
        b"\xEF\xBB\xBFid,note,formula\r\n\"00123\",\"line1\r\n\"\"quoted\"\"\",\"=SUM(1,2)\"\r\n"
            .to_vec();
    fs::write(root.join("table.csv"), &csv_bytes).expect("write csv");

    // 4. TSV preserving tab delimiter & LF
    let tsv_bytes = b"code\tlabel\n0099\talpha\n".to_vec();
    fs::write(root.join("grid.tsv"), &tsv_bytes).expect("write tsv");

    // 5. Binary-spoofed TXT (EC-08)
    fs::write(root.join("spoof.txt"), b"hello\x00\x00\xFF\xFEbinary").expect("write spoof");

    let mut engine = EngineSession::open_in_memory().expect("open");
    engine.open_search_in_ram().expect("search");
    engine.add_root("r1", "Docs", &root).expect("root");
    assert_eq!(engine.index_root("r1", true, None).expect("idx").indexed, 5);
    engine.sync_search_outbox(50).expect("sync");

    let txt_id = engine.exact_path_lookup("crlf.txt").unwrap().unwrap();
    let md_id = engine.exact_path_lookup("note.md").unwrap().unwrap();
    let csv_id = engine.exact_path_lookup("table.csv").unwrap().unwrap();
    let tsv_id = engine.exact_path_lookup("grid.tsv").unwrap().unwrap();
    let spoof_id = engine.exact_path_lookup("spoof.txt").unwrap().unwrap();

    // TXT metadata + byte-exact save
    engine.open_edit_session("s-txt", txt_id).expect("open txt");
    let meta = engine.inspect_text_session("s-txt").expect("meta txt");
    assert!(meta.has_utf8_bom);
    assert_eq!(meta.line_ending, "crlf");
    assert!(meta.trailing_newline);
    assert_eq!(meta.line_count, 2);
    engine.save_edit_session("s-txt", "r1").expect("save txt");
    assert_eq!(fs::read(root.join("crlf.txt")).unwrap(), txt_bytes);

    // Markdown frontmatter preserves BOM + CRLF + NFC/NFD bytes + undo/redo
    engine.open_edit_session("s-md", md_id).expect("open md");
    let updated_md = engine
        .set_markdown_frontmatter("s-md", "title: Notes\nstatus: draft")
        .expect("set fm");
    assert!(updated_md.is_dirty && updated_md.can_undo);
    assert!(
        updated_md
            .content
            .starts_with("\u{FEFF}---\r\ntitle: Notes\r\n")
    );
    let undone = engine.undo_edit("s-md").expect("undo md");
    assert_eq!(undone.content.as_bytes(), md_bytes.as_slice());
    engine.redo_edit("s-md").expect("redo md");
    engine.save_edit_session("s-md", "r1").expect("save md");
    let saved_md = fs::read(root.join("note.md")).unwrap();
    assert!(saved_md.starts_with(b"\xEF\xBB\xBF---\r\n"));
    assert!(
        saved_md
            .windows(b"Caf\xC3\xA9".len())
            .any(|w| w == b"Caf\xC3\xA9")
    );
    assert!(
        saved_md
            .windows(b"Cafe\xCC\x81".len())
            .any(|w| w == b"Cafe\xCC\x81")
    );

    // CSV inspection flags formula risk, preserves leading zeros & neutralizes on export
    engine.open_edit_session("s-csv", csv_id).expect("open csv");
    let preview = engine
        .inspect_tabular_session("s-csv", ',', 100)
        .expect("inspect csv");
    assert!(preview.has_utf8_bom);
    assert_eq!(preview.line_ending, "crlf");
    assert_eq!(preview.row_count, 2);
    assert_eq!(preview.rows[1][0], "00123");
    assert_eq!(preview.formula_risk_cells, vec![(1, 2)]);

    let updated_csv = engine
        .update_tabular_cell("s-csv", ',', 1, 0, "00456", true)
        .expect("update cell");
    assert!(
        updated_csv
            .content
            .starts_with("\u{FEFF}id,note,formula\r\n")
    );
    assert!(updated_csv.content.contains("\"00456\""));
    assert!(updated_csv.content.contains("'=SUM(1,2)"));
    engine.save_edit_session("s-csv", "r1").expect("save csv");
    let saved_csv = fs::read(root.join("table.csv")).unwrap();
    assert!(saved_csv.starts_with(b"\xEF\xBB\xBF"));

    // TSV preserves tab delimiter
    engine.open_edit_session("s-tsv", tsv_id).expect("open tsv");
    let tsv_prev = engine
        .inspect_tabular_session("s-tsv", '\t', 50)
        .expect("inspect tsv");
    assert_eq!(tsv_prev.delimiter, "\t");
    assert_eq!(tsv_prev.rows[1], vec!["0099", "alpha"]);
    assert!(tsv_prev.formula_risk_cells.is_empty());
    engine
        .update_tabular_cell("s-tsv", '\t', 1, 1, "beta", false)
        .expect("update tsv");
    engine.save_edit_session("s-tsv", "r1").expect("save tsv");
    assert_eq!(
        fs::read_to_string(root.join("grid.tsv")).unwrap(),
        "code\tlabel\n0099\tbeta\n"
    );

    // Binary-spoofed TXT rejected cleanly at open (EC-08)
    let err = engine
        .open_edit_session("s-spoof", spoof_id)
        .expect_err("must reject binary spoof");
    assert_eq!(err.code, NexusErrorCode::CorruptData);

    let _ = fs::remove_dir_all(&base);
}
