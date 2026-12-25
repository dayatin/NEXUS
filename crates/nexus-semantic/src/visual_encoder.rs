//! Provider-neutral local visual/keyframe encoder boundary for SigLIP (`Subphase 6.2.2`).
//!
//! Security, licensing & honesty invariants:
//! - Pure Rust (`unsafe_code = "forbid"`), zero new dependencies, zero network egress.
//! - Uses Apache-2.0 `SigLIP` (`768`-dim) weights when installed in the opt-in Visual Search Pack.
//! - Reports `NexusErrorCode::ModelUnavailable` honestly when weights or an inference runtime
//!   are absent — never fabricates visual embeddings.

use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::path::{Path, PathBuf};

/// Expected dimensionality of `siglip-base-patch16-224` visual/text embeddings.
pub const SIGLIP_DIM: usize = 768;

/// Fallback keyframe sampling stride when video `scene_boundaries` are unavailable (`5 s`).
pub const KEYFRAME_FALLBACK_INTERVAL_MS: u64 = 5_000;

/// Defensive cap bounding keyframe encoding work per single video file.
pub const MAX_KEYFRAMES_PER_VIDEO: usize = 120;

/// Provider-neutral local vision-language encoder producing `768`-dim SigLIP embeddings.
pub trait VisualEncoder: Send + Sync {
    /// Model identifier stamped into `visual_semantic.nxv1`.
    fn model_id(&self) -> &str;

    /// Embedding dimensionality (typically [`SIGLIP_DIM`] = `768`).
    fn dim(&self) -> usize;

    /// Encode raw image or decoded video keyframe bytes into a normalized vector.
    fn encode_image(&self, image_bytes: &[u8], cancel: &CancelToken) -> NexusResult<Vec<f32>>;

    /// Encode a short natural-language visual query (e.g. `"red car"`, `"puppy"`, `"football"`).
    fn encode_text_query(&self, query: &str, cancel: &CancelToken) -> NexusResult<Vec<f32>>;
}

/// Honest runtime-gated local `SigLIP` runner inspecting the opt-in Visual Search Pack directory.
#[derive(Debug)]
pub struct SigLipLocalRunner {
    /// Local model directory (defaults to `%LOCALAPPDATA%\NEXUS\models\visual-search`).
    pub pack_dir: PathBuf,
    /// Stable model identifier.
    pub model_id: String,
    #[cfg(feature = "siglip-ort")]
    session: std::sync::OnceLock<crate::siglip_ort::SigLipOrtSession>,
}

impl Clone for SigLipLocalRunner {
    fn clone(&self) -> Self {
        Self {
            pack_dir: self.pack_dir.clone(),
            model_id: self.model_id.clone(),
            #[cfg(feature = "siglip-ort")]
            session: std::sync::OnceLock::new(),
        }
    }
}

impl SigLipLocalRunner {
    /// Create a runner targeting `pack_dir`.
    pub fn new(pack_dir: impl Into<PathBuf>) -> Self {
        Self {
            pack_dir: pack_dir.into(),
            model_id: "siglip-base-patch16-224-int8".to_owned(),
            #[cfg(feature = "siglip-ort")]
            session: std::sync::OnceLock::new(),
        }
    }

    #[cfg(feature = "siglip-ort")]
    fn get_or_load_session(&self) -> NexusResult<&crate::siglip_ort::SigLipOrtSession> {
        if let Some(s) = self.session.get() {
            return Ok(s);
        }
        let loaded = crate::siglip_ort::SigLipOrtSession::load(&self.pack_dir)?;
        let _ = self.session.set(loaded);
        self.session.get().ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::Internal,
                "failed to cache SigLIP ORT session",
                false,
            )
        })
    }

    /// True when at least one `.onnx` or `.safetensors` artifact exists in `pack_dir`.
    pub fn has_weights(&self) -> bool {
        let Ok(entries) = std::fs::read_dir(&self.pack_dir) else {
            return false;
        };
        entries.flatten().any(|entry| {
            let p = entry.path();
            p.is_file()
                && matches!(
                    p.extension()
                        .and_then(|e| e.to_str())
                        .map(str::to_ascii_lowercase)
                        .as_deref(),
                    Some("onnx" | "safetensors")
                )
        })
    }

    /// Locate the expected Visual Search Pack directory from `pack_root` or environment defaults.
    pub fn default_pack_dir(models_root: Option<&Path>) -> PathBuf {
        if let Some(root) = models_root {
            return root.join("visual-search");
        }
        if let Some(override_dir) = std::env::var_os("NEXUS_MODELS_DIR")
            && !override_dir.is_empty()
        {
            return PathBuf::from(override_dir).join("visual-search");
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA")
            && !local.is_empty()
        {
            return PathBuf::from(local)
                .join("NEXUS")
                .join("models")
                .join("visual-search");
        }
        std::env::temp_dir()
            .join("nexus-models")
            .join("visual-search")
    }
}

