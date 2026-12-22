# NEXUS — Stage 0 P0.2/S3 Dependency, AI, Security & License Audit

**Document ID**: `NEXUS-AUDIT-P02-S3`  
**Status**: `validated` (Phase P0.2 closed; approved by user)  
**Resolves (Draft Recommendations)**: `OQ-04` (editing/media/OCR dependencies & licensing), `OQ-08` (local AI runtimes)  
**Traces To**: `FR-FM-01/02`, `FR-CI-01..05`, `FR-AI-01/02`, `FR-ED-02/03`, `NFR-SEC-01`, `NFR-LIC-01`

**Risk Tags**: `Green` (permissive, clean portability) · `Amber` (needs scoping, dynamic-link/MPL/patent review, or binary packaging) · `Red` (copyleft/nonfree/high legal risk — do NOT adopt without explicit approval)

## 1. WS-3 — Filesystem Adapters & Large Media Fixture Plan

### 1.1 Filesystem Watching Candidates
| Component | Version (crates.io) | Class | Platform Reality | Risk / Note |
|---|---|---|---|---|
| `notify` | `9.0.1` | Pure-Rust wrapper over OS APIs | Win (`ReadDirectoryChangesW`), Linux (`inotify`), macOS (`FSEvents`) | `Green` — Use behind `nexus_filesystem` trait; add fallback periodic diff scan for Linux `inotify` watch-limit exhaustion, Android SAF, iOS foreground-only, and Web/PWA |
| Native OS adapters (thin) | OS SDKs | Native APIs | Windows USN journal (optional), macOS security-scoped bookmarks, Android SAF/MediaStore, iOS Document Picker | `Green` — Essential for identity reconciliation across remounts (`FR-FM-01`) and sandboxed permissions |

### 1.2 Reproducible 10 GB / 100 GB Media Fixture Strategy (`NFR-PERF-05`, `ENV-01`)
Do **not** commit binary fixtures to Git and do **not** generate 10 GB/100 GB on `I:` (15.9 GB free).
- **10 GB fixture** (external SSD or larger drive / CI runner): deterministic generator script mixing synthetic PNG/JPEG/TIFF images (varying EXIF/resolutions), short WAV/FLAC/MP3 audio clips, small H.264/VP9/WebM video clips, scanned PDFs (for OCR), DOCX/ODT/XLSX samples, plus planted Unicode/corrupt/malformed/archive-bomb test files (`EC-01/08/09`).
- **100 GB fixture**: same mix scaled via controlled duplication + unique metadata/EXIF headers on dedicated benchmark storage or self-hosted runner. Explicitly tracked as **not yet executed** until adequate storage is attached (`ENV-01`).

## 2. WS-4 — Document, OCR, Media, Archive & Editing Audit (`OQ-04`)

*All versions queried directly from crates.io on 2026-12-22; verify exact SPDX & transitive graph via `cargo-deny` in P1.3 before production adoption.*

