//! Opt-in ONNX Runtime (`ort` `load-dynamic`) + pure-Rust image/tokenizer backend for SigLIP
//! (`ADR-007`, `Subphase 18.1`).
//!
//! Security, safety & honesty invariants:
//! - Compiled **only** when `--features siglip-ort` is enabled (default OFF).
//! - Zero `unsafe` code (`unsafe_code = "forbid"`).
//! - Zero auto-downloads and zero network egress.
//! - Resolves ONNX Runtime dynamically from `ORT_DYLIB_PATH` or explicit `pack_dir` candidates.
//! - Honestly returns `NexusErrorCode::ModelUnavailable` with exact reason when weights,
//!   `tokenizer.json`, or the ONNX Runtime shared library are missing or incompatible.

use crate::quantize::validate_and_normalize;
use crate::visual_encoder::SIGLIP_DIM;
use image::imageops::FilterType;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use ort::environment::Environment;
use ort::session::Session;
use ort::value::Tensor;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use tokenizers::{EncodeOptions, Tokenizer};

/// Spatial resolution expected by `siglip-base-patch16-224`.
pub const SIGLIP_IMAGE_SIZE: u32 = 224;

/// Fixed text sequence length expected by `siglip-base-patch16-224`.
pub const SIGLIP_MAX_TEXT_TOKENS: usize = 64;

/// Defensive compressed image byte cap before decoding untrusted user files (`64 MiB`).
pub const MAX_SIGLIP_IMAGE_BYTES: usize = 64 * 1024 * 1024;

/// Defensive decoded image edge cap before allocating pixel buffers (`16 384 px`).
pub const MAX_SIGLIP_IMAGE_DIM: u32 = 16_384;

/// Total element count of a single preprocessed `[1, 3, 224, 224]` `f32` vision tensor.
pub const SIGLIP_PIXEL_ELEMENTS: usize =
    3 * (SIGLIP_IMAGE_SIZE as usize) * (SIGLIP_IMAGE_SIZE as usize);

/// Canonical SigLIP normalization parameters (`x / 255.0` then `(x - 0.5) / 0.5` → `[-1.0, 1.0]`).
const SIGLIP_NORM_MEAN: f32 = 0.5;
const SIGLIP_NORM_STD: f32 = 0.5;

/// Process-global ONNX Runtime environment (initialized at most once per process).
static ORT_ENV: OnceLock<Arc<Environment>> = OnceLock::new();

/// Discovered local file paths inside a SigLIP pack directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigLipArtifacts {
    /// Vision encoder ONNX graph (`vision_model*.onnx`).
    pub vision_onnx: PathBuf,
    /// Text encoder ONNX graph (`text_model*.onnx`).
    pub text_onnx: PathBuf,
    /// HuggingFace `tokenizer.json` for SigLIP Unigram/SentencePiece text encoding.
    pub tokenizer_json: PathBuf,
    /// ONNX Runtime dynamic library path (`ORT_DYLIB_PATH` or sibling in `pack_dir`).
    pub ort_dylib: Option<PathBuf>,
}

/// Platform-specific candidate filenames for the ONNX Runtime shared library.
pub const fn ort_dylib_filename() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "onnxruntime.dll"
    }
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    {
        "libonnxruntime.dylib"
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "ios")))]
    {
        "libonnxruntime.so"
    }
}

/// Inspect `pack_dir` honestly for SigLIP ONNX graphs, `tokenizer.json`, and ORT shared library.
pub fn discover_siglip_artifacts(pack_dir: &Path) -> NexusResult<SigLipArtifacts> {
    let vision_onnx = find_first_matching(
        pack_dir,
        &[
            "vision_model_int8.onnx",
            "vision_model_quantized.onnx",
            "vision_model.onnx",
        ],
    )
    .ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!(
                "weights_missing: SigLIP vision ONNX graph not found in '{}'",
                pack_dir.display()
            ),
            false,
        )
    })?;
    let text_onnx = find_first_matching(
        pack_dir,
        &[
            "text_model_int8.onnx",
            "text_model_quantized.onnx",
            "text_model.onnx",
        ],
    )
    .ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!(
                "weights_missing: SigLIP text ONNX graph not found in '{}'",
                pack_dir.display()
            ),
            false,
        )
    })?;
    let tokenizer_json = find_first_matching(pack_dir, &["tokenizer.json"]).ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!(
                "tokenizer_missing: SigLIP tokenizer.json not found in '{}'",
                pack_dir.display()
            ),
            false,
        )
    })?;

    let ort_dylib = std::env::var_os("ORT_DYLIB_PATH")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .filter(|p| p.is_file())
        .or_else(|| find_first_matching(pack_dir, &[ort_dylib_filename()]));

    Ok(SigLipArtifacts {
        vision_onnx,
        text_onnx,
        tokenizer_json,
        ort_dylib,
    })
}