impl VisualEncoder for SigLipLocalRunner {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn dim(&self) -> usize {
        SIGLIP_DIM
    }

    fn encode_image(&self, image_bytes: &[u8], cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "visual encoding cancelled",
                false,
            ));
        }
        if !self.has_weights() {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "Visual Search Pack (SigLIP) is not installed at '{}'",
                    self.pack_dir.display()
                ),
                false,
            ));
        }
        #[cfg(feature = "siglip-ort")]
        {
            return self
                .get_or_load_session()?
                .encode_image(image_bytes, cancel);
        }
        #[cfg(not(feature = "siglip-ort"))]
        {
            let _ = image_bytes;
            Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                "SigLIP weights detected, but no local ONNX/Candle inference backend is compiled in this build",
                false,
            ))
        }
    }

    fn encode_text_query(&self, query: &str, cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "visual query encoding cancelled",
                false,
            ));
        }
        if !self.has_weights() {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "Visual Search Pack (SigLIP) is not installed at '{}'",
                    self.pack_dir.display()
                ),
                false,
            ));
        }
        #[cfg(feature = "siglip-ort")]
        {
            return self.get_or_load_session()?.encode_text_query(query, cancel);
        }
        #[cfg(not(feature = "siglip-ort"))]
        {
            let _ = query;
            Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                "SigLIP weights detected, but no local ONNX/Candle inference backend is compiled in this build",
                false,
            ))
        }
    }
}

/// Choose bounded video keyframe timestamps using `scene_boundaries` when available,
/// falling back to 1 keyframe every `5 000 ms` (`5 s`), capped at [`MAX_KEYFRAMES_PER_VIDEO`].
pub fn sample_keyframe_timestamps_ms(duration_ms: u64, scene_starts_ms: &[u64]) -> Vec<u64> {
    if !scene_starts_ms.is_empty() {
        let mut sorted: Vec<u64> = scene_starts_ms.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        sorted.truncate(MAX_KEYFRAMES_PER_VIDEO);
        return sorted;
    }
    if duration_ms == 0 {
        return vec![0];
    }
    let mut out = Vec::new();
    let mut ts = 0u64;
    while ts < duration_ms && out.len() < MAX_KEYFRAMES_PER_VIDEO {
        out.push(ts);
        ts = ts.saturating_add(KEYFRAME_FALLBACK_INTERVAL_MS);
    }
    if out.is_empty() {
        out.push(0);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_keyframes_prefers_scene_boundaries_and_falls_back_to_5s_stride() {
        assert_eq!(
            sample_keyframe_timestamps_ms(30_000, &[12_000, 0, 12_000, 24_500]),
            vec![0, 12_000, 24_500]
        );
        assert_eq!(
            sample_keyframe_timestamps_ms(16_000, &[]),
            vec![0, 5_000, 10_000, 15_000]
        );
        assert_eq!(sample_keyframe_timestamps_ms(0, &[]), vec![0]);
        assert_eq!(
            sample_keyframe_timestamps_ms(10_000_000, &[]).len(),
            MAX_KEYFRAMES_PER_VIDEO
        );
    }

    #[test]
    fn siglip_runner_degrades_honestly_when_pack_not_installed() {
        let runner = SigLipLocalRunner::new(std::env::temp_dir().join("nexus-missing-siglip"));
        let cancel = CancelToken::new();
        assert!(!runner.has_weights());
        assert_eq!(
            runner.encode_image(b"png", &cancel).unwrap_err().code,
            NexusErrorCode::ModelUnavailable
        );
        assert_eq!(
            runner
                .encode_text_query("red car", &cancel)
                .unwrap_err()
                .code,
            NexusErrorCode::ModelUnavailable
        );
    }
}
