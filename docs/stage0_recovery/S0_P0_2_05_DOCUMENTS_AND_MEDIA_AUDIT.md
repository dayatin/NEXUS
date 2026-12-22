# S0-P0.2-05 — Functional Audit: Previews, Extraction, OCR, Audio & Video Media

- **Stage / Phase / Subphase:** Stage 0 (`Audit and Gap Analysis`) → Phase 0.2 (`Functional Audit`) → `S0-P0.2-05`
- **Owner:** Media + Document Editing (read-only audit)
- **Status:** `IMPLEMENTED` *(awaiting user review and explicit approval to close as `VALIDATED`/`APPROVED`)*
- **Date:** 2026-12-22
- **Crates Audited:** `crates/nexus-documents/` (`624` src LOC, `217` `tests/` LOC), `crates/nexus-media/` (`376` src LOC, `0` `tests/` LOC)
- **Estimated / Actual Time:** Estimated 1–2h engineering (5m agent) · Actual: source-level public API & provider audit *(wall-clock and model token counts not externally metered; no fabricated metrics)*

---

## 1. Real Implementation vs Trait-Only Backends

| Capability | Crate / File | Real Today? | Actual State |
|---|---|---|---|
| Bounded UTF-8 TXT/MD/CSV/TSV extraction | `nexus-documents/src/{lib,extractors}.rs` | **YES** | `extract_text_document`, `extract_markdown_structure`, `inspect_delimited`, `chunk_lines`, `compute_span_hash`, `looks_binary` |
| Archive bomb/zip-slip validator (`EC-09`) | `nexus-documents/src/archive_guard.rs` | **PARTIAL** | `validate_archive_entries` validates metadata only — **no real ZIP/TAR/7z reader/extractor** |
| PDF text, structure & table extraction | `nexus-documents/src/providers.rs` | **NO** | `PdfExtractor` trait + `UnavailableBackend` only (`BUG-003`) |
| DOCX / ODT / XLSX extraction | `nexus-documents/src/providers.rs` | **NO** | `OfficeExtractor` trait + `UnavailableBackend` only (`BUG-003`) |
| Local OCR (scanned PDFs / images) | `nexus-documents/src/providers.rs` | **NO** | `OcrEngine` trait + `UnavailableBackend` only (`BUG-003`, `ENV-05`) |
| Media dimension/duration safety guards | `nexus-media/src/guards.rs` | **YES** | `MediaLimits`, `validate_image_dimensions`, `validate_duration_ms` |
| Perceptual dHash / waveform / scene math | `nexus-media/src/algorithms.rs` | **YES (math only)** | Pure functions over pre-decoded `9x8` luma / `f32` PCM / frame hashes |
| Image decoding, thumbnails, EXIF | `nexus-media` | **NO** | No decoder or thumbnail generator crate (`BUG-003`) |
| Audio decoding & STT transcription | `nexus-media/src/providers.rs` | **NO** | `Transcriber` trait + `UnavailableMediaBackend` only (`BUG-003`, `ENV-05`) |
| Video demuxing, frames & scene decoding | `nexus-media/src/providers.rs` | **NO** | `VideoDecoder` trait + `UnavailableMediaBackend` only (`BUG-003`, `ENV-05`) |
| File preview rendering (all formats) | `apps/nexus_app/` + `nexus-api` | **NO** | No preview APIs or UI viewers (`BUG-002`, `BUG-005`) |

---

## 2. Assessment & Key Risks
- **Honest separation:** Both crates cleanly avoid faking unsupported backends (`UnavailableBackend` / `UnavailableMediaBackend` fail honestly rather than returning stub text/transcripts).
- **Primary gap:** Confirms `BUG-003` at full granularity — every binary document format, archive reader, OCR engine, image/audio/video decoder, thumbnailer, and STT transcriber needs SPDX-clean native or pure-Rust backends selected and wired (avoiding AGPL MuPDF, GPL FFmpeg, and `libfdk_aac` per `NFR-LIC-01`).
- **Secondary gaps:** `nexus-media` has `0` standalone `tests/*.rs` harnesses (`DEBT-008`, inline unit tests only); neither crate is connected to `index_storage_root` (`BUG-010`) or `nexus-api` (`BUG-002`).

## 3. Acceptance Criteria Verification & Next Step
- [x] Audited every source module in `nexus-documents` and `nexus-media`.
- [x] Separated real pure-Rust extraction/guard/math logic from `Unavailable*` trait-only stubs.
- [x] Read-only audit: zero source/dependency modifications.
- **Next Proposed Subphase (NOT Started):** **`S0-P0.2-06` — Functional Audit: AI, Embeddings, RAG, Citations & Knowledge Graph** (`READY`, awaiting explicit approval).