| Family | Candidate(s) | Latest Version | Class | Mobile / iOS / WASM | Editing / Fidelity Reality | Security / Unsafe Surface | License / Patent Tag |
|---|---|---|---|---|---|---|---|
| **PDF** | `pdfium-render` + PDFium binary | `0.9.8` | Rust wrapper + C++ bin | Win/Linux/macOS/And/iOS (manage prebuilt bins); WASM supported via PDFium WASM | Render, text/form extraction, page ops, annotations; **true redaction** needs careful verification | C++ parser attack surface — sandbox/cap memory & pages (`EC-08`) | `Amber` — BSD-style PDFium + MIT/Apache wrapper (**no AGPL!**); binary packaging overhead |
| **PDF (alt)** | `lopdf` | `0.48.0` | Pure Rust | All incl. WASM | Low-level inspect/merge/split/metadata; weak layout/render | Safer memory profile; fuzz malformed xref | `Green` — MIT |
| **PDF (avoid)** | MuPDF | — | C library | Yes | Best rendering/tables | C parser | **`Red`** — **AGPLv3** (commercial OEM license required for closed-source distribution!) |
| **DOCX** | `docx-rs` + XML (`quick-xml`) | `0.4.22` | Pure Rust | All incl. WASM | Good creation/basic edits; **not full lossless round-trip** for complex Word styles/tracked changes! | OOXML ZIP/XXE/macro risks (`EC-09`); never execute `.docm` | `Amber` — verify round-trip gaps in P6.4; label limits honestly |
| **ODT** | Pure-Rust ZIP + XML parser | — | Pure Rust | All incl. WASM | Extract + basic structured edit; full layout fidelity requires LibreOffice external converter (desktop optional) | Block external link auto-fetch, XXE, zip-slip | `Amber` — LibreOffice is MPL-2.0/LGPL; **do NOT embed on mobile/iOS** |
| **Markdown** | `pulldown-cmark` | `0.13.6` | Pure Rust | All incl. WASM | Full text/AST round-trip feasible (preserve frontmatter & raw formatting spans) | Sanitize HTML preview (XSS/URI schemes) | `Green` — MIT |
| **Plain Text / Code** | Pure-Rust streaming rope/buffer | — | Pure Rust | All incl. WASM | `Full Round-Trip` (encoding, BOM, LF/CRLF preservation) | Huge single-line/binary spoof caps | `Green` — Permissive |
| **CSV / TSV** | `csv` | `1.4.0` | Pure Rust | All incl. WASM | `Full Round-Trip` (delimiter/quoting/leading zeros) | Neutralize formula injection (`=CMD`) on export | `Green` — Unlicense OR MIT |
| **XLSX** | `calamine` (read) + `rust_xlsxwriter` (write) / `umya-spreadsheet` (r/w) | `0.40.0` / `0.107.0` / `4.0.0-beta.1` | Pure Rust | All incl. WASM | `calamine` read-only; `rust_xlsxwriter` write-only (no existing-file edit!); `umya-spreadsheet` r/w but beta — **complex charts/macros/formulas need P6.4 audit** | XXE/zip-bomb/DDE/macro risks (`.xlsm` read-only!) | `Amber` — MIT/Apache permissive, watch fidelity & `umya` beta status |
| **Raster Images** | `image` | `0.25.10` | Pure Rust | All incl. WASM | Crop/rotate/resize/adjust/PNG/JPEG/WebP/TIFF; add EXIF/ICC preservation tests | Pixel-flood decompression caps (`EC-08`) | `Green` — MIT/Apache-2.0 |
| **HEIC / HEIF / RAW** | OS-native decoders (WIC, ImageIO, Android) | OS | OS-native | Native per OS; Web `Degraded` | Read-only / non-destructive sidecar export (v1) | OS-patched decoders | `Amber` — **HEVC/HEIF patent pools**; prefer OS decoders over bundling encoders |
| **SVG** | `resvg` | `0.51.0` | Pure Rust | All incl. WASM | Safe sanitized raster preview (`Read-Only`) | Disable external fetch/scripts; CPU filter caps | `Amber` — Check MPL-2.0 file-level obligations |
| **Audio** | `symphonia` (decode) + OS codecs | `0.6.1` | Pure Rust (decode) | All incl. WASM | Pure-Rust decode + waveform/metadata; encode/trim via OS APIs or LGPL FFmpeg | Header fuzzing, duration OOM caps | `Amber` — `symphonia` is MPL-2.0 (decode-only); AAC/MP3 encoder patents |
| **Video** | OS-native (`MediaFoundation`/`AVFoundation`/`MediaCodec`) or **LGPL FFmpeg** (`--disable-gpl --disable-nonfree`) | OS / external | OS-native / dynamic C lib | Desktop full; mobile OS-native; Web `Unsupported` for heavy transcode | Trim/remux/extract audio/scenes; **prefer stream copy** | C demuxer CVEs — isolate subprocess/worker + memory caps | **`Red` if `--enable-gpl` (`libx264`/`libx265`) or `libfdk_aac` (`nonfree` — unredistributable!)**; `Amber` if LGPL dynamic + HW encoders (H.264/HEVC/AAC SEP patent review req. before commercial scale) |
| **Archives** | `zip`, `tar`, `sevenz-rust2` | `9.10.0` / `0.4.47` / `0.29.0` | Pure Rust | All incl. WASM | Read-only listing + safe extract-to-folder | Strict zip-slip, ratio/depth zip-bomb, symlink rejection (`EC-09`) | `Green` — MIT/Apache-2.0 (verify `Cargo.lock` flags) |
| **OCR** | OS Vision / ML Kit / Windows OCR + optional `tesseract` sidecar / ONNX OCR | OS / `ort` | OS-native or ONNX | Native strong; Web `Degraded` | Scanned PDF/image text + bounding boxes + confidence | Untrusted text → prompt-injection isolation (`FR-AI-07`) | `Green`/`Amber` — Tesseract is Apache-2.0 (heavy C++ bin/langdata); OS OCR zero bundle weight |

## 3. WS-5 — Local AI Inference & Hardware Routing (`OQ-08`)

