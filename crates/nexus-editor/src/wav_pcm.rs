//! Pure-safe uncompressed PCM16 RIFF/WAV non-destructive audio editor (`S6-P6.3-01`).
//!
//! Security & licensing invariants:
//! - Zero external dependencies, zero `unsafe`, zero GPL codecs (`NFR-LIC-01`).
//! - Never modifies original files in place; callers export to a separate target path.
//! - Enforces hard byte cap (`MAX_WAV_BYTES`) and strict PCM16 header validation (`EC-08`).

use crate::media_editor::{fade_in_out_pcm_f32, normalize_peak_pcm_f32, trim_pcm_f32};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use nexus_media::MediaLimits;

/// Hard cap on WAV input buffer size parsed in memory (64 MiB).
pub const MAX_WAV_BYTES: usize = 64 * 1024 * 1024;

/// Decoded uncompressed PCM16 WAV audio buffer.
#[derive(Clone, Debug, PartialEq)]
pub struct WavPcm16 {
    /// Sample rate in Hz.
    pub sample_rate_hz: u32,
    /// Interleaved channel count.
    pub channels: u16,
    /// Normalized interleaved `f32` samples in `[-1.0, 1.0]`.
    pub samples: Vec<f32>,
}

/// Non-destructive audio edit recipe applied to a [`WavPcm16`] buffer.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WavEditRecipe {
    /// Optional trim range `(start_ms, end_ms)`.
    pub trim_ms: Option<(u64, u64)>,
    /// Optional linear fade-in frame count.
    pub fade_in_frames: usize,
    /// Optional linear fade-out frame count.
    pub fade_out_frames: usize,
    /// Optional target peak amplitude in `(0.0, 1.0]`.
    pub normalize_peak: Option<f32>,
}

/// Parse an uncompressed 16-bit integer PCM RIFF/WAV byte slice (`audio_format == 1`).
pub fn parse_wav_pcm16(bytes: &[u8], limits: &MediaLimits) -> NexusResult<WavPcm16> {
    if bytes.len() > MAX_WAV_BYTES {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!("WAV exceeds {MAX_WAV_BYTES}-byte in-memory cap"),
            false,
        ));
    }
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(corrupt("invalid RIFF/WAVE header"));
    }

    let mut pos = 12usize;
    let mut fmt_found = false;
    let mut sample_rate_hz = 0u32;
    let mut channels = 0u16;
    let mut data_slice: Option<&[u8]> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let chunk_len = u32::from_le_bytes([
            bytes[pos + 4],
            bytes[pos + 5],
            bytes[pos + 6],
            bytes[pos + 7],
        ]) as usize;
        let payload_start = pos + 8;
        let payload_end = payload_start
            .checked_add(chunk_len)
            .ok_or_else(|| corrupt("WAV chunk length overflow"))?;
        if payload_end > bytes.len() {
            return Err(corrupt("WAV chunk extends past EOF"));
        }
        let payload = &bytes[payload_start..payload_end];

        if id == b"fmt " {
            if payload.len() < 16 {
                return Err(corrupt("WAV fmt chunk truncated"));
            }
            let audio_format = u16::from_le_bytes([payload[0], payload[1]]);
            channels = u16::from_le_bytes([payload[2], payload[3]]);
            sample_rate_hz = u32::from_le_bytes([payload[4], payload[5], payload[6], payload[7]]);
            let bits_per_sample = u16::from_le_bytes([payload[14], payload[15]]);
            if audio_format != 1 || bits_per_sample != 16 {
                return Err(NexusError::new(
                    NexusErrorCode::ModelUnavailable,
                    format!(
                        "only uncompressed PCM16 WAV supported (got format={audio_format}, bits={bits_per_sample})"
                    ),
                    false,
                ));
            }
            if channels == 0 || sample_rate_hz == 0 {
                return Err(corrupt("WAV reports zero channels or sample rate"));
            }
            fmt_found = true;
        } else if id == b"data" {
            data_slice = Some(payload);
        }

        // RIFF chunks are word-aligned (even byte boundary).
        pos = payload_end.saturating_add(chunk_len & 1);
    }

    if !fmt_found {
        return Err(corrupt("missing WAV fmt chunk"));
    }
    let raw = data_slice.ok_or_else(|| corrupt("missing WAV data chunk"))?;
    let frame_bytes = usize::from(channels) * 2;
    if !raw.len().is_multiple_of(frame_bytes) {
        return Err(corrupt("WAV data chunk is not frame-aligned"));
    }
    let total_frames = raw.len() / frame_bytes;
    let duration_ms = (total_frames as u64)
        .saturating_mul(1_000)
        .checked_div(u64::from(sample_rate_hz))
        .unwrap_or(0);
    if duration_ms > limits.max_audio_duration_ms {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            "WAV duration exceeds audio safety cap",
            false,
        ));
    }

    let mut samples = Vec::with_capacity(raw.len() / 2);
    for &pair in raw.as_chunks::<2>().0 {
        let s = i16::from_le_bytes(pair);
        samples.push(f32::from(s) / 32768.0);
    }
    Ok(WavPcm16 {
        sample_rate_hz,
        channels,
        samples,
    })
}

