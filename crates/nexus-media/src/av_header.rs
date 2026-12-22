//! Pure-safe audio/video container header inspector (`S4-P4.2-02`, zero GPL codecs, zero deps).
//!
//! Supports `WAV` (`RIFF/WAVE`), `FLAC` (`fLaC` `STREAMINFO`), `OGG` (`OggS`), `MP3` (`ID3` / sync frame),
//! and `MP4`/`MOV` (`ftyp` + `mvhd` duration). Enforces `MediaLimits` duration caps (`EC-08`).

use crate::guards::{MediaLimits, validate_duration_ms};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Bounded header read cap for audio/video containers (256 KiB).
pub const MAX_AV_HEADER_BYTES: usize = 256 * 1024;

/// Parsed audio/video container header summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvHeaderInfo {
    /// Canonical lowercase format (`wav`, `flac`, `ogg`, `mp3`, `mp4`, `mov`).
    pub format: String,
    /// Media kind (`audio` or `video`).
    pub media_kind: String,
    /// Estimated/parsed duration in milliseconds if available from header.
    pub duration_ms: Option<u64>,
    /// Sample rate in Hz (audio formats).
    pub sample_rate_hz: Option<u32>,
    /// Channel count (audio formats).
    pub channels: Option<u16>,
    /// True if duration passed [`validate_duration_ms`] (`EC-08`).
    pub safe_for_decode: bool,
    /// Optional non-fatal safety or capability note.
    pub note: Option<String>,
}

/// Inspect raw audio/video header bytes safely without decoding frames or invoking external codecs.
pub fn parse_av_header(
    bytes: &[u8],
    file_len: u64,
    limits: &MediaLimits,
) -> NexusResult<AvHeaderInfo> {
    let info = if let Some(w) = parse_wav(bytes, file_len) {
        w
    } else if let Some(f) = parse_flac(bytes) {
        f
    } else if let Some(o) = parse_ogg(bytes) {
        o
    } else if let Some(m) = parse_mp4_mov(bytes) {
        m
    } else if let Some(mp3) = parse_mp3(bytes) {
        mp3
    } else {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "unrecognized or truncated audio/video container header",
            false,
        ));
    };

    let (safe_for_decode, warning) = if let Some(dur) = info.duration_ms {
        let cap = if info.media_kind == "video" {
            limits.max_video_duration_ms
        } else {
            limits.max_audio_duration_ms
        };
        match validate_duration_ms(dur, cap, &info.media_kind) {
            Ok(()) => (true, info.note),
            Err(e) => (false, Some(e.message)),
        }
    } else {
        (true, info.note)
    };

    Ok(AvHeaderInfo {
        note: warning,
        safe_for_decode,
        ..info
    })
}

/// Read up to [`MAX_AV_HEADER_BYTES`] from `path` safely and inspect the header.
pub fn inspect_av_file_header(path: &Path, limits: &MediaLimits) -> NexusResult<AvHeaderInfo> {
    let file = File::open(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else {
            NexusErrorCode::NotFound
        };
        NexusError::new(code, format!("cannot open media file: {e}"), false)
    })?;
    let file_len = file
        .metadata()
        .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?
        .len();
    let mut buf = Vec::with_capacity(MAX_AV_HEADER_BYTES.min(64 * 1024));
    file.take(MAX_AV_HEADER_BYTES as u64)
        .read_to_end(&mut buf)
        .map_err(|e| {
            NexusError::new(NexusErrorCode::Internal, format!("read failed: {e}"), false)
        })?;
    parse_av_header(&buf, file_len, limits)
}

fn parse_wav(b: &[u8], _file_len: u64) -> Option<AvHeaderInfo> {
    if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let mut i = 12usize;
    let mut channels: Option<u16> = None;
    let mut sample_rate_hz: Option<u32> = None;
    let mut byte_rate: Option<u32> = None;
    let mut data_bytes: Option<u32> = None;

    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let size = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
        let payload = i + 8;
        if id == b"fmt " && size >= 16 && payload + 16 <= b.len() {
            channels = Some(u16::from_le_bytes([b[payload + 2], b[payload + 3]]));
            sample_rate_hz = Some(u32::from_le_bytes([
                b[payload + 4],
                b[payload + 5],
                b[payload + 6],
                b[payload + 7],
            ]));
            byte_rate = Some(u32::from_le_bytes([
                b[payload + 8],
                b[payload + 9],
                b[payload + 10],
                b[payload + 11],
            ]));
        } else if id == b"data" {
            data_bytes = Some(size as u32);
            break;
        }
        let step = 8usize.saturating_add(size).saturating_add(size & 1);
        if step == 0 || i.saturating_add(step) <= i {
            break;
        }
        i += step;
    }

    let duration_ms = match (data_bytes, byte_rate) {
        (Some(d), Some(br)) if br > 0 => Some((u64::from(d) * 1_000) / u64::from(br)),
        _ => None,
    };

    Some(AvHeaderInfo {
        format: "wav".to_owned(),
        media_kind: "audio".to_owned(),
        duration_ms,
        sample_rate_hz,
        channels,
        safe_for_decode: true,
        note: Some(
            "Header inspection only; waveform/STT require native media pack (Stage 4 P4.3)."
                .to_owned(),
        ),
    })
}

