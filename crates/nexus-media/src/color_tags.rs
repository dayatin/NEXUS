//! Pure-Rust deterministic HSV dominant-color extraction from decoded pixel buffers.
//!
//! Honest scope:
//! - Extracts real perceptual color names (`"red"`, `"green"`, `"yellow"`, `"blue"`, etc.)
//!   strictly from decoded pixel values — NEVER from filenames or paths.
//! - Zero external crates, zero network egress, `unsafe_code = "forbid"`.
//! - This is a lightweight color-content signal; it does NOT replace neural vision-language
//!   models (`SigLIP`) for object/scene semantics like `"car"` or `"t-shirt"`.

use crate::guards::{MediaLimits, validate_image_dimensions};
use nexus_kernel::NexusResult;
use std::collections::HashMap;
use std::path::Path;

/// Maximum uncompressed BMP size scanned for dominant color labels (32 MiB).
pub const MAX_BMP_COLOR_BYTES: u64 = 32 * 1024 * 1024;

/// Minimum fraction of sampled pixels required to emit a dominant color label (`8%`).
const MIN_COLOR_FRACTION: f32 = 0.08;

/// Classify a single RGB pixel into a canonical human-searchable color name.
pub fn classify_rgb_color(r: u8, g: u8, b: u8) -> &'static str {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max_c = rf.max(gf).max(bf);
    let min_c = rf.min(gf).min(bf);
    let delta = max_c - min_c;
    let sat = if max_c <= 1e-6 { 0.0 } else { delta / max_c };

    if max_c < 0.16 {
        return "black";
    }
    if sat < 0.15 {
        return if max_c > 0.82 { "white" } else { "gray" };
    }

    let hue_raw = if delta <= 1e-6 {
        0.0
    } else if (max_c - rf).abs() < 1e-6 {
        60.0 * (((gf - bf) / delta).rem_euclid(6.0))
    } else if (max_c - gf).abs() < 1e-6 {
        60.0 * (((bf - rf) / delta) + 2.0)
    } else {
        60.0 * (((rf - gf) / delta) + 4.0)
    };
    let hue = if hue_raw < 0.0 {
        hue_raw + 360.0
    } else {
        hue_raw
    };

    match hue {
        h if !(15.0..345.0).contains(&h) => {
            if max_c < 0.45 && sat < 0.65 {
                "brown"
            } else {
                "red"
            }
        }
        h if h < 42.0 => {
            if max_c < 0.52 {
                "brown"
            } else {
                "orange"
            }
        }
        h if h < 72.0 => {
            if max_c < 0.45 {
                "brown"
            } else {
                "yellow"
            }
        }
        h if h < 165.0 => "green",
        h if h < 255.0 => "blue",
        h if h < 295.0 => "purple",
        _ => "pink",
    }
}

