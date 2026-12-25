# ADR-007: Opt-In Local Visual Search Runtime (`ort` `load-dynamic` + INT8 SigLIP)

**Status:** Accepted (Subphase 18.1 — default-OFF `siglip-ort` feature prototype)  
**Date:** 2026-12-24

---

## Context
NEXUS already ships an `i8` quantized multi-shard `NXV1` vector store (`crates/nexus-semantic/src/multishard.rs`), an opt-in model pack inspector (`crates/nexus-ai/src/model_packs.rs`), and the `VisualEncoder` trait (`crates/nexus-semantic/src/visual_encoder.rs`). Prior to this ADR, `SigLipLocalRunner` had no compiled inference backend, image decoder, or text tokenizer, so neural queries (`"red car"`, `"yellow t-shirt"`, `"puppy"`) unconditionally returned `NexusErrorCode::ModelUnavailable`.

The [SIGLIP_RUNTIME_SPIKE.md](../stage17/SIGLIP_RUNTIME_SPIKE.md) compared `ort` (`v2.0.0-rc.15`) against `candle` (`v0.11.1`) under NEXUS invariants (`NFR-LIC-01`, `unsafe_code = "forbid"`, offline-first, mobile/laptop RAM limits, zero duplicate Flutter AI frameworks).

## Options Considered

1. **`ort` (`v2.0.0-rc.15`, `default-features = false, features = ["load-dynamic", "api-20"]`) + INT8 ONNX SigLIP *(Chosen)*:**
   - License: `MIT OR Apache-2.0`; model `google/siglip-base-patch16-224`: `Apache-2.0`.
   - Quantized bundle: **~203–230 MB** INT8/UINT8 ONNX (`~210 MB` weights) vs ~813 MB FP32 safetensors.
   - `load-dynamic` keeps base installers/APKs slim until opted in and resolves the ONNX Runtime shared library dynamically from an explicit app-managed path (`ORT_DYLIB_PATH` or `pack_dir` candidate).
   - Zero `unsafe` in NEXUS core crates; bounded CPU arena memory; hardware EPs available per OS later (DirectML, CoreML, NNAPI/XNNPACK).
   - `api-20` preserves compatibility with ONNX Runtime `>= 1.20.x` instead of locking to `1.31.x`.

2. **`candle` (`v0.11.1`, `candle-transformers::models::siglip`) *(Rejected)*:**
   - No built-in `q4`/`q8` GGML quantization for `models::siglip` (~813 MB FP32 weights).
   - `VarBuilder::from_mmaped_safetensors` requires `unsafe`; safe buffered loading spikes heap RAM to **~800 MB–1.2 GB+**, exceeding mobile/laptop budgets.

3. **Flutter/Dart TFLite or third-party AI plugins *(Rejected)*:**
   - Duplicates AI/search infrastructure outside Rust core and drifts across platforms.

## Decision
- Gate the real runtime behind a **default-OFF** Cargo feature `siglip-ort` in `crates/nexus-semantic` so default builds, CI, and base installers remain unaffected until explicitly enabled.
- Pair `ort` (`load-dynamic`, `api-20`) with minimal pure-Rust `image` (`v0.25.10`, `jpeg`/`png`/`webp`/`bmp`, zero `rayon`/`ravif`/`dav1d`) and `tokenizers` (`v1.0.1`, `unigram`/`normalizers`/`convert`/`regex`, zero `rayon`).
  - *Live eval update (Subphase 18.4):* `tokenizers` `"regex"` (`fancy-regex v0.19.2`, pure Rust) is required by SigLIP's `tokenizer.json` `Replace` normalizer.
- Preprocessing follows `google/siglip-base-patch16-224` exactly:
  - **Vision:** resize shorter side / center-crop to `224×224`, rescale `[0, 1]`, normalize `mean = [0.5, 0.5, 0.5]`, `std = [0.5, 0.5, 0.5]`, `NCHW [1, 3, 224, 224]` `f32`.
  - **Text:** `tokenizer.json` Unigram/SentencePiece, pad/truncate to `max_length = 64`, `input_ids: int64[1, 64]` (plus `attention_mask: int64[1, 64]` only when the ONNX graph exposes that input).
  - **Output:** L2-normalize `768`-dim `pooler_output` / first `f32` output tensor before indexing/querying `visual_semantic.nxv1`.
- **Honesty & security invariants:**
  - Never auto-download weights or shared libraries; never fabricate embeddings.
  - Report `NexusErrorCode::ModelUnavailable` with the exact reason (`feature_disabled`, `weights_missing`, `tokenizer_missing`, `runtime_missing`).
  - Enforce image dimension/byte caps before decoding untrusted user images (`FR-AI-07`).
  - Pin and verify SHA-256 checksums before loading downloaded artifacts (Subphase 18.2).
  - Recalibrate `VectorShardKind::VisualSemantic.default_min_score()` (currently `0.22`) against labeled real photos in Subphase 18.4.

## Consequences & Live Calibration Evidence (Subphase 18.4)
- Default workspace builds stay fast, small, and zero-ML-dep.
- Enabling `--features nexus-semantic/siglip-ort` unlocks real preprocessing, tokenization, and ONNX Runtime SigLIP execution inside the existing `VisualEncoder` trait and `NXV1` vector store.
- Verified locally on Windows x64 with `onnxruntime.dll v1.22.0` (`579b6364...559`, `12,418,080 B`), `vision_model_quantized.onnx` (`ef14a954...058`, `99,499,129 B`), `text_model_quantized.onnx` (`ad0329b1...ce2`, `111,475,220 B`), and `tokenizer.json` (`4a17c975...e08`, `2,398,744 B`) — total `225.8 MB`, SHA-256 verified before load.
- Live cosine matrix across 4 real Wikimedia Commons JPEGs under unrelated filenames (`x9a7f.jpg` = Red Ferrari F430, `doc_002.jpg` = Yellow Shirt, `inv_88.jpg` = Green Forest, `z04_receipt.jpg` = Golden Retriever puppy):
  - `"green"` → `inv_88.jpg` (`+0.0361`, runner-up `+0.0040`)
  - `"red car"` → `x9a7f.jpg` (`+0.0870`, runner-up `-0.0435`)
  - `"yellow t-shirt"` → `doc_002.jpg` (`+0.0968`, runner-up `+0.0038`)
  - `"puppy"` → `z04_receipt.jpg` (`+0.0766`, runner-up `-0.0146`)
  - `"football"` *(absent)* → max `-0.0050`
  - `"submarines on mars"` *(absent)* → max `-0.0288`
- **Recalibration applied:** `VectorShardKind::VisualSemantic.default_min_score()` changed from `0.22` (which rejected 100% of real SigLIP matches!) to **`0.025`**. *(Re-validate on a larger 50–100+ personal-photo corpus before tightening further.)*
