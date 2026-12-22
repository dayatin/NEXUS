# ADR-005: Provider-Neutral Local-First AI, Safe Editing & Licensing Policy

- **Status**: Accepted (Stage 0 → P0.3/S1)
- **Date**: 2026-12-22
- **Traces To**: `FR-AI-01..07`, `FR-ED-02/03`, `NFR-SEC-01`, `NFR-LIC-01`, `OQ-04`, `OQ-08`
- **Evidence**: [P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md](../stage0/P0_2_DEPENDENCY_AI_LICENSE_AUDIT.md) (real 209-crate SPDX scan + crates.io/license audit)

## Context
AI runtimes, OCR engines, PDF libraries, and video/audio codecs carry heavy binary footprints, mobile/thermal constraints, unsafe C/C++ parsing risk, and severe licensing/patent traps (AGPLv3, GPLv2+, `nonfree` unredistributable codecs, H.264/HEVC/AAC patents).

## Decision
1. **Provider-Neutral AI (`nexus_ai`)**: Separate deterministic algorithms from ML. Define independent traits: `Embedder`, `Reranker`, `OcrEngine`, `Transcriber`, and `LlmRunner`.
2. **Local-First Runtime Stack (no giant models bundled in core installer)**:
   - Embeddings / OCR / vision / reranking: **`ort` (ONNX Runtime stable `2.x`)** + OS-native OCR/accelerators (DirectML, Core ML, LiteRT).
   - Optional downloadable local STT pack: **`whisper-rs` (`whisper.cpp`)**.
   - Optional downloadable local LLM pack: **`llama-cpp-2` (`llama.cpp` GGUF)**, thermal/battery/RAM-gated (`EC-19` graceful unavailable-model UX).
   - Cloud AI providers: **strictly opt-in** per provider & scope with visible outbound-data indicators (`FR-AI-03`).
3. **Hard License & Patent Guardrails (`NFR-LIC-01`)**:
   - **Prohibited without explicit legal/user override**: **MuPDF** (`AGPLv3`), **GPL FFmpeg builds** (`--enable-gpl`, `libx264`, `libx265`), and **`libfdk_aac`** (`nonfree` — cannot be redistributed).
   - Prefer **PDFium** (BSD-style via `pdfium-render`) or `lopdf` (MIT), pure-Rust `image`/`csv`/`pulldown-cmark`/`zip`/`tar`/`sevenz-rust2`, **OS-native media encoders/decoders** (or dynamic LGPL FFmpeg `--disable-gpl --disable-nonfree`), and flag H.264/HEVC/AAC/HEIF SEP patent review before commercial scale.
   - Enforce SPDX allowlist + RustSec advisory checks via **`cargo-deny`** and **`cargo-audit`** in CI (P1.3).
4. **Honest Editing Fidelity**: Formats are gated by P6.4 golden round-trip verification (`DOCX`/`ODT`/`XLSX` limitations explicitly surfaced; never claim lossless editing prematurely).
5. **Untrusted Content Firewall (`FR-AI-07`)**: All file content, OCR text, transcripts, and filenames are treated as untrusted data — never executable instructions for tools or workflows.

## Consequences
- **Positive**: Zero AGPL/GPL contamination (verified 0/192 inspected Cargo manifests), slim core installer, portable AI upgrades, strong security/prompt-injection posture.
- **Negative**: Requires managing optional downloadable model packs, prebuilt PDFium binaries across OS targets, and careful FFmpeg/codec configuration.

## Alternatives Rejected
- **Embedding MuPDF or GPL FFmpeg**: Forces AGPL/GPL obligations or costly OEM licensing.
- **Bundling multi-GB LLMs in the base installer**: Violates storage, bandwidth, and mobile UX constraints.
- **Direct cloud-only AI**: Violates offline-first and zero-unauthorized-upload invariants.

## Revisit Triggers
- Re-evaluate once user confirms `OQ-07` (NEXUS monorepo license), when `ort 2.0` reaches stable, and before commercial distribution of HEVC/H.264/AAC software codecs.
