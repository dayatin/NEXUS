//! Zero-dependency, pure-Rust EXIF TIFF/IFD parser (`Subphase 12.1.1`).
//!
//! Extracts real camera metadata safely from JPEG `APP1` (`Exif\0\0`), raw TIFF
//! (`II`/`MM`), and WebP `EXIF` chunks with strict bounds, cycle, and denominator
//! guards (`unsafe_code = "forbid"`).

use std::collections::HashSet;
use std::fs::File;
use std::io::Read;
use std::path::Path;

/// Bounded read cap when scanning image containers for EXIF segments (512 KiB).
pub const MAX_EXIF_READ_BYTES: usize = 512 * 1024;
const MAX_IFD_ENTRIES: usize = 512;
const MAX_ASCII_LEN: usize = 128;

/// Extracted real EXIF metadata fields (all optional; absent values remain `None`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ExifMetadata {
    /// Capture timestamp in Unix epoch milliseconds (from `DateTimeOriginal`,
    /// falling back to `CreateDate` then `DateTime`).
    pub captured_at_ms: Option<i64>,
    /// Camera manufacturer (`Make`, tag `0x010F`).
    pub camera_make: Option<String>,
    /// Camera model (`Model`, tag `0x0110`).
    pub camera_model: Option<String>,
    /// Lens model (`LensModel`, tag `0xA434`).
    pub lens_model: Option<String>,
    /// EXIF orientation (`1..=8`, tag `0x0112`).
    pub orientation: Option<u16>,
    /// Signed decimal latitude in `[-90.0, 90.0]`.
    pub gps_lat: Option<f64>,
    /// Signed decimal longitude in `[-180.0, 180.0]`.
    pub gps_lon: Option<f64>,
}

impl ExifMetadata {
    /// True if at least one real EXIF field was parsed.
    pub fn has_any(&self) -> bool {
        self.captured_at_ms.is_some()
            || self.camera_make.is_some()
            || self.camera_model.is_some()
            || self.lens_model.is_some()
            || self.orientation.is_some()
            || (self.gps_lat.is_some() && self.gps_lon.is_some())
    }
}

/// Read up to [`MAX_EXIF_READ_BYTES`] from `path` and parse EXIF metadata cleanly.
/// Returns `None` when the file cannot be read or contains no EXIF segment.
pub fn extract_exif_from_file(path: &Path) -> Option<ExifMetadata> {
    let file = File::open(path).ok()?;
    let mut buf = Vec::with_capacity(64 * 1024);
    file.take(MAX_EXIF_READ_BYTES as u64)
        .read_to_end(&mut buf)
        .ok()?;
    parse_exif_from_container(&buf)
}

/// Locate an EXIF TIFF payload inside JPEG, WebP, or raw TIFF bytes and parse it.
pub fn parse_exif_from_container(bytes: &[u8]) -> Option<ExifMetadata> {
    let tiff = if bytes.len() >= 4 && bytes[0] == 0xFF && bytes[1] == 0xD8 {
        find_jpeg_exif_tiff(bytes)?
    } else if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        find_webp_exif_tiff(bytes)?
    } else if is_tiff_header(bytes) {
        bytes
    } else {
        return None;
    };
    parse_tiff_exif(tiff)
}

fn is_tiff_header(b: &[u8]) -> bool {
    b.len() >= 8 && ((&b[0..4] == b"II\x2a\x00") || (&b[0..4] == b"MM\x00\x2a"))
}

fn find_jpeg_exif_tiff(b: &[u8]) -> Option<&[u8]> {
    let mut i = 2usize;
    while i + 1 < b.len() {
        if b[i] != 0xFF {
            return None;
        }
        while i < b.len() && b[i] == 0xFF {
            i += 1;
        }
        if i >= b.len() {
            return None;
        }
        let marker = b[i];
        i += 1;
        // Stop scanning at Start of Scan (compressed image data) or EOI.
        if marker == 0xDA || marker == 0xD9 {
            return None;
        }
        if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }
        if i + 2 > b.len() {
            return None;
        }
        let seg_len = usize::from(u16::from_be_bytes([b[i], b[i + 1]]));
        if seg_len < 2 || i.checked_add(seg_len).is_none_or(|end| end > b.len()) {
            return None;
        }
        let payload = &b[i + 2..i + seg_len];
        if marker == 0xE1 && payload.len() >= 14 && &payload[0..6] == b"Exif\0\0" {
            let candidate = &payload[6..];
            if is_tiff_header(candidate) {
                return Some(candidate);
            }
        }
        i += seg_len;
    }
    None
}

