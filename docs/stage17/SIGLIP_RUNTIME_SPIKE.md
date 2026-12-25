# Spike — Real `ort` vs `candle` SigLIP Runtime Integration

**Date:** 2026-12-24  
**Scope:** Evidence-based evaluation of Rust inference backends (`ort` vs `candle`), pure-Rust image decoding, tokenization, SigLIP INT8 ONNX model format, SPDX licensing (`NFR-LIC-01`), `unsafe_code = "forbid"` compatibility, disk/RAM/binary-size budgets, and cross-platform packaging (Android, Windows, Linux, macOS).  
**Status:** Read-only spike complete — **zero `Cargo.toml` or runtime edits made**. Requires explicit user approval before starting implementation.

---

## 1. Local Workspace & Environment Ground Truth

Inspected locally on 2026-12-24:
- **Toolchain:** `rustc 1.99.1 (58cf8f9c3 2026-10-13)`, `cargo 1.99.1 (5f94df478 2026-08-27)`
- **Host build tools:** MSVC 2022 (`cl.exe`/`link.exe`) **present**; `clang.exe` (llvm-mingw) **present**; `cmake` **MISSING**; `python3` WindowsApps stub only
- **Disk free space (`ENV-02` BLOCKER):**
  - `C:` = **2.92 GB free** (insufficient headroom to safely compile `ort` + `tokenizers` + `image` + `openssl-sys` in `C:\nexus-bench\target-msvc`)
  - `I:` = **17.55 GB free** *(workspace policy keeps `CARGO_TARGET_DIR` off `I:`)*
- **Workspace invariants:**
  - `[workspace.lints.rust] unsafe_code = "forbid"` across all 20 core crates (only `nexus-frb-glue` is outside core)
  - `deny.toml` allows: `MIT`, `Apache-2.0`, `Apache-2.0 WITH LLVM-exception`, `BSD-2-Clause`, `BSD-3-Clause`, `BSL-1.0`, `CC0-1.0`, `ISC`, `Zlib`, `Unlicense`, `Unicode-3.0`, `blessing`, `WTFPL`
  - `crates/nexus-semantic/Cargo.toml` currently has **zero** ML/tensor/tokenizer/image-decoder dependencies (only `nexus-kernel`, `nexus-domain`, `nexus-storage`, `nexus-search`, `sha2`)
  - `crates/nexus-semantic/src/visual_encoder.rs` defines `VisualEncoder` trait (`SIGLIP_DIM = 768`) and `SigLipLocalRunner`, which currently always returns `NexusErrorCode::ModelUnavailable`
  - `crates/nexus-ai/src/model_packs.rs` currently checks file extensions only (`.onnx`/`.safetensors`/`.bin`/`.gguf`) without computing/verifying actual SHA-256 digests against pinned hashes

---

## 2. Backend Comparison: `ort` vs `candle`