fn parse_flac(b: &[u8]) -> Option<AvHeaderInfo> {
    if b.len() < 42 || &b[0..4] != b"fLaC" {
        return None;
    }
    let block_type = b[4] & 0x7F;
    let block_len = ((usize::from(b[5])) << 16) | ((usize::from(b[6])) << 8) | usize::from(b[7]);
    if block_type != 0 || block_len < 34 {
        return None;
    }
    // STREAMINFO bytes 10..18 hold sample_rate (20 bits), channels-1 (3 bits), bps-1 (5 bits), total_samples (36 bits).
    let base = 8 + 10;
    let sample_rate_hz =
        (u32::from(b[base]) << 12) | (u32::from(b[base + 1]) << 4) | (u32::from(b[base + 2]) >> 4);
    let channels = u16::from(((b[base + 2] >> 1) & 0x07) + 1);
    let total_samples = (u64::from(b[base + 3] & 0x0F) << 32)
        | (u64::from(b[base + 4]) << 24)
        | (u64::from(b[base + 5]) << 16)
        | (u64::from(b[base + 6]) << 8)
        | u64::from(b[base + 7]);
    let duration_ms = if sample_rate_hz > 0 && total_samples > 0 {
        Some((total_samples * 1_000) / u64::from(sample_rate_hz))
    } else {
        None
    };

    Some(AvHeaderInfo {
        format: "flac".to_owned(),
        media_kind: "audio".to_owned(),
        duration_ms,
        sample_rate_hz: Some(sample_rate_hz),
        channels: Some(channels),
        safe_for_decode: true,
        note: Some("Header inspection only; full audio decode/STT await Stage 4 P4.3.".to_owned()),
    })
}

fn parse_ogg(b: &[u8]) -> Option<AvHeaderInfo> {
    if b.len() < 28 || &b[0..4] != b"OggS" {
        return None;
    }
    Some(AvHeaderInfo {
        format: "ogg".to_owned(),
        media_kind: "audio".to_owned(),
        duration_ms: None,
        sample_rate_hz: None,
        channels: None,
        safe_for_decode: true,
        note: Some("OGG container detected; duration requires scanning trailing page or native decoder (P4.3).".to_owned()),
    })
}

fn parse_mp3(b: &[u8]) -> Option<AvHeaderInfo> {
    if b.len() >= 10 && &b[0..3] == b"ID3" {
        return Some(AvHeaderInfo {
            format: "mp3".to_owned(),
            media_kind: "audio".to_owned(),
            duration_ms: None,
            sample_rate_hz: None,
            channels: None,
            safe_for_decode: true,
            note: Some(
                "MP3 (ID3 tag) detected; duration/STT await native decoder (P4.3).".to_owned(),
            ),
        });
    }
    if b.len() >= 4 && b[0] == 0xFF && (b[1] & 0xE0) == 0xE0 {
        return Some(AvHeaderInfo {
            format: "mp3".to_owned(),
            media_kind: "audio".to_owned(),
            duration_ms: None,
            sample_rate_hz: None,
            channels: None,
            safe_for_decode: true,
            note: Some(
                "MP3 frame sync detected; duration/STT await native decoder (P4.3).".to_owned(),
            ),
        });
    }
    None
}

fn parse_mp4_mov(b: &[u8]) -> Option<AvHeaderInfo> {
    if b.len() < 12 || &b[4..8] != b"ftyp" {
        return None;
    }
    let format = if &b[8..12] == b"qt  " { "mov" } else { "mp4" };
    let duration_ms = find_mvhd_duration_ms(b);
    Some(AvHeaderInfo {
        format: format.to_owned(),
        media_kind: "video".to_owned(),
        duration_ms,
        sample_rate_hz: None,
        channels: None,
        safe_for_decode: true,
        note: Some("Container header only; video frame extraction & scenes require SPDX-clean decoder (P4.3).".to_owned()),
    })
}

/// Bounded recursive scan of top-level / `moov` ISO-BMFF boxes to locate `mvhd`.
fn find_mvhd_duration_ms(b: &[u8]) -> Option<u64> {
    let mut i = 0usize;
    while i + 8 <= b.len() {
        let size = u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as usize;
        let box_type = &b[i + 4..i + 8];
        if size < 8 || i + size > b.len() {
            // Still descend into truncated `moov` if it starts inside the header cap.
            if box_type == b"moov" {
                return scan_moov_children(&b[i + 8..]);
            }
            return None;
        }
        if box_type == b"moov" {
            return scan_moov_children(&b[i + 8..i + size]);
        }
        i += size;
    }
    None
}

fn scan_moov_children(moov: &[u8]) -> Option<u64> {
    let mut i = 0usize;
    while i + 8 <= moov.len() {
        let size = u32::from_be_bytes([moov[i], moov[i + 1], moov[i + 2], moov[i + 3]]) as usize;
        let box_type = &moov[i + 4..i + 8];
        if size < 8 || i + size > moov.len() {
            return None;
        }
        if box_type == b"mvhd" && size >= 28 {
            let p = &moov[i + 8..i + size];
            let version = p[0];
            if version == 0 && p.len() >= 20 {
                let timescale = u32::from_be_bytes([p[12], p[13], p[14], p[15]]);
                let dur = u32::from_be_bytes([p[16], p[17], p[18], p[19]]);
                if timescale > 0 {
                    return Some((u64::from(dur) * 1_000) / u64::from(timescale));
                }
            } else if version == 1 && p.len() >= 32 {
                let timescale = u32::from_be_bytes([p[20], p[21], p[22], p[23]]);
                let dur =
                    u64::from_be_bytes([p[24], p[25], p[26], p[27], p[28], p[29], p[30], p[31]]);
                if timescale > 0 {
                    return Some(dur.saturating_mul(1_000) / u64::from(timescale));
                }
            }
            return None;
        }
        i += size;
    }
    None
}
