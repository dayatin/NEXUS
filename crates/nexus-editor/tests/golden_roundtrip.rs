//! Stage 6 P6.4 golden round-trip fidelity, recovery, conflict & scale validation suite.

use nexus_editor::{
    CsvDocument, DEFAULT_MAX_SESSION_BYTES, DEFAULT_MAX_UNDO_HISTORY, EditSession,
    EditSessionState, RgbaImage, TextDocument, discard_recovery, normalize_peak_pcm_f32,
    recover_session, write_autosave,
};
use nexus_kernel::NexusErrorCode;
use nexus_media::MediaLimits;
use std::fs;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

fn temp_dir(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_p64_{label}_{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn golden_text_and_markdown_byte_exact_round_trips() {
    let fixtures: &[(&str, &[u8])] = &[
        ("empty", b""),
        ("single_lf", b"hello\n"),
        ("single_no_eol", b"hello"),
        ("crlf", b"a\r\nb\r\nc\r\n"),
        ("crlf_no_eol", b"a\r\nb"),
        ("mixed_eols", b"alpha\r\nbeta\ngamma\r\n"),
        (
            "bom_unicode_rtl_emoji",
            "\u{FEFF}# 年度报告\r\nتقرير المشروع — café 🚀\r\nCafe\u{0301}\r\n".as_bytes(),
        ),
        (
            "md_frontmatter_fences",
            b"---\ntitle: Golden\ntags: [a, b]\n---\n\n```rust\nfn main() {}\n```\n",
        ),
    ];

    for &(name, raw) in fixtures {
        let doc = TextDocument::parse(raw).unwrap_or_else(|e| panic!("parse {name}: {e}"));
        assert_eq!(
            doc.to_bytes(),
            raw,
            "byte-exact round-trip mismatch for fixture '{name}'"
        );
    }

    // Legacy non-UTF-8 bytes (e.g. invalid UTF-8 / UTF-16 LE BOM) must be rejected honestly.
    assert_eq!(
        TextDocument::parse(b"\xFF\xFEh\0i\0")
            .expect_err("utf16 rejected")
            .code,
        NexusErrorCode::CorruptData
    );
}

#[test]
fn golden_csv_and_tsv_byte_exact_round_trips() {
    let csv_fixtures: &[(&str, char, &[u8])] = &[
        ("empty_csv", ',', b""),
        ("simple_lf", ',', b"id,name\n001,Alice\n002,Bob\n"),
        (
            "bom_crlf_quoted_multiline",
            ',',
            b"\xEF\xBB\xBFid,note,code\r\n\"00123\",\"line1\r\nline2, \"\"quoted\"\"\",=1+1\r\n",
        ),
        ("no_trailing_eol", ',', b"a,b\n1,2"),
        ("unicode_csv", ',', "键,值\nأ,\"مرحبا, 🚀\"\n".as_bytes()),
        ("tsv_basic", '\t', b"k\tv\n\"009\"\tplain\n"),
    ];

    for &(name, delim, raw) in csv_fixtures {
        let doc = CsvDocument::parse(raw, delim).unwrap_or_else(|e| panic!("parse {name}: {e}"));
        assert_eq!(
            doc.to_bytes(false),
            raw,
            "byte-exact CSV/TSV round-trip mismatch for '{name}'"
        );
    }
}

#[test]
fn golden_multi_cycle_recovery_and_conflict_preservation() {
    let root = temp_dir("cycles");
    let rec = root.join(".rec");
    let target = root.join("journal.md");
    fs::write(&target, b"initial\n").expect("seed");

    let mut s = EditSession::open(
        "p64_sess",
        &root,
        "journal.md",
        DEFAULT_MAX_SESSION_BYTES,
        DEFAULT_MAX_UNDO_HISTORY,
    )
    .expect("open");
    s.apply_edit(b"cycle-1\n".to_vec());
    write_autosave(&rec, &s).expect("autosave 1");

    // Simulate crash & recover cleanly.
    let r1 = recover_session(&root, &rec, "p64_sess", DEFAULT_MAX_UNDO_HISTORY).expect("rec 1");
    assert!(!r1.external_changed_since_open);
    assert_eq!(r1.session.state(), EditSessionState::Recovered);
    assert_eq!(r1.session.buffer(), b"cycle-1\n");

    // Save recovered session and clear snapshot.
    let mut active = r1.session;
    active.save(&root).expect("save 1");
    assert!(discard_recovery(&rec, "p64_sess").expect("discard"));
    assert_eq!(fs::read(&target).expect("disk 1"), b"cycle-1\n");

    // External modification triggers conflict copy without losing either side.
    active.apply_edit(b"local-cycle-2\n".to_vec());
    fs::write(&target, b"external-cycle-2\n").expect("ext");
    assert_eq!(
        active.save(&root).expect_err("conflict").code,
        NexusErrorCode::Conflict
    );
    let copy_rel = active
        .save_conflict_copy(&root, "20261222T120000Z")
        .expect("copy");
    assert_eq!(fs::read(&target).expect("orig"), b"external-cycle-2\n");
    assert_eq!(
        fs::read(root.join(copy_rel)).expect("copy"),
        b"local-cycle-2\n"
    );

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn golden_media_geometric_identities_and_normalize_idempotency() {
    let lim = MediaLimits::default();
    let pixels: Vec<u8> = (0u8..64).collect(); // 4x4 RGBA8
    let img = RgbaImage::new(4, 4, pixels, &lim).expect("img");

    let r4 = img
        .rotate_90_cw()
        .rotate_90_cw()
        .rotate_90_cw()
        .rotate_90_cw();
    assert_eq!(r4, img, "4x rotate_90_cw must be identity");

    let f2 = img.flip_horizontal().flip_horizontal();
    assert_eq!(f2, img, "2x flip_horizontal must be identity");

    let mut pcm = vec![0.1f32, -0.4, 0.2, 0.05];
    normalize_peak_pcm_f32(&mut pcm, 0.8).expect("norm 1");
    let once = pcm.clone();
    normalize_peak_pcm_f32(&mut pcm, 0.8).expect("norm 2");
    for (a, b) in once.iter().zip(pcm.iter()) {
        assert!((a - b).abs() < 1e-6);
    }
}

#[test]
fn bounded_scale_text_and_csv_round_trip() {
    // 50,000-line Markdown text document.
    let mut big_md = String::with_capacity(50_000 * 24);
    for i in 0..50_000 {
        big_md.push_str(&format!("Line {i}: sample note\n"));
    }
    let t0 = Instant::now();
    let mut doc = TextDocument::parse(big_md.as_bytes()).expect("parse 50k md");
    doc.replace_line(25_000, "Line 25000: edited")
        .expect("edit");
    let out = doc.to_bytes();
    let md_ms = t0.elapsed().as_millis();
    assert_eq!(out.len(), big_md.len() - 5);
    assert!(md_ms < 5_000, "50k-line MD round-trip took {md_ms} ms");

    // 20,000-row CSV document.
    let mut big_csv = String::with_capacity(20_000 * 28);
    big_csv.push_str("id,name,code\n");
    for i in 0..20_000 {
        big_csv.push_str(&format!("\"{i:05}\",row_{i},ok\n"));
    }
    let t1 = Instant::now();
    let mut csv = CsvDocument::parse(big_csv.as_bytes(), ',').expect("parse 20k csv");
    csv.set_cell(10_000, 2, "updated").expect("set cell");
    let csv_out = csv.to_bytes(false);
    let csv_ms = t1.elapsed().as_millis();
    assert!(!csv_out.is_empty());
    assert!(csv_ms < 5_000, "20k-row CSV round-trip took {csv_ms} ms");
}
