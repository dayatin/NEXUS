//! NEXUS Layer 3 module `media` — safety caps, dHash, waveforms, scenes & STT/decoder traits.

pub mod algorithms;
pub mod av_header;
pub mod cleanup_heuristics;
pub mod color_tags;
pub mod exif;
pub mod guards;
pub mod image_header;
pub mod intelligence;
pub mod providers;
pub mod thumbs;

pub use algorithms::{
    MAX_BMP_DHASH_BYTES, compute_bmp_dhash_file, compute_dhash_9x8, compute_waveform_peaks,
    detect_scene_boundaries, hamming_distance,
};
pub use av_header::{AvHeaderInfo, MAX_AV_HEADER_BYTES, inspect_av_file_header, parse_av_header};
pub use cleanup_heuristics::{
    DEFAULT_BLUR_VARIANCE_THRESHOLD, compute_laplacian_variance_luma, is_likely_blurry,
    is_likely_screenshot,
};
pub use color_tags::{
    MAX_BMP_COLOR_BYTES, classify_rgb_color, extract_bmp_dominant_colors_file,
    extract_dominant_color_labels_rgb,
};
pub use exif::{
    ExifMetadata, MAX_EXIF_READ_BYTES, extract_exif_from_file, parse_exif_datetime_ms,
    parse_exif_from_container,
};
pub use guards::{MediaLimits, validate_duration_ms, validate_image_dimensions};
pub use image_header::{
    ImageHeaderInfo, MAX_IMAGE_HEADER_BYTES, inspect_image_file_header, parse_image_header,
};
pub use intelligence::{
    CliWhisperTranscriber, DEFAULT_MAX_SIMILARITY_ITEMS, MAX_STT_OUTPUT_BYTES, SceneIndexEntry,
    SimilarImageGroup, build_scene_index, find_similar_images, parse_whisper_srt,
    sanitize_stt_language,
};
pub use providers::{Transcriber, TranscriptSegment, UnavailableMediaBackend, VideoDecoder};
pub use thumbs::{
    DEFAULT_THUMB_MAX_PX, MAX_THUMB_BYTES, MAX_THUMB_PX, MIN_THUMB_PX, ThumbnailDescriptor,
    ThumbnailKind, clamp_thumb_px, plan_or_lookup_thumbnail, resolve_default_thumbs_dir,
    thumbnail_cache_key, thumbnail_cache_path, write_thumbnail_cache_bytes,
};

/// Canonical module name matching `SYSTEM_ARCHITECTURE.md`.
pub const MODULE_NAME: &str = "media";

/// Architectural DAG layer (3 = search/extractors/semantic).
pub const MODULE_LAYER: u8 = 3;

#[cfg(test)]
mod tests {
    use super::*;
    use nexus_domain::CitationLocator;
    use nexus_kernel::{CancelToken, NexusErrorCode};
    use std::path::Path;

    #[test]
    fn module_identity_matches_architecture() {
        assert_eq!(MODULE_NAME, "media");
        assert_eq!(MODULE_LAYER, 3);
    }

    #[test]
    fn media_guards_reject_pixel_flood_zero_and_duration_bombs() {
        let lim = MediaLimits::default();
        assert!(validate_image_dimensions(1920, 1080, &lim).is_ok());
        assert_eq!(
            validate_image_dimensions(0, 100, &lim).unwrap_err().code,
            NexusErrorCode::CorruptData
        );
        assert_eq!(
            validate_image_dimensions(20_000, 20_000, &lim)
                .unwrap_err()
                .code,
            NexusErrorCode::ResourceLimit
        );
        assert_eq!(
            validate_duration_ms(
                lim.max_video_duration_ms + 1,
                lim.max_video_duration_ms,
                "video"
            )
            .unwrap_err()
            .code,
            NexusErrorCode::ResourceLimit
        );
    }

    #[test]
    fn dhash_waveforms_and_scene_boundaries_are_deterministic() {
        let mut grad = [0u8; 72];
        for r in 0..8 {
            for c in 0..9 {
                grad[r * 9 + c] = (255 - c * 25) as u8;
            }
        }
        let h1 = compute_dhash_9x8(&grad).expect("h1");
        assert_eq!(h1, u64::MAX);
        assert_eq!(hamming_distance(h1, h1), 0);

        let peaks = compute_waveform_peaks(&[0.0, f32::NAN, -0.5, 0.25, 1.5, -0.8], 3);
        assert_eq!(peaks, vec![0.0, 0.5, 1.0]);

        let scenes = detect_scene_boundaries(
            &[0, 1_000, 2_000, 3_000, 4_000],
            &[0.1, 0.12, 0.85, 0.82, 0.80],
            0.4,
        )
        .expect("scenes");
        assert_eq!(
            scenes,
            vec![
                CitationLocator::TimestampMs {
                    start_ms: 0,
                    end_ms: 2_000
                },
                CitationLocator::TimestampMs {
                    start_ms: 2_000,
                    end_ms: 4_000
                },
            ]
        );
    }

