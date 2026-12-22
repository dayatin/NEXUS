//! Bounded, non-destructive media editing primitives & license-guarded export traits (`NFR-LIC-01`).

use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use nexus_media::{MediaLimits, validate_duration_ms, validate_image_dimensions};
use std::path::Path;

/// Codecs strictly prohibited by `NFR-LIC-01` without explicit legal/user override.
pub const BANNED_CODECS: &[&str] = &["libx264", "libx265", "libfdk_aac"];

/// Pure-Rust RGBA8 image buffer validated against [`MediaLimits`] pixel-flood caps (`EC-08`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RgbaImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaImage {
    /// Construct a validated RGBA8 buffer enforcing dimension/pixel caps and exact length.
    pub fn new(
        width: u32,
        height: u32,
        pixels: Vec<u8>,
        limits: &MediaLimits,
    ) -> NexusResult<Self> {
        validate_image_dimensions(width, height, limits)?;
        let expected = (width as usize)
            .checked_mul(height as usize)
            .and_then(|p| p.checked_mul(4))
            .ok_or_else(|| {
                NexusError::new(
                    NexusErrorCode::ResourceLimit,
                    "image byte size overflows usize",
                    false,
                )
            })?;
        if pixels.len() != expected {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                format!(
                    "RGBA buffer length mismatch: expected {expected}, got {}",
                    pixels.len()
                ),
                false,
            ));
        }
        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    /// Width in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Raw packed RGBA8 pixels.
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Crop rectangle `(x, y, w, h)` safely into a new image buffer.
    pub fn crop(&self, x: u32, y: u32, w: u32, h: u32, limits: &MediaLimits) -> NexusResult<Self> {
        validate_image_dimensions(w, h, limits)?;
        let x_end = x.checked_add(w).ok_or_else(|| invalid("crop x overflow"))?;
        let y_end = y.checked_add(h).ok_or_else(|| invalid("crop y overflow"))?;
        if x_end > self.width || y_end > self.height {
            return Err(invalid("crop rectangle exceeds image bounds"));
        }
        let mut out = vec![0u8; (w as usize) * (h as usize) * 4];
        let src_stride = (self.width as usize) * 4;
        let dst_stride = (w as usize) * 4;
        let x_off = (x as usize) * 4;
        for row in 0..h as usize {
            let s_start = (y as usize + row) * src_stride + x_off;
            let d_start = row * dst_stride;
            out[d_start..d_start + dst_stride]
                .copy_from_slice(&self.pixels[s_start..s_start + dst_stride]);
        }
        Ok(Self {
            width: w,
            height: h,
            pixels: out,
        })
    }

    /// Rotate image 90 degrees clockwise.
    pub fn rotate_90_cw(&self) -> Self {
        let w = self.width as usize;
        let h = self.height as usize;
        let mut out = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let s = (y * w + x) * 4;
                let nx = h - 1 - y;
                let ny = x;
                let d = (ny * h + nx) * 4;
                out[d..d + 4].copy_from_slice(&self.pixels[s..s + 4]);
            }
        }
        Self {
            width: self.height,
            height: self.width,
            pixels: out,
        }
    }

    /// Flip image horizontally (mirror left ↔ right).
    pub fn flip_horizontal(&self) -> Self {
        let w = self.width as usize;
        let h = self.height as usize;
        let mut out = vec![0u8; w * h * 4];
        for y in 0..h {
            for x in 0..w {
                let s = (y * w + x) * 4;
                let d = (y * w + (w - 1 - x)) * 4;
                out[d..d + 4].copy_from_slice(&self.pixels[s..s + 4]);
            }
        }
        Self {
            width: self.width,
            height: self.height,
            pixels: out,
        }
    }

    /// Adjust RGB brightness by `delta` (saturating to `[0, 255]`), preserving alpha channel.
    pub fn adjust_brightness(&mut self, delta: i16) {
        for px in self.pixels.as_chunks_mut::<4>().0 {
            for ch in &mut px[..3] {
                *ch = (*ch as i16 + delta).clamp(0, 255) as u8;
            }
        }
    }

    /// Permanently overwrite pixels inside `(x, y, w, h)` with `fill_rgba` (true pixel redaction).
    pub fn redact_rect(
        &mut self,
        x: u32,
        y: u32,
        w: u32,
        h: u32,
        fill_rgba: [u8; 4],
    ) -> NexusResult<()> {
        let x_end = x
            .checked_add(w)
            .ok_or_else(|| invalid("redact x overflow"))?;
        let y_end = y
            .checked_add(h)
            .ok_or_else(|| invalid("redact y overflow"))?;
        if x_end > self.width || y_end > self.height {
            return Err(invalid("redaction rectangle exceeds image bounds"));
        }
        let stride = self.width as usize;
        for row in y as usize..y_end as usize {
            for col in x as usize..x_end as usize {
                let idx = (row * stride + col) * 4;
                self.pixels[idx..idx + 4].copy_from_slice(&fill_rgba);
            }
        }
        Ok(())
    }
}

