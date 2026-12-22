//! Non-destructive PCM16 WAV round-trip & `NFR-LIC-01` codec gate tests (`S6-P6.3-01`).

use nexus_editor::{
    BANNED_CODECS, VideoEditOp, WavEditRecipe, apply_wav_recipe, encode_wav_pcm16, parse_wav_pcm16,
    validate_video_edit_plan,
};
use nexus_kernel::NexusErrorCode;
use nexus_media::MediaLimits;

#[test]
fn wav_pcm16_trim_fade_normalize_round_trip_preserves_source() {
    let limits = MediaLimits::default();
    // 1000 mono frames @ 1000 Hz = 1000 ms, peak 0.25
    let source_samples: Vec<f32> = (0..1000)
        .map(|i| if i % 2 == 0 { 0.25 } else { -0.25 })
        .collect();
    let orig_bytes = encode_wav_pcm16(1000, 1, &source_samples).expect("encode");
    let parsed = parse_wav_pcm16(&orig_bytes, &limits).expect("parse");
    assert_eq!(parsed.sample_rate_hz, 1000);
    assert_eq!(parsed.channels, 1);
    assert_eq!(parsed.samples.len(), 1000);

    let recipe = WavEditRecipe {
        trim_ms: Some((100, 600)),
        fade_in_frames: 20,
        fade_out_frames: 20,
        normalize_peak: Some(0.8),
    };
    let exported = apply_wav_recipe(&parsed, &recipe, &limits).expect("apply recipe");
    let out = parse_wav_pcm16(&exported, &limits).expect("re-parse exported");
    assert_eq!(out.samples.len(), 500);
    // Fade-in starts at 0.0, peak inside middle region approaches ~0.8
    assert!(out.samples[0].abs() < 0.01);
    let max_peak = out.samples.iter().map(|s| s.abs()).fold(0.0f32, f32::max);
    assert!((max_peak - 0.8).abs() < 0.02, "max_peak={max_peak}");
    // Original buffer untouched
    assert_eq!(parsed.samples.len(), 1000);
}

#[test]
fn wav_rejects_corrupt_and_non_pcm_headers_honestly() {
    let limits = MediaLimits::default();
    assert_eq!(
        parse_wav_pcm16(b"NOT_A_WAV", &limits)
            .expect_err("bad header")
            .code,
        NexusErrorCode::CorruptData
    );

    // IEEE float WAV (audio_format = 3, bits = 32) honestly returns ModelUnavailable
    let mut float_wav = encode_wav_pcm16(48000, 2, &[0.0, 0.0]).expect("base");
    float_wav[20..22].copy_from_slice(&3u16.to_le_bytes()); // IEEE float
    float_wav[34..36].copy_from_slice(&32u16.to_le_bytes()); // 32-bit
    assert_eq!(
        parse_wav_pcm16(&float_wav, &limits)
            .expect_err("non-pcm16")
            .code,
        NexusErrorCode::ModelUnavailable
    );
}

#[test]
fn video_edit_plan_enforces_nfr_lic_01_banned_codecs() {
    let limits = MediaLimits::default();
    let ops = [VideoEditOp::Trim {
        start_ms: 0,
        end_ms: 5_000,
    }];
    for banned in BANNED_CODECS {
        assert_eq!(
            validate_video_edit_plan(10_000, &ops, banned, &limits)
                .expect_err("banned codec")
                .code,
            NexusErrorCode::PermissionDenied
        );
    }
    for allowed in ["vp9", "av1", "opus", "copy"] {
        assert!(validate_video_edit_plan(10_000, &ops, allowed, &limits).is_ok());
    }
}