fn find_webp_exif_tiff(b: &[u8]) -> Option<&[u8]> {
    let mut i = 12usize;
    while i + 8 <= b.len() {
        let chunk_id = &b[i..i + 4];
        let chunk_len = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
        let data_start = i + 8;
        let data_end = data_start.checked_add(chunk_len)?;
        if data_end > b.len() {
            return None;
        }
        if chunk_id == b"EXIF" {
            let raw = &b[data_start..data_end];
            let candidate = if raw.len() >= 6 && &raw[0..6] == b"Exif\0\0" {
                &raw[6..]
            } else {
                raw
            };
            if is_tiff_header(candidate) {
                return Some(candidate);
            }
        }
        // Chunks are padded to even length.
        i = data_end.checked_add(chunk_len & 1)?;
    }
    None
}

struct TiffReader<'a> {
    data: &'a [u8],
    le: bool,
}

impl<'a> TiffReader<'a> {
    fn new(data: &'a [u8]) -> Option<Self> {
        if !is_tiff_header(data) {
            return None;
        }
        Some(Self {
            data,
            le: &data[0..2] == b"II",
        })
    }

    fn u16_at(&self, off: usize) -> Option<u16> {
        let end = off.checked_add(2)?;
        let s = self.data.get(off..end)?;
        Some(if self.le {
            u16::from_le_bytes([s[0], s[1]])
        } else {
            u16::from_be_bytes([s[0], s[1]])
        })
    }

    fn u32_at(&self, off: usize) -> Option<u32> {
        let end = off.checked_add(4)?;
        let s = self.data.get(off..end)?;
        Some(if self.le {
            u32::from_le_bytes([s[0], s[1], s[2], s[3]])
        } else {
            u32::from_be_bytes([s[0], s[1], s[2], s[3]])
        })
    }

    fn read_ascii(&self, field_type: u16, count: usize, value_off: usize) -> Option<String> {
        if field_type != 2 || count == 0 {
            return None;
        }
        let capped = count.min(MAX_ASCII_LEN);
        let start = if count <= 4 {
            value_off
        } else {
            self.u32_at(value_off)? as usize
        };
        let end = start.checked_add(capped)?;
        let raw = self.data.get(start..end)?;
        let before_nul = raw.split(|&b| b == 0).next().unwrap_or(raw);
        let cleaned: String = String::from_utf8_lossy(before_nul)
            .chars()
            .filter(|c| !c.is_control())
            .collect();
        let trimmed = cleaned.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_owned())
        }
    }

    fn read_short(&self, field_type: u16, count: usize, value_off: usize) -> Option<u16> {
        if field_type != 3 || count < 1 {
            return None;
        }
        self.u16_at(value_off)
    }

    fn read_offset_pointer(
        &self,
        field_type: u16,
        count: usize,
        value_off: usize,
    ) -> Option<usize> {
        if field_type != 4 || count != 1 {
            return None;
        }
        Some(self.u32_at(value_off)? as usize)
    }

    fn read_gps_coord(&self, field_type: u16, count: usize, value_off: usize) -> Option<f64> {
        // GPS coords are 3 unsigned RATIONAL values (deg, min, sec) = 24 bytes.
        if field_type != 5 || count != 3 {
            return None;
        }
        let base = self.u32_at(value_off)? as usize;
        let mut parts = [0.0f64; 3];
        for (idx, slot) in parts.iter_mut().enumerate() {
            let off = base.checked_add(idx * 8)?;
            let num = self.u32_at(off)?;
            let den = self.u32_at(off.checked_add(4)?)?;
            if den == 0 {
                return None;
            }
            *slot = f64::from(num) / f64::from(den);
        }
        let deg = parts[0] + (parts[1] / 60.0) + (parts[2] / 3600.0);
        if deg.is_finite() { Some(deg) } else { None }
    }

    fn iter_ifd<F: FnMut(u16, u16, usize, usize)>(
        &self,
        ifd_off: usize,
        visited: &mut HashSet<usize>,
        mut f: F,
    ) {
        if !visited.insert(ifd_off) {
            return;
        }
        let Some(count) = self.u16_at(ifd_off).map(usize::from) else {
            return;
        };
        let bounded = count.min(MAX_IFD_ENTRIES);
        let entries_start = match ifd_off.checked_add(2) {
            Some(s) => s,
            None => return,
        };
        for idx in 0..bounded {
            let Some(off) = entries_start.checked_add(idx * 12) else {
                break;
            };
            let (Some(tag), Some(ft), Some(cnt)) = (
                self.u16_at(off),
                self.u16_at(off + 2),
                self.u32_at(off + 4).map(|v| v as usize),
            ) else {
                break;
            };
            f(tag, ft, cnt, off + 8);
        }
    }
}