| Dimension | `ort` (`v2.0.0-rc.15`, `load-dynamic`) *(Recommended)* | `candle` (`v0.11.1`, `candle-core`/`-nn`/`-transformers`) |
|---|---|---|
| **License (`NFR-LIC-01`)** | `MIT OR Apache-2.0` (**Clean**) | `MIT OR Apache-2.0` (**Clean**) |
| **SigLIP support** | Runs official split ONNX graphs (`vision_model` + `text_model`) | Built-in `candle_transformers::models::siglip` (`VisionModel` + `TextModel`) |
| **Quantized model size** | **~203–230 MB** INT8/UINT8 ONNX bundle (`~210 MB` weights) | **~813 MB** FP32 safetensors (no built-in `q4`/`q8` GGML path for `models::siglip`) |
| **Peak RAM (strict `unsafe_code = "forbid"`)** | Streams/maps inside ONNX Runtime C++ allocator; bounded CPU arena (`~300–450 MB` peak for INT8) | `from_mmaped_safetensors` requires `unsafe`; safe `from_buffered_safetensors` / `from_tensors` loads full weights into heap RAM (**~800 MB–1.2 GB+**) |
| **Core crate `unsafe` impact** | **0 `unsafe` in NEXUS crates** (safe Rust API wraps ORT C API) | **0 `unsafe` in NEXUS crates** only if using buffered load (high RAM penalty) |
| **Native binary overhead** | Windows `onnxruntime.dll` (CPU x64): **~11–13 MB** (+ ~1–2 MB shared providers); Android `libonnxruntime.so` (`arm64-v8a` CPU): **~16–33 MB** uncompressed (**~9–12 MB** compressed, **~4–9 MB** custom minimal build). With `load-dynamic`, can be opt-in downloaded outside base APK/installer! | Pure Rust static code (no external `.dll`/`.so`), adds smaller binary delta (~5–10 MB stripped) |
| **Execution speed & HW acceleration** | Mature INT8 SIMD kernels (AVX2 / NEON) + optional DirectML (Win), CoreML (macOS), NNAPI/XNNPACK (Android) | Pure-CPU float math on Android (`gemm` + `rayon`); needs manual Android thread-pool capping & NDK tuning |
| **Risk / maturity** | `v2.0.0-rc.15` is still an RC; requires managing `ORT_DYLIB_PATH` or shipping/verifying native library | Stable pure-Rust builds; lacks INT8 SigLIP quantization and safe mmap |
| **Verdict** | **RECOMMEND** as primary opt-in backend (`siglip-ort` Cargo feature) | **REJECT** for primary mobile/desktop runtime due to 4× weight size & heap-RAM penalty without `unsafe` mmap |

### Alternatives Rejected & Revisit Triggers
- **Rejected — `candle` (`models::siglip` FP32/F16):** ~813 MB weights and non-mmap heap load blow past mobile and laptop RAM budgets (`BENCHMARK_BUDGETS.md`: `< 100 MB` idle mobile, `< 150 MB` idle desktop excl. models). *Revisit trigger:* if `candle-transformers` adds safe quantized INT8/Q4 SigLIP support with a safe mmap API.
- **Rejected — Flutter/Dart TFLite or third-party AI plugins:** Violates repository invariant (keep AI/search engines in Rust core, avoid duplicate Flutter AI frameworks and platform drift).
- **Rejected — Unverified dynamic `download-binaries` in CI/builds:** Violates offline-first/supply-chain rules; prefer `load-dynamic` with explicit pinned SHA-256 verification and user opt-in pack download.

---

## 3. Complete Supporting Pipeline (License & Safety Verified)

| Stage | Recommended Crate / Spec | Version & License | Key Notes & Risks |
|---|---|---|---|
| **Image decode & preprocess** | `image` (`default-features = false`, `features = ["jpeg", "png", "webp", "bmp"]`) | `v0.25.10` (`MIT OR Apache-2.0`) | Pure-Rust backends (`png`, `zune-jpeg`, `image-webp`); resize shorter side / center-crop to `224×224`, rescale `[0,1]`, normalize `mean=[0.5,0.5,0.5]`, `std=[0.5,0.5,0.5]`, layout `NCHW [1, 3, 224, 224]`. HEIC/AVIF deferred (no GPL/libheif). Enforce `MediaLimits` dimension guards before decode. |
| **Text tokenizer** | `tokenizers` (`default-features = false`, `features = ["unigram"]`, add `"regex"` / `fancy-regex` only if `tokenizer.json` requires it) | `v1.0.0` (`Apache-2.0`) | Loads official `tokenizer.json` (`32,000` SentencePiece vocab, `max_length = 64`, `padding = "max_length"`, truncation enabled). **Build risk:** `esaxx-rs` compiles C++ via `cc` — must verify on Android NDK (`aarch64-linux-android`) & Windows MSVC before merging. |
| **Model weights** | `google/siglip-base-patch16-224` (INT8/UINT8 ONNX export, e.g., split `vision_model` + `text_model`) | **`Apache-2.0`** | Inputs: Vision `pixel_values: float32[B, 3, 224, 224]`; Text `input_ids: int64[B, 64]` (+ optional `attention_mask` depending on export). Outputs: `pooler_output: float32[B, 768]`. Apply L2 normalization before storing/querying `visual_semantic.nxv1`. |
| **Vector store** | Existing `MultiShardVectorStore` (`visual_semantic.nxv1`, `i8` quantized) | Internal (`Apache-2.0`) | Already supports `768`-dim `i8` vectors, `timestamp_ms` sidecars, and `delete_file` pruning. **Calibration warning:** SigLIP raw cosine similarity between matching image/text pairs is typically lower than CLIP; existing `default_min_score = 0.22` **must** be recalibrated against a labeled real-photo eval set (positive + unrelated negative queries). |