| Runtime | Version (crates.io) | Best For | Accelerators | Mobile / iOS / WASM | License / Risk |
|---|---|---|---|---|---|
| **`ort`** (ONNX Runtime wrapper) | `2.0.0-rc.15` (ONNX Runtime 1.31) | **Embeddings, OCR, rerankers, vision/image similarity, audio VAD** | CPU, DirectML (Win), CoreML (macOS/iOS), CUDA, NNAPI/XNNPACK (And), WebGPU | Strong across native; WASM via `onnxruntime-web` | `Amber` — MIT/Apache wrapper + MIT ONNX Runtime; track `2.0` RC→stable & binary size |
| **`llama-cpp-2`** (`llama.cpp` bindings) | `0.1.161` | **Local quantized LLM reasoning / RAG** (GGUF) | CPU (AVX/NEON), Vulkan, Metal, CUDA | Desktop strong; mobile RAM/thermal-gated (small 1–4B models only) | `Green` — MIT (watch C++ build toolchain: needs `cmake` + C++ compiler, `ENV-05`) |
| **`whisper-rs`** (`whisper.cpp` bindings) | `0.16.0` | **Local STT audio/video transcription w/ timestamps** | CPU, Metal, Vulkan, CUDA, CoreML | Desktop strong; mobile small/tiny models only | `Green` — Unlicense/MIT (`whisper.cpp`); watch C++ build deps & model download consent |
| **`candle-core`** (pure Rust ML) | `0.11.1` | Small embeddings / fallback where C++ build is impossible | CPU, Metal, CUDA | Good portability, smaller ecosystem for SOTA quantized LLMs | `Green` — MIT/Apache-2.0 |
| **OS-native AI** (Core ML / LiteRT / DirectML) | OS SDK | Optional power-efficient mobile/macOS acceleration | NPU / GPU | Best battery & jetsam behavior on iOS/Android | `Green` — Platform SDK (behind `nexus_ai` provider trait) |

**Draft Recommendation (`OQ-08`)**:
- Keep **`nexus_ai` strictly provider-neutral** with separate traits for `Embedder`, `Transcriber`, `OcrEngine`, and `LlmRunner`.
- Default local stack: **`ort` (stable 2.x when finalized) for embeddings/reranking/OCR/vision**, **`whisper.cpp` (optional pack) for local STT**, **`llama.cpp` (optional pack) for local GGUF LLM**, plus **OS-native OCR/accelerators** where available — **no giant models bundled in the core installer** (`NFR-PERF-04`, `EC-19`).

## 4. WS-6 — Real Transitive License Audit (`Cargo.lock`)

Programmatically inspected **all 209 external crates** locked across `prototypes/p02_search_bench/Cargo.lock` and `prototypes/p02_bridge_spike/rust_core/Cargo.lock` against `~/.cargo/registry/src`:

| SPDX License Expression | Crate Count | Status |
|---|---:|---|
| `MIT OR Apache-2.0` / `Apache-2.0 OR MIT` / `MIT/Apache-2.0` / `Apache-2.0 / MIT` | **140** | `Green` |
| `MIT` | **31** | `Green` |
| `Unlicense OR MIT` / `Unlicense/MIT` | **5** | `Green` |
| `BSD-3-Clause` / `BSD-2-Clause` variants | **6** | `Green` |
| `Apache-2.0` / `Apache-2.0 WITH LLVM-exception` variants | **4** | `Green` |
| `(MIT OR Apache-2.0) AND Unicode-3.0` | **2** | `Green` |
| `Zlib` / `zlib-acknowledgement` variants | **3** | `Green` |
| `Apache-2.0 / MIT / MPL-2.0` (`htmlescape-0.3.1`) | **1** | `Green` *(elect Apache-2.0 or MIT)* |
| Platform-specific manifests not fetched for Windows host | **17** | `Amber` *(verify cross-target via `cargo-deny` in P1.3)* |
| **GPL / AGPL / LGPL / Nonfree / Unspecified** | **0** | `Green` |

*Total: `192 inspected + 17 unfetched host-irrelevant = 209` (exact match).*

**Mandatory P1.3 CI Audit Tooling (`NFR-SEC-01`, `NFR-LIC-01`)**:
- `cargo-deny` (`0.22.3`): enforce allowed SPDX allowlist, ban `GPL`/`AGPL`/`nonfree`, duplicate/source checks across **all** target triples.
- `cargo-audit` (`0.23.0`): RustSec advisory checks on every PR & scheduled run.
- **SBOM**: generate CycloneDX/SPDX SBOM per platform artifact in GitHub Actions (`FR-OPS-04`).
- **Pre-adoption gate**: NO dependency enters `Cargo.toml` without passing license + patent + CVE review; `OQ-07` (NEXUS's own license) must be decided before finalizing copyleft compatibility rules in P1.1.
