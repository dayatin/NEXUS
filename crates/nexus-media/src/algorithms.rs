//! Pure-Rust deterministic media intelligence algorithms (dHash, waveforms, scene boundaries).

use crate::guards::{MediaLimits, validate_image_dimensions};
use nexus_domain::CitationLocator;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::io::Read;
use std::path::Path;

/// Hard file-read cap for pure-safe BMP `dHash` decoding (16 MiB).
pub const MAX_BMP_DHASH_BYTES: u64 = 16 * 1024 * 1024;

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

/// Safely decode an uncompressed 24-bit or 32-bit `BI_RGB` BMP into a 9×8 BT.601 luma buffer
/// and compute its real 64-bit perceptual `dHash`.
///
/// Returns `Ok(None)` honestly for non-BMP, compressed, or unsupported bit-depth files (never
/// fabricates hashes from raw bytes or filenames). Rejects pixel-flood headers via `limits`.
pub fn compute_bmp_dhash_file(path: &Path, limits: &MediaLimits) -> NexusResult<Option<u64>> {
    let meta = match std::fs::metadata(path) {
        Ok(m) if m.is_file() => m,
        _ => return Ok(None),
    };
    if meta.len() < 54 || meta.len() > MAX_BMP_DHASH_BYTES {
        return Ok(None);
    }
    let mut f = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(_) => return Ok(None),
    };
    let mut header = [0u8; 54];
    if f.read_exact(&mut header).is_err() || &header[0..2] != b"BM" {
        return Ok(None);
    }
    let pixel_offset =
        u32::from_le_bytes([header[10], header[11], header[12], header[13]]) as usize;
    let dib_size = u32::from_le_bytes([header[14], header[15], header[16], header[17]]);
    if dib_size < 40 {
        return Ok(None);
    }
    let width_i32 = i32::from_le_bytes([header[18], header[19], header[20], header[21]]);
    let height_i32 = i32::from_le_bytes([header[22], header[23], header[24], header[25]]);
    let planes = u16::from_le_bytes([header[26], header[27]]);
    let bpp = u16::from_le_bytes([header[28], header[29]]);
    let compression = u32::from_le_bytes([header[30], header[31], header[32], header[33]]);
    if planes != 1 || compression != 0 || (bpp != 24 && bpp != 32) {
        return Ok(None);
    }
    if width_i32 <= 0 || height_i32 == 0 || height_i32 == i32::MIN {
        return Ok(None);
    }
    let width = width_i32 as u32;
    let top_down = height_i32 < 0;
    let height = height_i32.unsigned_abs();
    validate_image_dimensions(width, height, limits)?;

    let bytes_per_pixel = (bpp / 8) as usize;
    let row_bytes = (width as usize)
        .checked_mul(bytes_per_pixel)
        .ok_or_else(|| NexusError::new(NexusErrorCode::ResourceLimit, "BMP row overflow", false))?;
    let row_stride = (row_bytes + 3) & !3;
    let pixel_data_len = row_stride.checked_mul(height as usize).ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::ResourceLimit,
            "BMP pixel size overflow",
            false,
        )
    })?;
    let required_end = pixel_offset.checked_add(pixel_data_len).ok_or_else(|| {
        NexusError::new(NexusErrorCode::ResourceLimit, "BMP offset overflow", false)
    })?;
    if required_end as u64 > meta.len() || required_end as u64 > MAX_BMP_DHASH_BYTES {
        return Ok(None);
    }

    let mut data = Vec::with_capacity(meta.len() as usize);
    data.extend_from_slice(&header);
    if f.take(MAX_BMP_DHASH_BYTES.saturating_sub(54))
        .read_to_end(&mut data)
        .is_err()
        || data.len() < required_end
    {
        return Ok(None);
    }
    let pixels = &data[pixel_offset..required_end];
    let w = width as usize;
    let h = height as usize;

    let mut luma_9x8 = [0u8; 72];
    for gy in 0..8usize {
        let y0 = gy * h / 8;
        let y1 = ((gy + 1) * h / 8).max(y0 + 1).min(h);
        for gx in 0..9usize {
            let x0 = gx * w / 9;
            let x1 = ((gx + 1) * w / 9).max(x0 + 1).min(w);
            let mut sum = 0u64;
            let mut count = 0u64;
            for sy in y0..y1 {
                let row_idx = if top_down { sy } else { h - 1 - sy };
                let row_base = row_idx * row_stride;
                for sx in x0..x1 {
                    let px = row_base + sx * bytes_per_pixel;
                    let b = u64::from(pixels[px]);
                    let g = u64::from(pixels[px + 1]);
                    let r = u64::from(pixels[px + 2]);
                    // BT.601 integer luma approximation: (77*R + 150*G + 29*B) >> 8
                    sum += (77 * r + 150 * g + 29 * b) >> 8;
                    count += 1;
                }
            }
            luma_9x8[gy * 9 + gx] = sum.checked_div(count).unwrap_or(0) as u8;
        }
    }

    compute_dhash_9x8(&luma_9x8).map(Some)
}
