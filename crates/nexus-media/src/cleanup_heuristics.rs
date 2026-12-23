//! Pure-Rust, zero-dependency blur detection and deterministic screenshot classification
//! (`Subphase 15.1.1`, `unsafe_code = "forbid"`).

/// Default Laplacian-variance threshold below which an 8-bit grayscale frame is likely blurry.
pub const DEFAULT_BLUR_VARIANCE_THRESHOLD: f64 = 100.0;

/// Compute the variance of the 3×3 discrete Laplacian `[0,1,0; 1,-4,1; 0,1,0]` over
/// interior pixels of an 8-bit row-major grayscale buffer.
///
/// Returns `None` when dimensions are smaller than `3×3` or the buffer length mismatches.
pub fn compute_laplacian_variance_luma(luma: &[u8], width: usize, height: usize) -> Option<f64> {
    if width < 3 || height < 3 {
        return None;
    }
    let expected = width.checked_mul(height)?;
    if luma.len() != expected {
        return None;
    }

    let mut count = 0u64;
    let mut mean = 0.0f64;
    let mut m2 = 0.0f64;

    // Welford's online algorithm keeps variance numerically stable on large frames.
    for y in 1..(height - 1) {
        let row = y * width;
        let up = (y - 1) * width;
        let down = (y + 1) * width;
        for x in 1..(width - 1) {
            let center = f64::from(luma[row + x]);
            let lap = f64::from(luma[up + x])
                + f64::from(luma[down + x])
                + f64::from(luma[row + x - 1])
                + f64::from(luma[row + x + 1])
                - 4.0 * center;
            count += 1;
            let delta = lap - mean;
            mean += delta / (count as f64);
            let delta2 = lap - mean;
            m2 += delta * delta2;
        }
    }
    if count == 0 {
        None
    } else {
        Some(m2 / (count as f64))
    }
}

/// Return `true` when `luma` is likely blurry (variance strictly below `threshold`).
pub fn is_likely_blurry(luma: &[u8], width: usize, height: usize, threshold: f64) -> bool {
    compute_laplacian_variance_luma(luma, width, height).is_some_and(|v| v < threshold)
}

/// Deterministic screenshot classifier using real path/filename, extension, EXIF absence,
/// and common display aspect ratios (zero guessed/fabricated labels).
pub fn is_likely_screenshot(
    display_name: &str,
    rel_path: &str,
    ext: &str,
    has_exif_camera: bool,
    width: Option<u32>,
    height: Option<u32>,
) -> bool {
    let ext_lower = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    if !matches!(
        ext_lower.as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "heic"
    ) {
        return false;
    }
    let name_lower = display_name.to_ascii_lowercase();
    let path_lower = rel_path.replace('\\', "/").to_ascii_lowercase();
    const MARKERS: &[&str] = &[
        "screenshot",
        "screen_shot",
        "screencap",
        "screen capture",
        "screen-shot",
    ];
    if MARKERS
        .iter()
        .any(|m| name_lower.contains(m) || path_lower.contains(m))
    {
        return true;
    }
    // PNG without camera EXIF matching typical phone/desktop screen proportions.
    if ext_lower == "png"
        && !has_exif_camera
        && let (Some(w), Some(h)) = (width, height)
    {
        let (short, long) = if w <= h { (w, h) } else { (h, w) };
        if short >= 480 && long >= 800 {
            let ratio = f64::from(long) / f64::from(short);
            const COMMON_RATIOS: &[f64] = &[1.6, 1.778, 2.0, 2.167, 2.222];
            return COMMON_RATIOS.iter().any(|r| (ratio - r).abs() <= 0.04);
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn laplacian_variance_distinguishes_blurry_from_sharp() {
        // Flat image -> variance == 0 (blurry).
        let flat = vec![128u8; 16 * 16];
        let v_flat = compute_laplacian_variance_luma(&flat, 16, 16).expect("flat var");
        assert!(v_flat < 0.001);
        assert!(is_likely_blurry(
            &flat,
            16,
            16,
            DEFAULT_BLUR_VARIANCE_THRESHOLD
        ));

        // High-contrast checkerboard -> huge variance (sharp).
        let mut sharp = vec![0u8; 16 * 16];
        for y in 0..16 {
            for x in 0..16 {
                sharp[y * 16 + x] = if (x + y) % 2 == 0 { 255 } else { 0 };
            }
        }
        let v_sharp = compute_laplacian_variance_luma(&sharp, 16, 16).expect("sharp var");
        assert!(v_sharp > 1000.0);
        assert!(!is_likely_blurry(
            &sharp,
            16,
            16,
            DEFAULT_BLUR_VARIANCE_THRESHOLD
        ));

        // Too-small or mismatched buffer returns None cleanly.
        assert!(compute_laplacian_variance_luma(&[0u8; 4], 2, 2).is_none());
        assert!(compute_laplacian_variance_luma(&[0u8; 5], 4, 4).is_none());
    }

    #[test]
    fn screenshot_classifier_uses_name_path_and_non_exif_png_aspect() {
        assert!(is_likely_screenshot(
            "Screenshot_2026-12-22.png",
            "Screenshots/Screenshot_2026-12-22.png",
            "png",
            false,
            Some(1080),
            Some(2400),
        ));
        assert!(is_likely_screenshot(
            "capture_01.png",
            "Inbox/capture_01.png",
            "png",
            false,
            Some(1920),
            Some(1080),
        ));
        // Real camera JPEG with EXIF is not misclassified as screenshot.
        assert!(!is_likely_screenshot(
            "IMG_20261223_001.jpg",
            "DCIM/Camera/IMG_20261223_001.jpg",
            "jpg",
            true,
            Some(1080),
            Some(1920),
        ));
        // Non-image file is never a screenshot.
        assert!(!is_likely_screenshot(
            "screenshot_notes.pdf",
            "Docs/screenshot_notes.pdf",
            "pdf",
            false,
            None,
            None,
        ));
    }
}