---

## 4. Recommended ADR Update

Draft **ADR-007 (Opt-In Local Visual Search Runtime via `ort` `load-dynamic` + INT8 SigLIP)**:
- Gate inference behind a default-OFF Cargo feature (`siglip-ort`) in `crates/nexus-semantic` so core builds, tests, and base installers remain unaffected until opted in.
- Use `ort` `v2.0.0-rc.15` (`load-dynamic`) with `ORT_DYLIB_PATH` resolved strictly from verified app-managed directory (never untrusted paths or `cwd`).
- Enforce SHA-256 verification on both ONNX model files and the optional ONNX Runtime shared library before loading.
- Keep `SigLipLocalRunner` honest: report `ModelUnavailable` with exact reason (`runtime_missing`, `weights_missing`, `checksum_mismatch`, or `feature_disabled`).
- Maintain policy gating (`evaluate_policy` battery/thermal/RAM/offline caps) and zero auto-downloads (`consent_grants`).

---

## 5. Proposed Phased Implementation Plan *(Pending User Approval)*

1. **Prerequisite (`ENV-02`):** Free disk space on `C:` (currently `2.92 GB` free — recommend clearing old build caches / target artifacts to regain `>= 10 GB`).
2. **Subphase 18.1 — Feature-Gated `ort` + `image` + `tokenizers` Prototype (`nexus-semantic`):**
   - Add optional `siglip-ort` feature (`ort` `load-dynamic`, minimal `image`, minimal `tokenizers`).
   - Implement `preprocess_image_224_nchw` + `tokenize_siglip_64` + L2-normalized `encode_image` / `encode_text_query`.
   - Verify `cargo deny check`, `0` core `unsafe`, Windows MSVC build, and Android `aarch64` NDK cross-compile (`esaxx-rs` risk check).
3. **Subphase 18.2 — Verified Model Pack Manager (`nexus-ai`):**
   - Upgrade `model_packs.rs` from extension check to real SHA-256 streaming digest verification against pinned Apache-2.0 SigLIP ONNX artifacts + atomic temp-file install.
   - Add explicit user-triggered download/import (zero auto-download; opt-in `consent_grants`).
4. **Subphase 18.3 — End-to-End Runtime Wiring (`nexus-api` + `nexus-frb-glue`):**
   - Auto-open persistent `MultiShardVectorStore` on `EngineSession::open`.
   - Wire bounded, policy-governed `index_visual_media_with_backends` into `index_root` (images + video keyframes using `scene_boundaries` / 5 s fallback) and call `delete_file` when indexed files disappear.
   - Route `scoped_search_json` through `scoped_search_fused` when Visual Search Pack + runtime are active, preserving `hidden`/`locked`/modality/size/date filters.
5. **Subphase 18.4 — Real-Corpus Calibration & Cross-OS Validation:**
   - Test real JPEG/PNG/WebP/BMP photos with unrelated filenames (`"green"`, `"red car"`, `"yellow t-shirt"`, `"puppy"`, `"football"`, plus negative queries like `"submarines on mars"`).
   - Recalibrate `VisualSemantic` `min_score` (vs current `0.22`), verify persistence across restart, locked/hidden exclusion, and measure peak RAM, p95 search latency, throughput, and APK/installer delta across Windows, Android, Linux, and macOS.
