//! Provider-neutral STT transcription and video frame-decoder traits (`ADR-005`).

use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::path::Path;

/// Timestamped speech-to-text segment (always tagged `untrusted = true`).
#[derive(Clone, Debug, PartialEq)]
pub struct TranscriptSegment {
    /// Segment start time in milliseconds.
    pub start_ms: u64,
    /// Segment end time in milliseconds.
    pub end_ms: u64,
    /// Transcribed text (untrusted).
    pub text: String,
    /// Engine confidence in `[0.0, 1.0]`.
    pub confidence: f32,
    /// Mandatory prompt-injection firewall marker (`FR-AI-07`).
    pub untrusted: bool,
}

/// Provider-neutral local STT engine (e.g., optional `whisper.cpp` pack).
pub trait Transcriber: Send + Sync {
    /// Transcribe an audio file into timestamped segments.
    fn transcribe(
        &self,
        path: &Path,
        language: Option<&str>,
        cancel: &CancelToken,
    ) -> NexusResult<Vec<TranscriptSegment>>;
}

/// Provider-neutral video frame/metadata decoder (OS-native or LGPL FFmpeg — NEVER GPL/`nonfree`).
pub trait VideoDecoder: Send + Sync {
    /// Probe basic duration in milliseconds.
    fn duration_ms(&self, path: &Path) -> NexusResult<u64>;
    /// Extract a bounded thumbnail frame as encoded PNG/JPEG bytes at `timestamp_ms`.
    fn extract_frame(
        &self,
        path: &Path,
        timestamp_ms: u64,
        max_width: u32,
        cancel: &CancelToken,
    ) -> NexusResult<Vec<u8>>;
}

/// Honest baseline implementation used when optional STT/video backends are not installed.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableMediaBackend;

impl Transcriber for UnavailableMediaBackend {
    fn transcribe(
        &self,
        _path: &Path,
        _language: Option<&str>,
        _cancel: &CancelToken,
    ) -> NexusResult<Vec<TranscriptSegment>> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "local speech-to-text model not installed",
            false,
        ))
    }
}

impl VideoDecoder for UnavailableMediaBackend {
    fn duration_ms(&self, _path: &Path) -> NexusResult<u64> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "video decoder backend not configured (OS-native or LGPL FFmpeg optional)",
            false,
        ))
    }

    fn extract_frame(
        &self,
        _path: &Path,
        _timestamp_ms: u64,
        _max_width: u32,
        _cancel: &CancelToken,
    ) -> NexusResult<Vec<u8>> {
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "video frame decoder not configured",
            false,
        ))
    }
}
