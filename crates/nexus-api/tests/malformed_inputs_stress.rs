//! Deterministic malformed-input & adversarial zero-panic stress suite (`S10-P10.2-01`).
//!
//! Feeds truncated, magic-prefixed, boundary, and seeded pseudo-random byte slices into
//! pure-safe parsers across `nexus-media`, `nexus-documents`, `nexus-editor`, and `nexus-crypto`
//! to confirm zero panics, zero integer overflows, and bounded error handling.

use nexus_crypto::EncryptedEnvelope;
use nexus_documents::archive_guard::ArchiveLimits;
use nexus_documents::pdf_header::parse_pdf_header;
use nexus_documents::zip_preview::inspect_zip_central_directory;
use nexus_editor::formats::DocumentFormatEditor;
use nexus_editor::{CsvDocument, StoredOfficeEditor, TextDocument, parse_wav_pcm16};
use nexus_kernel::CancelToken;
use nexus_media::MediaLimits;
use nexus_media::av_header::parse_av_header;
use nexus_media::image_header::parse_image_header;

/// Deterministic xorshift64 PRNG (zero external dependencies).
struct XorShift64(u64);

impl XorShift64 {
    fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn fill(&mut self, len: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(len);
        for _ in 0..len {
            out.push((self.next_u64() & 0xFF) as u8);
        }
        out
    }
}

fn corpus() -> Vec<Vec<u8>> {
    let mut rng = XorShift64(0x5EED_CAFE_2026_1222);
    let mut inputs: Vec<Vec<u8>> = vec![
        Vec::new(),
        vec![0],
        vec![0xFF; 4],
        vec![0xFF; 64],
        b"\x89PNG\r\n\x1a\n".to_vec(),
        b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF".to_vec(),
        b"GIF89a\x00\x00\x00\x00".to_vec(),
        b"BM\x00\x00\x00\x00".to_vec(),
        b"\xFF\xD8\xFF\xE0\x00\x02".to_vec(),
        b"RIFF\xFF\xFF\xFF\xFFWEBP".to_vec(),
        b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x00\x00\x00\x00\x00\x00".to_vec(),
        b"fLaC\x00\x00\x00".to_vec(),
        b"OggS\x00\x02".to_vec(),
        b"ID3\x04\x00\x00\x7F\x7F\x7F\x7F".to_vec(),
        b"\x00\x00\x00\x18ftypisom\x00\x00\x00\x00mvhd\x01".to_vec(),
        b"%PDF-1.7\n/Encrypt /Type /Page".to_vec(),
        b"PK\x01\x02\x14\x00\x14\x00".to_vec(),
        b"PK\x05\x06\x00\x00\x00\x00\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\xFF\x00\x00"
            .to_vec(),
        b"NXE1\x01".to_vec(),
        b"\"unclosed,csv\r\nfield".to_vec(),
        b"\xEF\xBB\xBF\xC0\xAFinvalid-utf8".to_vec(),
    ];

    // Seeded pseudo-random payloads across varied lengths
    for i in 0..200 {
        let len = (i * 7) % 192;
        inputs.push(rng.fill(len));
    }

    // Magic-prefixed mutated headers
    let magics: &[&[u8]] = &[
        b"\x89PNG\r\n\x1a\n",
        b"GIF89a",
        b"RIFF\x24\x00\x00\x00WAVE",
        b"PK\x01\x02",
        b"%PDF-1.4",
        b"NXE1\x01",
    ];
    for &magic in magics {
        for _ in 0..24 {
            let mut v = magic.to_vec();
            v.extend(rng.fill(48));
            inputs.push(v);
        }
    }
    inputs
}

#[test]
fn pure_safe_parsers_never_panic_on_malformed_or_random_inputs() {
    let media_limits = MediaLimits::default();
    let archive_limits = ArchiveLimits::default();
    let cancel = CancelToken::new();
    let docx_editor = StoredOfficeEditor::docx();

    let samples = corpus();
    assert!(samples.len() >= 350);

    for raw in &samples {
        let _ = parse_image_header(raw, &media_limits);
        let _ = parse_av_header(raw, raw.len() as u64, &media_limits);
        let _ = parse_pdf_header(raw, raw.len() as u64);
        let _ = inspect_zip_central_directory(raw, &archive_limits);
        let _ = parse_wav_pcm16(raw, &media_limits);
        let _ = TextDocument::parse(raw);
        let _ = CsvDocument::parse(raw, ',');
        let _ = CsvDocument::parse(raw, '\t');
        let _ = EncryptedEnvelope::from_bytes(raw);
        let _ = docx_editor.apply_patch(
            raw,
            r#"{"part":"word/document.xml","find":"a","replace":"b"}"#,
            &cancel,
        );
    }
}