fn parse_tiff_exif(data: &[u8]) -> Option<ExifMetadata> {
    let reader = TiffReader::new(data)?;
    let ifd0_off = reader.u32_at(4)? as usize;

    let mut meta = ExifMetadata::default();
    let mut visited = HashSet::new();
    let mut exif_ifd: Option<usize> = None;
    let mut gps_ifd: Option<usize> = None;
    let mut dt_ifd0: Option<i64> = None;
    let mut dt_original: Option<i64> = None;
    let mut dt_create: Option<i64> = None;

    reader.iter_ifd(ifd0_off, &mut visited, |tag, ft, cnt, voff| match tag {
        0x010F => meta.camera_make = reader.read_ascii(ft, cnt, voff),
        0x0110 => meta.camera_model = reader.read_ascii(ft, cnt, voff),
        0x0112 => {
            if let Some(o) = reader.read_short(ft, cnt, voff)
                && (1..=8).contains(&o)
            {
                meta.orientation = Some(o);
            }
        }
        0x0132 => {
            if let Some(s) = reader.read_ascii(ft, cnt, voff) {
                dt_ifd0 = parse_exif_datetime_ms(&s);
            }
        }
        0x8769 => exif_ifd = reader.read_offset_pointer(ft, cnt, voff),
        0x8825 => gps_ifd = reader.read_offset_pointer(ft, cnt, voff),
        _ => {}
    });

    if let Some(off) = exif_ifd {
        reader.iter_ifd(off, &mut visited, |tag, ft, cnt, voff| match tag {
            0x9003 => {
                if let Some(s) = reader.read_ascii(ft, cnt, voff) {
                    dt_original = parse_exif_datetime_ms(&s);
                }
            }
            0x9004 => {
                if let Some(s) = reader.read_ascii(ft, cnt, voff) {
                    dt_create = parse_exif_datetime_ms(&s);
                }
            }
            0xA434 => meta.lens_model = reader.read_ascii(ft, cnt, voff),
            _ => {}
        });
    }

    if let Some(off) = gps_ifd {
        let mut lat_ref: Option<String> = None;
        let mut lon_ref: Option<String> = None;
        let mut lat_abs: Option<f64> = None;
        let mut lon_abs: Option<f64> = None;
        reader.iter_ifd(off, &mut visited, |tag, ft, cnt, voff| match tag {
            0x0001 => lat_ref = reader.read_ascii(ft, cnt, voff),
            0x0002 => lat_abs = reader.read_gps_coord(ft, cnt, voff),
            0x0003 => lon_ref = reader.read_ascii(ft, cnt, voff),
            0x0004 => lon_abs = reader.read_gps_coord(ft, cnt, voff),
            _ => {}
        });
        if let (Some(la), Some(lo)) = (lat_abs, lon_abs) {
            let signed_lat = if matches!(lat_ref.as_deref(), Some("S") | Some("s")) {
                -la
            } else {
                la
            };
            let signed_lon = if matches!(lon_ref.as_deref(), Some("W") | Some("w")) {
                -lo
            } else {
                lo
            };
            if (-90.0..=90.0).contains(&signed_lat) && (-180.0..=180.0).contains(&signed_lon) {
                meta.gps_lat = Some(signed_lat);
                meta.gps_lon = Some(signed_lon);
            }
        }
    }

    meta.captured_at_ms = dt_original.or(dt_create).or(dt_ifd0);
    if meta.has_any() { Some(meta) } else { None }
}

