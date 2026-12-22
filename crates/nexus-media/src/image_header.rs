//! Pure-safe image header & dimension parser with `EC-08` pixel-flood enforcement (zero new deps).
//!
//! Supports `PNG`, `GIF`, `BMP`, `JPEG` (`SOF0`/`SOF1`/`SOF2`), and `WebP` (`VP8`/`VP8L`/`VP8X`).
//! Never decodes pixel buffers and never panics on truncated or malformed inputs.

use crate::guards::{MediaLimits, validate_image_dimensions};
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Bounded header inspection read cap (256 KiB handles EXIF-heavy JPEGs before `SOF`).
pub const MAX_IMAGE_HEADER_BYTES: usize = 256 * 1024;

/// Parsed image container header metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageHeaderInfo {
    /// Canonical lowercase format name (`png`, `gif`, `bmp`, `jpeg`, `webp`).
    pub format: String,
    /// Pixel width parsed from container header.
    pub width: u32,
    /// Pixel height parsed from container header.
    pub height: u32,
    /// True if dimensions passed [`validate_image_dimensions`] (`EC-08`).
    pub safe_for_decode: bool,
    /// Optional non-fatal safety warning (e.g. pixel-flood cap exceeded).
    pub warning: Option<String>,
}

/// Inspect raw header bytes and validate dimensions against `limits`.
pub fn parse_image_header(bytes: &[u8], limits: &MediaLimits) -> NexusResult<ImageHeaderInfo> {
    let (format, width, height) = if let Some(d) = parse_png(bytes) {
        ("png", d.0, d.1)
    } else if let Some(d) = parse_gif(bytes) {
        ("gif", d.0, d.1)
    } else if let Some(d) = parse_bmp(bytes) {
        ("bmp", d.0, d.1)
    } else if let Some(d) = parse_webp(bytes) {
        ("webp", d.0, d.1)
    } else if let Some(d) = parse_jpeg(bytes) {
        ("jpeg", d.0, d.1)
    } else {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "unrecognized or truncated image header",
            false,
        ));
    };

    let (safe_for_decode, warning) = match validate_image_dimensions(width, height, limits) {
        Ok(()) => (true, None),
        Err(e) => (false, Some(e.message)),
    };

    Ok(ImageHeaderInfo {
        format: format.to_owned(),
        width,
        height,
        safe_for_decode,
        warning,
    })
}

/// Read up to [`MAX_IMAGE_HEADER_BYTES`] from `path` and inspect the image header safely.
pub fn inspect_image_file_header(
    path: &Path,
    limits: &MediaLimits,
) -> NexusResult<ImageHeaderInfo> {
    let file = File::open(path).map_err(|e| {
        let code = if e.kind() == std::io::ErrorKind::PermissionDenied {
            NexusErrorCode::PermissionDenied
        } else {
            NexusErrorCode::NotFound
        };
        NexusError::new(code, format!("cannot open image: {e}"), false)
    })?;
    let mut buf = Vec::with_capacity(MAX_IMAGE_HEADER_BYTES.min(64 * 1024));
    file.take(MAX_IMAGE_HEADER_BYTES as u64)
        .read_to_end(&mut buf)
        .map_err(|e| {
            NexusError::new(NexusErrorCode::Internal, format!("read failed: {e}"), false)
        })?;
    parse_image_header(&buf, limits)
}

fn parse_png(b: &[u8]) -> Option<(u32, u32)> {
    const SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if b.len() < 24 || &b[0..8] != SIG || &b[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes([b[16], b[17], b[18], b[19]]);
    let h = u32::from_be_bytes([b[20], b[21], b[22], b[23]]);
    Some((w, h))
}

fn parse_gif(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 10 || (&b[0..6] != b"GIF87a" && &b[0..6] != b"GIF89a") {
        return None;
    }
    let w = u32::from(u16::from_le_bytes([b[6], b[7]]));
    let h = u32::from(u16::from_le_bytes([b[8], b[9]]));
    Some((w, h))
}

fn parse_bmp(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 26 || &b[0..2] != b"BM" {
        return None;
    }
    let dib_size = u32::from_le_bytes([b[14], b[15], b[16], b[17]]);
    if dib_size < 12 {
        return None;
    }
    if dib_size == 12 {
        // BITMAPCOREHEADER (16-bit dimensions)
        let w = u32::from(u16::from_le_bytes([b[18], b[19]]));
        let h = u32::from(u16::from_le_bytes([b[20], b[21]]));
        return Some((w, h));
    }
    let w = i32::from_le_bytes([b[18], b[19], b[20], b[21]]).unsigned_abs();
    let h = i32::from_le_bytes([b[22], b[23], b[24], b[25]]).unsigned_abs();
    Some((w, h))
}

fn parse_webp(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 30 || &b[0..4] != b"RIFF" || &b[8..12] != b"WEBP" {
        return None;
    }
    let chunk = &b[12..16];
    if chunk == b"VP8X" {
        let w = 1 + (u32::from(b[24]) | (u32::from(b[25]) << 8) | (u32::from(b[26]) << 16));
        let h = 1 + (u32::from(b[27]) | (u32::from(b[28]) << 8) | (u32::from(b[29]) << 16));
        return Some((w, h));
    }
    if chunk == b"VP8L" && b[20] == 0x2F {
        let bits = u32::from_le_bytes([b[21], b[22], b[23], b[24]]);
        let w = (bits & 0x3FFF) + 1;
        let h = ((bits >> 14) & 0x3FFF) + 1;
        return Some((w, h));
    }
    if chunk == b"VP8 " && b.len() >= 30 && b[23] == 0x9D && b[24] == 0x01 && b[25] == 0x2A {
        let w = u32::from(u16::from_le_bytes([b[26], b[27]]) & 0x3FFF);
        let h = u32::from(u16::from_le_bytes([b[28], b[29]]) & 0x3FFF);
        return Some((w, h));
    }
    None
}

fn parse_jpeg(b: &[u8]) -> Option<(u32, u32)> {
    if b.len() < 4 || b[0] != 0xFF || b[1] != 0xD8 {
        return None;
    }
    let mut i = 2usize;
    while i + 1 < b.len() {
        if b[i] != 0xFF {
            return None;
        }
        // Skip fill 0xFF bytes safely.
        while i < b.len() && b[i] == 0xFF {
            i += 1;
        }
        if i >= b.len() {
            return None;
        }
        let marker = b[i];
        i += 1;
        // Standalone markers without length (TEM, RST0..7, SOI, EOI).
        if marker == 0xD8 || marker == 0xD9 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if i + 2 > b.len() {
            return None;
        }
        let seg_len = usize::from(u16::from_be_bytes([b[i], b[i + 1]]));
        if seg_len < 2 || i + seg_len > b.len() {
            return None;
        }
        // SOF0 / SOF1 / SOF2 (baseline, extended, progressive DCT).
        if matches!(marker, 0xC0..=0xC3) {
            if seg_len < 7 || i + 7 > b.len() {
                return None;
            }
            let h = u32::from(u16::from_be_bytes([b[i + 3], b[i + 4]]));
            let w = u32::from(u16::from_be_bytes([b[i + 5], b[i + 6]]));
            return Some((w, h));
        }
        i += seg_len;
    }
    None
}