    #[test]
    fn unavailable_media_backend_reports_model_unavailable_honestly() {
        let b = UnavailableMediaBackend;
        let tok = CancelToken::new();
        assert_eq!(
            b.transcribe(Path::new("a.wav"), None, &tok)
                .unwrap_err()
                .code,
            NexusErrorCode::ModelUnavailable
        );
        assert_eq!(
            b.duration_ms(Path::new("a.mp4")).unwrap_err().code,
            NexusErrorCode::ModelUnavailable
        );
        assert_eq!(
            b.extract_frame(Path::new("a.mp4"), 0, 320, &tok)
                .unwrap_err()
                .code,
            NexusErrorCode::ModelUnavailable
        );
    }

    fn make_test_bmp(width: u32, height: u32, bpp: u16, invert: bool) -> Vec<u8> {
        let bytes_per_px = (bpp / 8) as usize;
        let row_bytes = (width as usize) * bytes_per_px;
        let stride = (row_bytes + 3) & !3;
        let px_len = stride * (height as usize);
        let file_len = 54 + px_len;
        let mut buf = vec![0u8; file_len];
        buf[0..2].copy_from_slice(b"BM");
        buf[2..6].copy_from_slice(&(file_len as u32).to_le_bytes());
        buf[10..14].copy_from_slice(&54u32.to_le_bytes());
        buf[14..18].copy_from_slice(&40u32.to_le_bytes());
        buf[18..22].copy_from_slice(&(width as i32).to_le_bytes());
        buf[22..26].copy_from_slice(&(height as i32).to_le_bytes());
        buf[26..28].copy_from_slice(&1u16.to_le_bytes());
        buf[28..30].copy_from_slice(&bpp.to_le_bytes());
        for y in 0..height as usize {
            for x in 0..width as usize {
                let raw = ((x * 255) / width.max(1) as usize) as u8;
                let v = if invert { 255 - raw } else { raw };
                let idx = 54 + y * stride + x * bytes_per_px;
                buf[idx] = v;
                buf[idx + 1] = v;
                buf[idx + 2] = v;
                if bytes_per_px == 4 {
                    buf[idx + 3] = 255;
                }
            }
        }
        buf
    }

    #[test]
    fn compute_bmp_dhash_file_hashes_24_and_32_bit_and_rejects_floods() {
        let dir = std::env::temp_dir().join(format!(
            "nexus-bmp-dhash-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let b24 = dir.join("grad24.bmp");
        let b32 = dir.join("grad32.bmp");
        let inv = dir.join("inv24.bmp");
        let bad = dir.join("not_bmp.png");
        let flood = dir.join("flood.bmp");
        std::fs::write(&b24, make_test_bmp(18, 16, 24, false)).unwrap();
        std::fs::write(&b32, make_test_bmp(18, 16, 32, false)).unwrap();
        std::fs::write(&inv, make_test_bmp(18, 16, 24, true)).unwrap();
        std::fs::write(&bad, b"\x89PNG\r\n\x1a\n").unwrap();

        let mut flood_hdr = make_test_bmp(1, 1, 24, false);
        flood_hdr[18..22].copy_from_slice(&50_000i32.to_le_bytes());
        flood_hdr[22..26].copy_from_slice(&50_000i32.to_le_bytes());
        std::fs::write(&flood, flood_hdr).unwrap();

        let lim = MediaLimits::default();
        let h24 = compute_bmp_dhash_file(&b24, &lim).unwrap().expect("h24");
        let h32 = compute_bmp_dhash_file(&b32, &lim).unwrap().expect("h32");
        let hinv = compute_bmp_dhash_file(&inv, &lim).unwrap().expect("hinv");
        assert_eq!(h24, h32);
        assert!(hamming_distance(h24, hinv) > 32);
        assert_eq!(compute_bmp_dhash_file(&bad, &lim).unwrap(), None);
        assert_eq!(
            compute_bmp_dhash_file(&flood, &lim).unwrap_err().code,
            NexusErrorCode::ResourceLimit
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
