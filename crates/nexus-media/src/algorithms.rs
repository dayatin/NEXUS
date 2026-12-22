//! Pure-Rust deterministic media intelligence algorithms (dHash, waveforms, scene boundaries).

use nexus_domain::CitationLocator;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

/// Compute a 64-bit perceptual difference hash (`dHash`) from a 9×8 grayscale buffer.
pub fn compute_dhash_9x8(luma_9x8: &[u8]) -> NexusResult<u64> {
    if luma_9x8.len() != 72 {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!(
                "dHash expects 72 grayscale pixels (9x8), got {}",
                luma_9x8.len()
            ),
            false,
        ));
    }
    let mut hash = 0u64;
    let mut bit = 0u32;
    for row in 0..8usize {
        let base = row * 9;
        for col in 0..8usize {
            if luma_9x8[base + col] > luma_9x8[base + col + 1] {
                hash |= 1u64 << bit;
            }
            bit += 1;
        }
    }
    Ok(hash)
}

/// Hamming distance between two 64-bit perceptual hashes (`0` = identical, lower = more similar).
pub fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

/// Downsample mono audio PCM samples into `bins` normalized peak amplitudes in `[0.0, 1.0]`.
///
/// Handles empty inputs and ignores non-finite (`NaN`/`inf`) samples safely.
pub fn compute_waveform_peaks(samples: &[f32], bins: usize) -> Vec<f32> {
    if samples.is_empty() || bins == 0 {
        return Vec::new();
    }
    let count = bins.min(samples.len());
    let mut peaks = Vec::with_capacity(count);
    let len = samples.len();
    for i in 0..count {
        let start = i * len / count;
        let end = ((i + 1) * len / count).max(start + 1).min(len);
        let mut peak = 0.0f32;
        for &s in &samples[start..end] {
            if s.is_finite() {
                let abs = s.abs().min(1.0);
                if abs > peak {
                    peak = abs;
                }
            }
        }
        peaks.push(peak);
    }
    peaks
}

/// Detect video scene segments from per-frame timestamps and mean luma values (`[0.0, 1.0]`).
pub fn detect_scene_boundaries(
    frame_timestamps_ms: &[u64],
    frame_luma_means: &[f32],
    delta_threshold: f32,
) -> NexusResult<Vec<CitationLocator>> {
    if frame_timestamps_ms.len() != frame_luma_means.len() {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "frame timestamp and luma arrays must have equal length",
            false,
        ));
    }
    if frame_timestamps_ms.is_empty() {
        return Ok(Vec::new());
    }
    let thr = delta_threshold.max(0.01);
    let mut scenes = Vec::new();
    let mut scene_start = frame_timestamps_ms[0];

    for i in 1..frame_timestamps_ms.len() {
        let prev = frame_luma_means[i - 1];
        let curr = frame_luma_means[i];
        if prev.is_finite() && curr.is_finite() && (curr - prev).abs() >= thr {
            let end_ms = frame_timestamps_ms[i].max(scene_start);
            scenes.push(CitationLocator::TimestampMs {
                start_ms: scene_start,
                end_ms,
            });
            scene_start = frame_timestamps_ms[i];
        }
    }
    let last_ts = *frame_timestamps_ms.last().unwrap_or(&scene_start);
    scenes.push(CitationLocator::TimestampMs {
        start_ms: scene_start,
        end_ms: last_ts.max(scene_start),
    });
    Ok(scenes)
}