fn find_first_matching(dir: &Path, names: &[&str]) -> Option<PathBuf> {
    for name in names {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

/// Decode, validate dimensions, resize-cover, center-crop to `224×224`, and normalize into
/// `NCHW` `[1, 3, 224, 224]` `f32` (`[-1.0, 1.0]`) matching `google/siglip-base-patch16-224`.
pub fn preprocess_image_224_nchw(image_bytes: &[u8]) -> NexusResult<Vec<f32>> {
    if image_bytes.is_empty() {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "empty image bytes passed to SigLIP preprocessor",
            false,
        ));
    }
    if image_bytes.len() > MAX_SIGLIP_IMAGE_BYTES {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!(
                "image exceeds {} byte SigLIP decode limit",
                MAX_SIGLIP_IMAGE_BYTES
            ),
            false,
        ));
    }

    let reader = image::ImageReader::new(std::io::Cursor::new(image_bytes))
        .with_guessed_format()
        .map_err(|e| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("unsupported or unreadable image format: {e}"),
                false,
            )
        })?;
    let (w, h) = reader.into_dimensions().map_err(|e| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("failed to read image dimensions: {e}"),
            false,
        )
    })?;
    if w == 0 || h == 0 || w > MAX_SIGLIP_IMAGE_DIM || h > MAX_SIGLIP_IMAGE_DIM {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("image dimensions {w}x{h} outside safe SigLIP bounds"),
            false,
        ));
    }

    let decoded = image::load_from_memory(image_bytes).map_err(|e| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("failed to decode image pixels: {e}"),
            false,
        )
    })?;
    let resized =
        decoded.resize_to_fill(SIGLIP_IMAGE_SIZE, SIGLIP_IMAGE_SIZE, FilterType::Triangle);
    let rgb = resized.to_rgb8();

    let plane = (SIGLIP_IMAGE_SIZE as usize) * (SIGLIP_IMAGE_SIZE as usize);
    let mut out = vec![0.0f32; SIGLIP_PIXEL_ELEMENTS];
    for y in 0..SIGLIP_IMAGE_SIZE as usize {
        for x in 0..SIGLIP_IMAGE_SIZE as usize {
            let px = rgb.get_pixel(x as u32, y as u32);
            let idx = y * (SIGLIP_IMAGE_SIZE as usize) + x;
            out[idx] = ((px[0] as f32 / 255.0) - SIGLIP_NORM_MEAN) / SIGLIP_NORM_STD;
            out[plane + idx] = ((px[1] as f32 / 255.0) - SIGLIP_NORM_MEAN) / SIGLIP_NORM_STD;
            out[2 * plane + idx] = ((px[2] as f32 / 255.0) - SIGLIP_NORM_MEAN) / SIGLIP_NORM_STD;
        }
    }
    Ok(out)
}

/// Pad or truncate token IDs strictly to `SIGLIP_MAX_TEXT_TOKENS` (`64`), returning
/// `(input_ids, attention_mask)` as `i64` tensors ready for ONNX Runtime.
pub fn pad_or_truncate_tokens(raw_ids: &[u32], pad_token_id: u32) -> (Vec<i64>, Vec<i64>) {
    let mut ids = vec![i64::from(pad_token_id); SIGLIP_MAX_TEXT_TOKENS];
    let mut mask = vec![0i64; SIGLIP_MAX_TEXT_TOKENS];
    let count = raw_ids.len().min(SIGLIP_MAX_TEXT_TOKENS);
    for (i, &tok) in raw_ids.iter().take(count).enumerate() {
        ids[i] = i64::from(tok);
        mask[i] = 1;
    }
    (ids, mask)
}

/// Loaded ONNX Runtime SigLIP dual-encoder session (`Send + Sync`, lazily initialized).
pub struct SigLipOrtSession {
    vision: Mutex<Session>,
    text: Mutex<Session>,
    tokenizer: Tokenizer,
    pad_token_id: u32,
    text_uses_attention_mask: bool,
}

impl std::fmt::Debug for SigLipOrtSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SigLipOrtSession")
            .field("pad_token_id", &self.pad_token_id)
            .field("text_uses_attention_mask", &self.text_uses_attention_mask)
            .finish_non_exhaustive()
    }
}

