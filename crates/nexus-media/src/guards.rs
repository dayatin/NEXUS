//! Media decoding safety caps protecting against pixel-flood and duration bombs (`EC-08`).

use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

/// Hard resource caps enforced before allocating image/audio/video buffers.
#[derive(Clone, Debug)]
pub struct MediaLimits {
    /// Maximum allowed width or height in pixels.
    pub max_dimension: u32,
    /// Maximum allowed total pixels (`width * height`).
    pub max_image_pixels: u64,
    /// Maximum allowed audio duration in milliseconds (default 12 hours).
    pub max_audio_duration_ms: u64,
    /// Maximum allowed video duration in milliseconds (default 12 hours).
    pub max_video_duration_ms: u64,
}

impl Default for MediaLimits {
    fn default() -> Self {
        Self {
            max_dimension: 32_768,
            max_image_pixels: 100_000_000,
            max_audio_duration_ms: 12 * 3_600 * 1_000,
            max_video_duration_ms: 12 * 3_600 * 1_000,
        }
    }
}

/// Reject zero, oversized, or pixel-flood image dimensions before decoder allocation.
pub fn validate_image_dimensions(width: u32, height: u32, limits: &MediaLimits) -> NexusResult<()> {
    if width == 0 || height == 0 {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "image dimensions must be non-zero",
            false,
        ));
    }
    if width > limits.max_dimension || height > limits.max_dimension {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!(
                "image dimension {width}x{height} exceeds max_dimension {}",
                limits.max_dimension
            ),
            false,
        ));
    }
    let total = u64::from(width) * u64::from(height);
    if total > limits.max_image_pixels {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!(
                "image pixel count {total} exceeds cap {}",
                limits.max_image_pixels
            ),
            false,
        ));
    }
    Ok(())
}

/// Reject durations exceeding configured audio/video safety limits.
pub fn validate_duration_ms(duration_ms: u64, max_ms: u64, kind: &str) -> NexusResult<()> {
    if duration_ms > max_ms {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!("{kind} duration {duration_ms}ms exceeds limit {max_ms}ms"),
            false,
        ));
    }
    Ok(())
}