/// Apply a non-destructive [`WavEditRecipe`] and return newly encoded PCM16 WAV bytes.
pub fn apply_wav_recipe(
    wav: &WavPcm16,
    recipe: &WavEditRecipe,
    limits: &MediaLimits,
) -> NexusResult<Vec<u8>> {
    let ch = usize::from(wav.channels);
    let mut working = match recipe.trim_ms {
        Some((start_ms, end_ms)) => trim_pcm_f32(
            &wav.samples,
            wav.sample_rate_hz,
            ch,
            start_ms,
            end_ms,
            limits,
        )?,
        None => wav.samples.clone(),
    };
    if recipe.fade_in_frames > 0 || recipe.fade_out_frames > 0 {
        fade_in_out_pcm_f32(
            &mut working,
            ch,
            recipe.fade_in_frames,
            recipe.fade_out_frames,
        )?;
    }
    if let Some(target_peak) = recipe.normalize_peak {
        normalize_peak_pcm_f32(&mut working, target_peak)?;
    }
    encode_wav_pcm16(wav.sample_rate_hz, wav.channels, &working)
}

/// Encode interleaved `f32` samples in `[-1.0, 1.0]` back to uncompressed PCM16 RIFF/WAV bytes.
pub fn encode_wav_pcm16(
    sample_rate_hz: u32,
    channels: u16,
    samples: &[f32],
) -> NexusResult<Vec<u8>> {
    if sample_rate_hz == 0 || channels == 0 || !samples.len().is_multiple_of(usize::from(channels))
    {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "invalid WAV encode parameters",
            false,
        ));
    }
    let data_bytes = u32::try_from(samples.len() * 2).map_err(|_| {
        NexusError::new(
            NexusErrorCode::ResourceLimit,
            "WAV output exceeds 4 GiB RIFF header limit",
            false,
        )
    })?;
    let byte_rate = sample_rate_hz
        .checked_mul(u32::from(channels))
        .and_then(|v| v.checked_mul(2))
        .ok_or_else(|| corrupt("WAV byte rate overflow"))?;
    let block_align = channels * 2;
    let riff_size = 36u32
        .checked_add(data_bytes)
        .ok_or_else(|| corrupt("WAV RIFF size overflow"))?;

    let mut out = Vec::with_capacity(44 + data_bytes as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&riff_size.to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes()); // PCM fmt chunk length
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM integer format
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate_hz.to_le_bytes());
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&block_align.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_bytes.to_le_bytes());

    for &s in samples {
        let safe = if s.is_finite() {
            s.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let q = (safe * 32767.0).round() as i16;
        out.extend_from_slice(&q.to_le_bytes());
    }
    Ok(out)
}

fn corrupt(msg: impl Into<String>) -> NexusError {
    NexusError::new(NexusErrorCode::CorruptData, msg, false)
}