impl SigLipOrtSession {
    /// Load ONNX Runtime dynamically, build vision/text sessions, and load `tokenizer.json`.
    pub fn load(pack_dir: &Path) -> NexusResult<Self> {
        let artifacts = discover_siglip_artifacts(pack_dir)?;
        let dylib_path = artifacts.ort_dylib.ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "runtime_missing: '{}' not found in '{}' and ORT_DYLIB_PATH is unset",
                    ort_dylib_filename(),
                    pack_dir.display()
                ),
                false,
            )
        })?;

        let env = init_ort_env(&dylib_path)?;
        let vision = Session::builder(&env)
            .map_err(map_ort_err)?
            .with_intra_threads(2)
            .map_err(map_ort_err)?
            .commit_from_file(&artifacts.vision_onnx)
            .map_err(map_ort_err)?;
        let text = Session::builder(&env)
            .map_err(map_ort_err)?
            .with_intra_threads(2)
            .map_err(map_ort_err)?
            .commit_from_file(&artifacts.text_onnx)
            .map_err(map_ort_err)?;
        let text_uses_attention_mask = text.inputs().iter().any(|i| i.name() == "attention_mask");

        let tokenizer = tokenizers::from_file(&artifacts.tokenizer_json).map_err(|e| {
            NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!("failed to load SigLIP tokenizer.json: {e}"),
                false,
            )
        })?;
        // Google SigLIP uses SentencePiece `</s>` (ID 1) as pad/eos token.
        let pad_token_id = tokenizer
            .token_to_id("</s>")
            .or_else(|| tokenizer.token_to_id("<pad>"))
            .unwrap_or(1);

        Ok(Self {
            vision: Mutex::new(vision),
            text: Mutex::new(text),
            tokenizer,
            pad_token_id,
            text_uses_attention_mask,
        })
    }

    /// Encode raw image bytes into a normalized `768`-dim embedding vector.
    pub fn encode_image(&self, image_bytes: &[u8], cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "visual encoding cancelled",
                false,
            ));
        }
        let pixels = preprocess_image_224_nchw(image_bytes)?;
        let tensor = Tensor::from_array((
            [
                1usize,
                3,
                SIGLIP_IMAGE_SIZE as usize,
                SIGLIP_IMAGE_SIZE as usize,
            ],
            pixels,
        ))
        .map_err(map_ort_err)?;
        let mut session = self.vision.lock().map_err(|_| {
            NexusError::new(
                NexusErrorCode::Internal,
                "SigLIP vision session lock poisoned",
                false,
            )
        })?;
        let outputs = session
            .run(ort::inputs!["pixel_values" => tensor])
            .map_err(map_ort_err)?;
        extract_normalized_embedding(&outputs)
    }

    /// Encode a natural-language query into a normalized `768`-dim embedding vector.
    pub fn encode_text_query(&self, query: &str, cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "visual query encoding cancelled",
                false,
            ));
        }
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "empty query passed to SigLIP text encoder",
                false,
            ));
        }
        // Lowercase matching Google SigLIP training convention (SentencePiece unigram).
        let lowered = trimmed.to_ascii_lowercase();
        let encodings = self
            .tokenizer
            .encode(lowered, &EncodeOptions::default())
            .wait()
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("SigLIP tokenization failed: {e}"),
                    false,
                )
            })?;
        let raw_ids = encodings.first().map(|e| e.ids()).unwrap_or(&[]);
        let (input_ids, attention_mask) = pad_or_truncate_tokens(raw_ids, self.pad_token_id);

        let ids_tensor = Tensor::from_array(([1usize, SIGLIP_MAX_TEXT_TOKENS], input_ids))
            .map_err(map_ort_err)?;
        let mut session = self.text.lock().map_err(|_| {
            NexusError::new(
                NexusErrorCode::Internal,
                "SigLIP text session lock poisoned",
                false,
            )
        })?;
        let outputs = if self.text_uses_attention_mask {
            let mask_tensor =
                Tensor::from_array(([1usize, SIGLIP_MAX_TEXT_TOKENS], attention_mask))
                    .map_err(map_ort_err)?;
            session
                .run(ort::inputs![
                    "input_ids" => ids_tensor,
                    "attention_mask" => mask_tensor,
                ])
                .map_err(map_ort_err)?
        } else {
            session
                .run(ort::inputs!["input_ids" => ids_tensor])
                .map_err(map_ort_err)?
        };
        extract_normalized_embedding(&outputs)
    }
}

fn init_ort_env(dylib_path: &Path) -> NexusResult<Arc<Environment>> {
    if let Some(env) = ORT_ENV.get() {
        return Ok(Arc::clone(env));
    }
    let built = ort::init_from(dylib_path)
        .map_err(|e| {
            NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!("runtime_load_failed: {e}"),
                false,
            )
        })?
        .with_name("nexus-siglip")
        .build()
        .map_err(map_ort_err)?;
    let arc = Arc::new(built);
    let _ = ORT_ENV.set(Arc::clone(&arc));
    Ok(ORT_ENV.get().map(Arc::clone).unwrap_or(arc))
}

