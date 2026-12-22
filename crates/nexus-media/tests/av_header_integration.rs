//! Tests for pure-safe audio/video header inspection & `EC-08` duration caps (`S4-P4.2-02`).

use nexus_kernel::NexusErrorCode;
use nexus_media::{MediaLimits, parse_av_header};

#[test]
fn parses_wav_flac_ogg_mp3_and_mp4_mov_headers_safely() {
    let lim = MediaLimits::default();

    // WAV: 44100 Hz, 2 ch, 16-bit (byte_rate = 176400), data = 352800 bytes -> 2000 ms
    let mut wav = vec![0u8; 44];
    wav[0..4].copy_from_slice(b"RIFF");
    wav[8..12].copy_from_slice(b"WAVE");
    wav[12..16].copy_from_slice(b"fmt ");
    wav[16..20].copy_from_slice(&16u32.to_le_bytes());
    wav[20..22].copy_from_slice(&1u16.to_le_bytes()); // PCM
    wav[22..24].copy_from_slice(&2u16.to_le_bytes()); // channels
    wav[24..28].copy_from_slice(&44_100u32.to_le_bytes());
    wav[28..32].copy_from_slice(&176_400u32.to_le_bytes());
    wav[36..40].copy_from_slice(b"data");
    wav[40..44].copy_from_slice(&352_800u32.to_le_bytes());
    let w = parse_av_header(&wav, wav.len() as u64, &lim).expect("wav");
    assert_eq!(w.format, "wav");
    assert_eq!(w.media_kind, "audio");
    assert_eq!(w.sample_rate_hz, Some(44_100));
    assert_eq!(w.channels, Some(2));
    assert_eq!(w.duration_ms, Some(2_000));
    assert!(w.safe_for_decode);

    // FLAC STREAMINFO: 48000 Hz, 2 ch, total_samples = 96000 -> 2000 ms
    let mut flac = vec![0u8; 42];
    flac[0..4].copy_from_slice(b"fLaC");
    flac[4] = 0x80; // last metadata block + type 0 (STREAMINFO)
    flac[7] = 34; // block len = 34
    let base = 8 + 10;
    let sr = 48_000u32;
    flac[base] = ((sr >> 12) & 0xFF) as u8;
    flac[base + 1] = ((sr >> 4) & 0xFF) as u8;
    flac[base + 2] = (((sr & 0x0F) << 4) as u8) | (1 << 1); // 2 channels -> (2-1)=1
    flac[base + 4..base + 8].copy_from_slice(&96_000u32.to_be_bytes());
    let f = parse_av_header(&flac, flac.len() as u64, &lim).expect("flac");
    assert_eq!(f.format, "flac");
    assert_eq!(f.sample_rate_hz, Some(48_000));
    assert_eq!(f.channels, Some(2));
    assert_eq!(f.duration_ms, Some(2_000));

    // OGG & MP3
    let mut ogg = vec![0u8; 28];
    ogg[0..4].copy_from_slice(b"OggS");
    assert_eq!(parse_av_header(&ogg, 28, &lim).expect("ogg").format, "ogg");

    let mut mp3 = vec![0u8; 16];
    mp3[0..3].copy_from_slice(b"ID3");
    assert_eq!(parse_av_header(&mp3, 16, &lim).expect("mp3").format, "mp3");

    // MP4 ftyp + moov/mvhd v0 (timescale=1000, duration=5000 -> 5000ms)
    let mut mp4 = Vec::new();
    mp4.extend_from_slice(&16u32.to_be_bytes());
    mp4.extend_from_slice(b"ftypisom");
    mp4.extend_from_slice(&[0u8; 4]);
    let mut mvhd = vec![0u8; 28];
    mvhd[0..4].copy_from_slice(&28u32.to_be_bytes());
    mvhd[4..8].copy_from_slice(b"mvhd");
    mvhd[20..24].copy_from_slice(&1_000u32.to_be_bytes()); // timescale
    mvhd[24..28].copy_from_slice(&5_000u32.to_be_bytes()); // duration
    mp4.extend_from_slice(&((8 + mvhd.len()) as u32).to_be_bytes());
    mp4.extend_from_slice(b"moov");
    mp4.extend_from_slice(&mvhd);
    let m = parse_av_header(&mp4, mp4.len() as u64, &lim).expect("mp4");
    assert_eq!(
        (
            m.format.as_str(),
            m.media_kind.as_str(),
            m.duration_ms,
            m.safe_for_decode
        ),
        ("mp4", "video", Some(5_000), true)
    );

    // Duration bomb flagged unsafe
    let tight = MediaLimits {
        max_video_duration_ms: 1_000,
        ..MediaLimits::default()
    };
    let bomb = parse_av_header(&mp4, mp4.len() as u64, &tight).expect("bomb");
    assert!(!bomb.safe_for_decode);
    assert!(bomb.note.is_some());

    // Malformed rejected cleanly
    assert_eq!(
        parse_av_header(b"junk", 4, &lim).unwrap_err().code,
        NexusErrorCode::CorruptData
    );
}
