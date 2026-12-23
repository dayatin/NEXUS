//! Provider-neutral local audio-event encoder boundary for optional CLAP (`Subphase 6.2.3`).
//!
//! Security, licensing & honesty invariants:
//! - Pure Rust (`unsafe_code = "forbid"`), zero new dependencies, zero network egress.
//! - Uses Apache-2.0 `CLAP` (`512`-dim) weights when installed in the Speech & Audio Pack.
//! - Reports `NexusErrorCode::ModelUnavailable` honestly when weights or an inference runtime
//!   are absent — never fabricates audio embeddings.

use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::path::{Path, PathBuf};

/// Expected dimensionality of `clap-htsat-unfused` audio-event embeddings.
pub const CLAP_DIM: usize = 512;

/// Provider-neutral non-speech audio-event encoder (e.g. `"guitar"`, `"dog barking"`, `"applause"`).
pub trait AudioEventEncoder: Send + Sync {
    /// Model identifier stamped into `audio_event.nxv1`.
    fn model_id(&self) -> &str;

    /// Embedding dimensionality (typically [`CLAP_DIM`] = `512`).
    fn dim(&self) -> usize;

    /// Encode bounded audio clip bytes into a normalized event vector.
    fn encode_audio_clip(&self, audio_bytes: &[u8], cancel: &CancelToken) -> NexusResult<Vec<f32>>;

    /// Encode a short natural-language sound query (e.g. `"guitar"`, `"applause"`).
    fn encode_text_query(&self, query: &str, cancel: &CancelToken) -> NexusResult<Vec<f32>>;
}

/// Honest runtime-gated local `CLAP` runner checking the opt-in Speech & Audio Pack directory.
#[derive(Clone, Debug)]
pub struct ClapLocalRunner {
    /// Local model directory (defaults to `%LOCALAPPDATA%\NEXUS\models\speech-audio`).
    pub pack_dir: PathBuf,
    /// Stable model identifier.
    pub model_id: String,
}

impl ClapLocalRunner {
    /// Create a runner targeting `pack_dir`.
    pub fn new(pack_dir: impl Into<PathBuf>) -> Self {
        Self {
            pack_dir: pack_dir.into(),
            model_id: "clap-htsat-unfused-int8".to_owned(),
        }
    }

    /// True only when a `clap*.onnx` or `clap*.safetensors` weight artifact exists locally.
    pub fn has_weights(&self) -> bool {
        let Ok(entries) = std::fs::read_dir(&self.pack_dir) else {
            return false;
        };
        entries.flatten().any(|entry| {
            let p = entry.path();
            if !p.is_file() {
                return false;
            }
            let name = p
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_ascii_lowercase)
                .unwrap_or_default();
            name.contains("clap") && (name.ends_with(".onnx") || name.ends_with(".safetensors"))
        })
    }

    /// Resolve the default Speech & Audio Pack directory.
    pub fn default_pack_dir(models_root: Option<&Path>) -> PathBuf {
        if let Some(root) = models_root {
            return root.join("speech-audio");
        }
        if let Some(override_dir) = std::env::var_os("NEXUS_MODELS_DIR")
            && !override_dir.is_empty()
        {
            return PathBuf::from(override_dir).join("speech-audio");
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA")
            && !local.is_empty()
        {
            return PathBuf::from(local)
                .join("NEXUS")
                .join("models")
                .join("speech-audio");
        }
        std::env::temp_dir()
            .join("nexus-models")
            .join("speech-audio")
    }
}

impl AudioEventEncoder for ClapLocalRunner {
    fn model_id(&self) -> &str {
        &self.model_id
    }

    fn dim(&self) -> usize {
        CLAP_DIM
    }

    fn encode_audio_clip(
        &self,
        _audio_bytes: &[u8],
        cancel: &CancelToken,
    ) -> NexusResult<Vec<f32>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "audio event encoding cancelled",
                false,
            ));
        }
        if !self.has_weights() {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "CLAP audio-event weights not installed at '{}'",
                    self.pack_dir.display()
                ),
                false,
            ));
        }
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "CLAP weights detected, but no local ONNX/Candle inference backend is compiled in this build",
            false,
        ))
    }

    fn encode_text_query(&self, _query: &str, cancel: &CancelToken) -> NexusResult<Vec<f32>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "audio query encoding cancelled",
                false,
            ));
        }
        if !self.has_weights() {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "CLAP audio-event weights not installed at '{}'",
                    self.pack_dir.display()
                ),
                false,
            ));
        }
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "CLAP weights detected, but no local ONNX/Candle inference backend is compiled in this build",
            false,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clap_runner_degrades_honestly_when_weights_missing() {
        let runner = ClapLocalRunner::new(std::env::temp_dir().join("nexus-missing-clap"));
        let cancel = CancelToken::new();
        assert!(!runner.has_weights());
        assert_eq!(
            runner.encode_audio_clip(b"wav", &cancel).unwrap_err().code,
            NexusErrorCode::ModelUnavailable
        );
        assert_eq!(
            runner
                .encode_text_query("guitar", &cancel)
                .unwrap_err()
                .code,
            NexusErrorCode::ModelUnavailable
        );
    }
}