/// Trim interleaved `f32` PCM samples to `[start_ms, end_ms]` honoring duration caps.
pub fn trim_pcm_f32(
    samples: &[f32],
    sample_rate_hz: u32,
    channels: usize,
    start_ms: u64,
    end_ms: u64,
    limits: &MediaLimits,
) -> NexusResult<Vec<f32>> {
    if sample_rate_hz == 0 || channels == 0 || !samples.len().is_multiple_of(channels) {
        return Err(invalid(
            "invalid PCM sample rate, channel count, or alignment",
        ));
    }
    let total_frames = samples.len() / channels;
    let total_ms = (total_frames as u64)
        .saturating_mul(1_000)
        .checked_div(sample_rate_hz as u64)
        .unwrap_or(0);
    validate_duration_ms(total_ms, limits.max_audio_duration_ms, "audio")?;
    if end_ms < start_ms || end_ms > total_ms {
        return Err(invalid("audio trim interval out of bounds"));
    }
    let start_frame = ((start_ms as u128 * sample_rate_hz as u128) / 1_000) as usize;
    let end_frame = ((end_ms as u128 * sample_rate_hz as u128) / 1_000) as usize;
    let s = (start_frame * channels).min(samples.len());
    let e = (end_frame * channels).min(samples.len());
    Ok(samples[s..e].to_vec())
}

/// Apply linear fade-in and fade-out ramps in place on interleaved PCM samples (NaN-safe).
pub fn fade_in_out_pcm_f32(
    samples: &mut [f32],
    channels: usize,
    fade_in_frames: usize,
    fade_out_frames: usize,
) -> NexusResult<()> {
    if channels == 0 || !samples.len().is_multiple_of(channels) {
        return Err(invalid("invalid PCM channel alignment"));
    }
    let frames = samples.len() / channels;
    if frames == 0 {
        return Ok(());
    }
    for f in 0..fade_in_frames.min(frames) {
        let gain = f as f32 / fade_in_frames.max(1) as f32;
        for ch in 0..channels {
            let s = &mut samples[f * channels + ch];
            *s = if s.is_finite() { *s * gain } else { 0.0 };
        }
    }
    let out_len = fade_out_frames.min(frames);
    for i in 0..out_len {
        let f = frames - 1 - i;
        let gain = i as f32 / fade_out_frames.max(1) as f32;
        for ch in 0..channels {
            let s = &mut samples[f * channels + ch];
            *s = if s.is_finite() { *s * gain } else { 0.0 };
        }
    }
    Ok(())
}

/// Peak-normalize interleaved PCM samples to `target_peak` in `(0.0, 1.0]` (NaN/Inf-safe).
pub fn normalize_peak_pcm_f32(samples: &mut [f32], target_peak: f32) -> NexusResult<()> {
    if !target_peak.is_finite() || target_peak <= 0.0 || target_peak > 1.0 {
        return Err(invalid("target_peak must be finite and in (0.0, 1.0]"));
    }
    let mut max_abs = 0.0f32;
    for &s in samples.iter() {
        if s.is_finite() {
            max_abs = max_abs.max(s.abs());
        }
    }
    if max_abs <= 1.0e-9 {
        return Ok(());
    }
    let gain = target_peak / max_abs;
    for s in samples.iter_mut() {
        *s = if s.is_finite() { *s * gain } else { 0.0 };
    }
    Ok(())
}

/// Non-destructive video edit operations queued for an export backend.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VideoEditOp {
    /// Trim clip to `[start_ms, end_ms]`.
    Trim {
        /// Inclusive start timestamp in milliseconds.
        start_ms: u64,
        /// Exclusive end timestamp in milliseconds.
        end_ms: u64,
    },
    /// Extract primary audio stream.
    ExtractAudio,
    /// Lossless container remux (preferred over re-encoding).
    Remux,
    /// Attach sidecar subtitles without burning into video pixels.
    AttachSubtitles {
        /// Sidecar track language tag (e.g. `en`).
        language: String,
    },
}

/// Validate a video edit plan against duration caps and `NFR-LIC-01` codec bans.
pub fn validate_video_edit_plan(
    duration_ms: u64,
    ops: &[VideoEditOp],
    target_codec: &str,
    limits: &MediaLimits,
) -> NexusResult<()> {
    validate_duration_ms(duration_ms, limits.max_video_duration_ms, "video")?;
    let codec_norm = target_codec.trim().to_ascii_lowercase();
    if codec_norm.is_empty() {
        return Err(invalid("target codec must not be empty"));
    }
    if BANNED_CODECS
        .iter()
        .any(|&banned| codec_norm.contains(banned))
    {
        return Err(NexusError::new(
            NexusErrorCode::PermissionDenied,
            format!("codec '{target_codec}' is prohibited by NFR-LIC-01 without explicit override"),
            false,
        ));
    }
    for op in ops {
        if let VideoEditOp::Trim { start_ms, end_ms } = *op
            && (end_ms <= start_ms || end_ms > duration_ms)
        {
            return Err(invalid("video trim interval out of bounds"));
        }
    }
    Ok(())
}

/// Provider-neutral trait for optional OS-native or LGPL media export backends (`ENV-05`).
pub trait MediaExporter: Send + Sync {
    /// Export `input` to `output` according to a validated edit plan and codec.
    fn export_video(
        &self,
        input: &Path,
        output: &Path,
        ops: &[VideoEditOp],
        target_codec: &str,
        cancel: &CancelToken,
    ) -> NexusResult<()>;
}

/// Honest fallback exporter when no OS-native or LGPL encoder is installed (`ENV-05`).
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableMediaExporter;

impl MediaExporter for UnavailableMediaExporter {
    fn export_video(
        &self,
        _input: &Path,
        _output: &Path,
        _ops: &[VideoEditOp],
        _target_codec: &str,
        cancel: &CancelToken,
    ) -> NexusResult<()> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "media export cancelled",
                false,
            ));
        }
        Err(NexusError::new(
            NexusErrorCode::ModelUnavailable,
            "media export encoder unavailable (provision OS-native or LGPL FFmpeg without GPL/nonfree codecs)",
            false,
        ))
    }
}

fn invalid(msg: impl Into<String>) -> NexusError {
    NexusError::new(NexusErrorCode::InvalidArgument, msg, false)
}