/// Extract up to `max_labels` dominant perceptual color names from a packed RGB8 buffer.
///
/// Samples up to ~4,096 pixels uniformly across the image to keep runtime bounded (`<1 ms`).
pub fn extract_dominant_color_labels_rgb(
    rgb: &[u8],
    width: u32,
    height: u32,
    max_labels: usize,
) -> Vec<String> {
    let expected = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(3);
    if width == 0 || height == 0 || max_labels == 0 || rgb.len() < expected {
        return Vec::new();
    }
    let total_px = (width as usize) * (height as usize);
    let step = (total_px / 4096).max(1);
    let mut counts: HashMap<&'static str, usize> = HashMap::new();
    let mut sampled = 0usize;

    let mut idx = 0usize;
    while idx < total_px {
        let off = idx * 3;
        let label = classify_rgb_color(rgb[off], rgb[off + 1], rgb[off + 2]);
        *counts.entry(label).or_insert(0) += 1;
        sampled += 1;
        idx += step;
    }
    if sampled == 0 {
        return Vec::new();
    }
    let min_count = ((sampled as f32) * MIN_COLOR_FRACTION).ceil() as usize;
    let mut ranked: Vec<(&'static str, usize)> = counts
        .into_iter()
        .filter(|(_, c)| *c >= min_count.max(1))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    ranked
        .into_iter()
        .take(max_labels)
        .map(|(name, _)| name.to_owned())
        .collect()
}

/// Extract real dominant color labels from an uncompressed 24-bit or 32-bit `BI_RGB` BMP file.
///
/// Returns `Ok(Vec::new())` honestly for non-BMP or compressed formats. Enforces `limits`.
pub fn extract_bmp_dominant_colors_file(
    path: &Path,
    limits: &MediaLimits,
    max_labels: usize,
) -> NexusResult<Vec<String>> {
    let meta = match std::fs::metadata(path) {
        Ok(m) if m.is_file() => m,
        _ => return Ok(Vec::new()),
    };
    if meta.len() < 54 || meta.len() > MAX_BMP_COLOR_BYTES {
        return Ok(Vec::new());
    }
    let bytes = std::fs::read(path).unwrap_or_default();
    if bytes.len() < 54 || &bytes[0..2] != b"BM" {
        return Ok(Vec::new());
    }
    let data_offset = u32::from_le_bytes([bytes[10], bytes[11], bytes[12], bytes[13]]) as usize;
    let dib_size = u32::from_le_bytes([bytes[14], bytes[15], bytes[16], bytes[17]]);
    if dib_size < 40 {
        return Ok(Vec::new());
    }
    let width_i = i32::from_le_bytes([bytes[18], bytes[19], bytes[20], bytes[21]]);
    let height_i = i32::from_le_bytes([bytes[22], bytes[23], bytes[24], bytes[25]]);
    let planes = u16::from_le_bytes([bytes[26], bytes[27]]);
    let bpp = u16::from_le_bytes([bytes[28], bytes[29]]);
    let compression = u32::from_le_bytes([bytes[30], bytes[31], bytes[32], bytes[33]]);
    if planes != 1 || compression != 0 || !matches!(bpp, 24 | 32) || width_i <= 0 || height_i == 0 {
        return Ok(Vec::new());
    }
    let width = width_i as u32;
    let height = height_i.unsigned_abs();
    if validate_image_dimensions(width, height, limits).is_err() {
        return Ok(Vec::new());
    }

    let bytes_per_px = (bpp as usize) / 8;
    let row_stride = ((width as usize) * bytes_per_px).div_ceil(4) * 4;
    let required = data_offset.saturating_add(row_stride.saturating_mul(height as usize));
    if bytes.len() < required {
        return Ok(Vec::new());
    }

    let step_x = (width / 64).max(1) as usize;
    let step_y = (height / 64).max(1) as usize;
    let mut rgb = Vec::new();
    let mut out_w = 0u32;
    let mut out_h = 0u32;

    let mut y = 0usize;
    while y < height as usize {
        let row_start = data_offset + y * row_stride;
        let mut x = 0usize;
        let mut row_w = 0u32;
        while x < width as usize {
            let p = row_start + x * bytes_per_px;
            rgb.push(bytes[p + 2]); // R
            rgb.push(bytes[p + 1]); // G
            rgb.push(bytes[p]); // B
            row_w += 1;
            x += step_x;
        }
        if out_h == 0 {
            out_w = row_w;
        }
        out_h += 1;
        y += step_y;
    }

    Ok(extract_dominant_color_labels_rgb(
        &rgb, out_w, out_h, max_labels,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_primary_and_neutral_rgb_colors_accurately() {
        assert_eq!(classify_rgb_color(220, 20, 20), "red");
        assert_eq!(classify_rgb_color(30, 190, 40), "green");
        assert_eq!(classify_rgb_color(240, 225, 30), "yellow");
        assert_eq!(classify_rgb_color(25, 80, 225), "blue");
        assert_eq!(classify_rgb_color(240, 130, 20), "orange");
        assert_eq!(classify_rgb_color(10, 10, 10), "black");
        assert_eq!(classify_rgb_color(245, 245, 245), "white");
        assert_eq!(classify_rgb_color(128, 128, 128), "gray");
    }

    #[test]
    fn extracts_dominant_colors_from_rgb_buffer_with_threshold() {
        // 80% yellow, 20% green -> ["yellow", "green"]
        let mut rgb = Vec::with_capacity(100 * 3);
        for _ in 0..80 {
            rgb.extend_from_slice(&[240, 230, 20]);
        }
        for _ in 0..20 {
            rgb.extend_from_slice(&[25, 180, 40]);
        }
        let labels = extract_dominant_color_labels_rgb(&rgb, 10, 10, 3);
        assert_eq!(labels, vec!["yellow", "green"]);
    }
}