/// Parse EXIF timestamp `"YYYY:MM:DD HH:MM:SS"` into UTC epoch milliseconds.
pub fn parse_exif_datetime_ms(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 19 || b[4] != b':' || b[7] != b':' || b[13] != b':' || b[16] != b':' {
        return None;
    }
    let year: i64 = s.get(0..4)?.parse().ok()?;
    let month: u32 = s.get(5..7)?.parse().ok()?;
    let day: u32 = s.get(8..10)?.parse().ok()?;
    let hour: u32 = s.get(11..13)?.parse().ok()?;
    let min: u32 = s.get(14..16)?.parse().ok()?;
    let sec: u32 = s.get(17..19)?.parse().ok()?;
    if !(1970..=2199).contains(&year)
        || !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || hour > 23
        || min > 59
        || sec > 59
    {
        return None;
    }
    let days = days_from_civil(year, month, day);
    let secs = days
        .checked_mul(86_400)?
        .checked_add(i64::from(hour) * 3_600 + i64::from(min) * 60 + i64::from(sec))?;
    secs.checked_mul(1_000)
}

/// Howard Hinnant's civil-to-days algorithm (days since 1970-01-01 UTC).
fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = u64::from(month);
    let d = u64::from(day);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put_u16(buf: &mut [u8], off: usize, v: u16, le: bool) {
        let bytes = if le { v.to_le_bytes() } else { v.to_be_bytes() };
        buf[off..off + 2].copy_from_slice(&bytes);
    }

    fn put_u32(buf: &mut [u8], off: usize, v: u32, le: bool) {
        let bytes = if le { v.to_le_bytes() } else { v.to_be_bytes() };
        buf[off..off + 4].copy_from_slice(&bytes);
    }

    fn build_synthetic_tiff(le: bool, lat_ref: &[u8; 2], lon_ref: &[u8; 2]) -> Vec<u8> {
        let mut tiff = vec![0u8; 512];
        if le {
            tiff[0..4].copy_from_slice(b"II\x2a\x00");
        } else {
            tiff[0..4].copy_from_slice(b"MM\x00\x2a");
        }
        put_u32(&mut tiff, 4, 8, le); // IFD0 at 8

        // IFD0: 5 entries (Make, Model, Orientation, ExifIFD, GPSIFD)
        put_u16(&mut tiff, 8, 5, le);
        // Make at 160 ("Google\0")
        tiff[160..167].copy_from_slice(b"Google\0");
        put_u16(&mut tiff, 10, 0x010F, le);
        put_u16(&mut tiff, 12, 2, le);
        put_u32(&mut tiff, 14, 7, le);
        put_u32(&mut tiff, 18, 160, le);

        // Model at 180 ("Pixel 9 Pro\0")
        tiff[180..192].copy_from_slice(b"Pixel 9 Pro\0");
        put_u16(&mut tiff, 22, 0x0110, le);
        put_u16(&mut tiff, 24, 2, le);
        put_u32(&mut tiff, 26, 12, le);
        put_u32(&mut tiff, 30, 180, le);

        // Orientation = 6
        put_u16(&mut tiff, 34, 0x0112, le);
        put_u16(&mut tiff, 36, 3, le);
        put_u32(&mut tiff, 38, 1, le);
        put_u16(&mut tiff, 42, 6, le);

        // ExifIFD pointer -> 200
        put_u16(&mut tiff, 46, 0x8769, le);
        put_u16(&mut tiff, 48, 4, le);
        put_u32(&mut tiff, 50, 1, le);
        put_u32(&mut tiff, 54, 200, le);

        // GPSIFD pointer -> 300
        put_u16(&mut tiff, 58, 0x8825, le);
        put_u16(&mut tiff, 60, 4, le);
        put_u32(&mut tiff, 62, 1, le);
        put_u32(&mut tiff, 66, 300, le);

        // ExifIFD at 200: 2 entries (DateTimeOriginal, LensModel)
        put_u16(&mut tiff, 200, 2, le);
        tiff[240..260].copy_from_slice(b"2026:07:04 12:30:00\0");
        put_u16(&mut tiff, 202, 0x9003, le);
        put_u16(&mut tiff, 204, 2, le);
        put_u32(&mut tiff, 206, 20, le);
        put_u32(&mut tiff, 210, 240, le);

        tiff[264..274].copy_from_slice(b"24mm f/1.7");
        put_u16(&mut tiff, 214, 0xA434, le);
        put_u16(&mut tiff, 216, 2, le);
        put_u32(&mut tiff, 218, 10, le);
        put_u32(&mut tiff, 222, 264, le);

        // GPSIFD at 300: 4 entries
        put_u16(&mut tiff, 300, 4, le);
        // LatRef
        put_u16(&mut tiff, 302, 0x0001, le);
        put_u16(&mut tiff, 304, 2, le);
        put_u32(&mut tiff, 306, 2, le);
        tiff[310..312].copy_from_slice(lat_ref);
        // Lat (12 deg 58 min 12 sec -> 12.97)
        put_u16(&mut tiff, 314, 0x0002, le);
        put_u16(&mut tiff, 316, 5, le);
        put_u32(&mut tiff, 318, 3, le);
        put_u32(&mut tiff, 322, 380, le);
        put_u32(&mut tiff, 380, 12, le);
        put_u32(&mut tiff, 384, 1, le);
        put_u32(&mut tiff, 388, 58, le);
        put_u32(&mut tiff, 392, 1, le);
        put_u32(&mut tiff, 396, 12, le);
        put_u32(&mut tiff, 400, 1, le);

        // LonRef
        put_u16(&mut tiff, 326, 0x0003, le);
        put_u16(&mut tiff, 328, 2, le);
        put_u32(&mut tiff, 330, 2, le);
        tiff[334..336].copy_from_slice(lon_ref);
        // Lon (77 deg 35 min 42 sec -> ~77.595)
        put_u16(&mut tiff, 338, 0x0004, le);
        put_u16(&mut tiff, 340, 5, le);
        put_u32(&mut tiff, 342, 3, le);
        put_u32(&mut tiff, 346, 420, le);
        put_u32(&mut tiff, 420, 77, le);
        put_u32(&mut tiff, 424, 1, le);
        put_u32(&mut tiff, 428, 35, le);
        put_u32(&mut tiff, 432, 1, le);
        put_u32(&mut tiff, 436, 42, le);
        put_u32(&mut tiff, 440, 1, le);

        tiff
    }

    #[test]
    fn parses_little_endian_jpeg_app1_exif_and_gps() {
        let tiff = build_synthetic_tiff(true, b"N\0", b"E\0");
        let seg_len = (2 + 6 + tiff.len()) as u16;
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xE1];
        jpeg.extend_from_slice(&seg_len.to_be_bytes());
        jpeg.extend_from_slice(b"Exif\0\0");
        jpeg.extend_from_slice(&tiff);
        jpeg.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x02]);

        let meta = parse_exif_from_container(&jpeg).expect("parsed exif");
        assert_eq!(meta.camera_make.as_deref(), Some("Google"));
        assert_eq!(meta.camera_model.as_deref(), Some("Pixel 9 Pro"));
        assert_eq!(meta.lens_model.as_deref(), Some("24mm f/1.7"));
        assert_eq!(meta.orientation, Some(6));
        assert_eq!(
            meta.captured_at_ms,
            parse_exif_datetime_ms("2026:07:04 12:30:00")
        );
        let lat = meta.gps_lat.expect("lat");
        let lon = meta.gps_lon.expect("lon");
        assert!((lat - 12.97).abs() < 0.001, "lat={lat}");
        assert!((lon - 77.595).abs() < 0.001, "lon={lon}");
    }

    #[test]
    fn parses_big_endian_tiff_with_south_west_signs_and_rejects_cycles() {
        let tiff = build_synthetic_tiff(false, b"S\0", b"W\0");
        let meta = parse_exif_from_container(&tiff).expect("be exif");
        assert!(meta.gps_lat.expect("lat") < 0.0);
        assert!(meta.gps_lon.expect("lon") < 0.0);

        // Self-referencing ExifIFD loop must terminate cleanly without panic.
        let mut cyclic = vec![0u8; 64];
        cyclic[0..4].copy_from_slice(b"II\x2a\x00");
        put_u32(&mut cyclic, 4, 8, true);
        put_u16(&mut cyclic, 8, 1, true);
        put_u16(&mut cyclic, 10, 0x8769, true);
        put_u16(&mut cyclic, 12, 4, true);
        put_u32(&mut cyclic, 14, 1, true);
        put_u32(&mut cyclic, 18, 8, true);
        assert!(parse_exif_from_container(&cyclic).is_none());

        // Truncated/non-EXIF payloads fail softly.
        assert!(parse_exif_from_container(b"not an image").is_none());
        assert!(parse_exif_datetime_ms("0000:00:00 00:00:00").is_none());
    }
}