fn extract_normalized_embedding(
    outputs: &ort::session::SessionOutputs<'_>,
) -> NexusResult<Vec<f32>> {
    let preferred = [
        "pooler_output",
        "image_embeds",
        "text_embeds",
        "image_features",
        "text_features",
    ];
    let value = preferred
        .iter()
        .find_map(|name| outputs.get(*name))
        .or_else(|| (outputs.len() > 0).then(|| &outputs[0]))
        .ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::Internal,
                "SigLIP ONNX graph returned zero outputs",
                false,
            )
        })?;
    let (_shape, data) = value.try_extract_tensor::<f32>().map_err(map_ort_err)?;
    if data.len() != SIGLIP_DIM {
        return Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            format!(
                "incompatible_model: expected {SIGLIP_DIM}-dim SigLIP output, got {}",
                data.len()
            ),
            false,
        ));
    }
    validate_and_normalize(data, SIGLIP_DIM)
}

fn map_ort_err<R>(err: ort::Error<R>) -> NexusError {
    NexusError::new(
        NexusErrorCode::ModelUnavailable,
        format!("onnxruntime error: {err}"),
        false,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, ImageFormat, Rgb};
    use std::io::Cursor;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn preprocess_image_resizes_crops_and_normalizes_to_minus_one_plus_one() {
        // Pure white image (255,255,255) -> all +1.0; pure black -> all -1.0.
        let white = ImageBuffer::from_pixel(32, 16, Rgb([255u8, 255, 255]));
        let mut png_bytes = Vec::new();
        white
            .write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
            .unwrap();
        let tensor = preprocess_image_224_nchw(&png_bytes).unwrap();
        assert_eq!(tensor.len(), SIGLIP_PIXEL_ELEMENTS);
        assert!(tensor.iter().all(|&v| (v - 1.0).abs() < 1e-4));

        let black = ImageBuffer::from_pixel(16, 32, Rgb([0u8, 0, 0]));
        let mut bmp_bytes = Vec::new();
        black
            .write_to(&mut Cursor::new(&mut bmp_bytes), ImageFormat::Bmp)
            .unwrap();
        let tensor_b = preprocess_image_224_nchw(&bmp_bytes).unwrap();
        assert_eq!(tensor_b.len(), SIGLIP_PIXEL_ELEMENTS);
        assert!(tensor_b.iter().all(|&v| (v + 1.0).abs() < 1e-4));
    }

    #[test]
    fn pad_or_truncate_tokens_enforces_siglip_64_length() {
        let (ids, mask) = pad_or_truncate_tokens(&[10, 20, 30], 1);
        assert_eq!(ids.len(), SIGLIP_MAX_TEXT_TOKENS);
        assert_eq!(mask.len(), SIGLIP_MAX_TEXT_TOKENS);
        assert_eq!(&ids[..4], &[10, 20, 30, 1]);
        assert_eq!(&mask[..4], &[1, 1, 1, 0]);

        let long: Vec<u32> = (0..100).collect();
        let (ids_l, mask_l) = pad_or_truncate_tokens(&long, 1);
        assert_eq!(ids_l.len(), SIGLIP_MAX_TEXT_TOKENS);
        assert_eq!(ids_l[63], 63);
        assert!(mask_l.iter().all(|&m| m == 1));
    }

    #[test]
    fn discover_reports_honest_missing_reasons_without_fabricating_embeddings() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("nexus_siglip_ort_{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();

        let err1 = discover_siglip_artifacts(&dir).unwrap_err();
        assert_eq!(err1.code, NexusErrorCode::ModelUnavailable);
        assert!(err1.message.contains("weights_missing"));

        std::fs::write(dir.join("vision_model_int8.onnx"), b"stub").unwrap();
        std::fs::write(dir.join("text_model_int8.onnx"), b"stub").unwrap();
        let err2 = discover_siglip_artifacts(&dir).unwrap_err();
        assert_eq!(err2.code, NexusErrorCode::ModelUnavailable);
        assert!(err2.message.contains("tokenizer_missing"));

        std::fs::write(dir.join("tokenizer.json"), b"{}").unwrap();
        let err3 = SigLipOrtSession::load(&dir).unwrap_err();
        assert_eq!(err3.code, NexusErrorCode::ModelUnavailable);
        assert!(
            err3.message.contains("runtime_missing")
                || err3.message.contains("runtime_load_failed")
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
