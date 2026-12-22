//! NEXUS Layer 3 module `media` — safety caps, dHash, waveforms, scenes & STT/decoder traits.

pub mod algorithms;
pub mod av_header;
pub mod guards;
pub mod image_header;
pub mod intelligence;
pub mod providers;

pub use algorithms::{
    compute_dhash_9x8, compute_waveform_peaks, detect_scene_boundaries, hamming_distance,
};
pub use av_header::{AvHeaderInfo, MAX_AV_HEADER_BYTES, inspect_av_file_header, parse_av_header};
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
}
