//! Integration tests for `nexus-editor` media editing ops & `NFR-LIC-01` codec guards.

use nexus_editor::{
    MediaExporter, RgbaImage, UnavailableMediaExporter, VideoEditOp, fade_in_out_pcm_f32,
    normalize_peak_pcm_f32, trim_pcm_f32, validate_video_edit_plan,
};
use nexus_kernel::{CancelToken, NexusErrorCode};
use nexus_media::MediaLimits;
use std::path::Path;

#[test]
fn image_crop_rotate_flip_brightness_and_true_pixel_redaction() {
    let lim = MediaLimits::default();
    // 2x2 RGBA image: [R, G; B, W]
    let pixels = vec![
        255, 0, 0, 255, // (0,0) red
        0, 255, 0, 255, // (1,0) green
        0, 0, 255, 255, // (0,1) blue
        200, 200, 200, 128, // (1,1) gray w/ alpha 128
    ];
    let mut img = RgbaImage::new(2, 2, pixels, &lim).expect("img");

    // Flip horizontally -> [G, R; W, B]
    let flipped = img.flip_horizontal();
    assert_eq!(&flipped.pixels()[0..4], &[0, 255, 0, 255]);
    assert_eq!(&flipped.pixels()[4..8], &[255, 0, 0, 255]);

    // Rotate 90 CW -> [B, R; W, G]
    let rot = img.rotate_90_cw();
    assert_eq!(rot.width(), 2);
    assert_eq!(rot.height(), 2);
    assert_eq!(&rot.pixels()[0..4], &[0, 0, 255, 255]);
    assert_eq!(&rot.pixels()[4..8], &[255, 0, 0, 255]);

    // Crop bottom-right pixel.
    let cropped = img.crop(1, 1, 1, 1, &lim).expect("crop");
    assert_eq!(cropped.pixels(), &[200, 200, 200, 128]);
    assert_eq!(
        img.crop(1, 1, 2, 1, &lim).expect_err("oob").code,
        NexusErrorCode::InvalidArgument
    );

    // Brightness preserves alpha and saturates cleanly.
    img.adjust_brightness(100);
    assert_eq!(&img.pixels()[12..16], &[255, 255, 255, 128]);

    // True pixel redaction permanently overwrites underlying bytes.
    img.redact_rect(0, 0, 1, 1, [0, 0, 0, 255]).expect("redact");
    assert_eq!(&img.pixels()[0..4], &[0, 0, 0, 255]);

    // Pixel-flood guard enforced.
    assert_eq!(
        RgbaImage::new(20_000, 20_000, vec![], &lim)
            .expect_err("flood")
            .code,
        NexusErrorCode::ResourceLimit
    );
}

#[test]
fn audio_trim_fade_and_peak_normalize_are_nan_safe() {
    let lim = MediaLimits::default();
    // 10 frames mono at 10 Hz -> 1000 ms.
    let mut pcm = vec![0.2, 0.4, f32::NAN, 0.5, -0.5, 0.25, 0.1, 0.3, 0.2, 0.4];
    let trimmed = trim_pcm_f32(&pcm, 10, 1, 200, 600, &lim).expect("trim");
    assert_eq!(trimmed.len(), 4);

    assert_eq!(
        trim_pcm_f32(&pcm, 10, 1, 600, 200, &lim)
            .expect_err("inverted")
            .code,
        NexusErrorCode::InvalidArgument
    );

    fade_in_out_pcm_f32(&mut pcm, 1, 2, 2).expect("fade");
    assert_eq!(pcm[0], 0.0);
    assert_eq!(pcm[9], 0.0);

    normalize_peak_pcm_f32(&mut pcm, 1.0).expect("norm");
    assert!(pcm.iter().all(|s| s.is_finite()));
    let max_abs = pcm.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    assert!((max_abs - 1.0).abs() < 1e-5);
}

#[test]
fn video_edit_plan_blocks_gpl_nonfree_codecs_and_exporter_is_honest() {
    let lim = MediaLimits::default();
    let ops = vec![
        VideoEditOp::Trim {
            start_ms: 1_000,
            end_ms: 5_000,
        },
        VideoEditOp::AttachSubtitles {
            language: "en".into(),
        },
    ];

    // Safe open / stream-copy codecs pass.
    for safe in ["stream_copy", "av1", "vp9", "opus", "flac"] {
        assert!(validate_video_edit_plan(10_000, &ops, safe, &lim).is_ok());
    }

    // Banned GPL/nonfree codecs rejected with PermissionDenied (NFR-LIC-01).
    for banned in ["libx264", "LIBX265", "libfdk_aac"] {
        assert_eq!(
            validate_video_edit_plan(10_000, &ops, banned, &lim)
                .expect_err("banned expected")
                .code,
            NexusErrorCode::PermissionDenied
        );
    }

    // Out-of-bounds trim rejected.
    assert_eq!(
        validate_video_edit_plan(3_000, &ops, "av1", &lim)
            .expect_err("trim oob")
            .code,
        NexusErrorCode::InvalidArgument
    );

    // Honest unavailable exporter returns ModelUnavailable.
    let exp = UnavailableMediaExporter;
    assert_eq!(
        exp.export_video(
            Path::new("in.mp4"),
            Path::new("out.webm"),
            &ops,
            "vp9",
            &CancelToken::new()
        )
        .expect_err("unavailable")
        .code,
        NexusErrorCode::ModelUnavailable
    );
}
