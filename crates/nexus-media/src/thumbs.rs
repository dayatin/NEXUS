//! Local SHA-256-keyed thumbnail & cover cache pipeline (`Subphase 3.1.1`).
//!
//! Pure-Rust, zero-`unsafe`, zero-GPL/AGPL design:
//! - Stores rendered thumbnails under `%LOCALAPPDATA%\NEXUS\thumbs\<sha256_prefix>.png`
//!   (or platform XDG/macOS equivalent).
//! - Validates image headers against [`MediaLimits`] before Flutter decodes scaled
//!   thumbnails via platform codecs (`Image.file(cacheWidth: max_px)`).
//! - Reserves deterministic cache paths for PDF page-1 thumbnails rendered by `pdfrx`.
//! - Returns honest metadata poster descriptors for videos when no native frame grabber
//!   is bundled (`NFR-LIC-01`).

use crate::av_header::inspect_av_file_header;
use crate::guards::MediaLimits;
use crate::image_header::inspect_image_file_header;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Default thumbnail edge length in pixels.
pub const DEFAULT_THUMB_MAX_PX: u32 = 320;
/// Minimum allowed thumbnail edge length in pixels.
pub const MIN_THUMB_PX: u32 = 32;
/// Maximum allowed thumbnail edge length in pixels.
pub const MAX_THUMB_PX: u32 = 1024;
/// Maximum cached PNG byte size written to the local thumbnail cache (4 MiB).
pub const MAX_THUMB_BYTES: usize = 4 * 1024 * 1024;
/// PNG magic signature required for cached thumbnail files.
const PNG_MAGIC: &[u8; 8] = b"\x89PNG\r\n\x1a\n";

/// Honest thumbnail resolution outcome returned to Flutter clients.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThumbnailKind {
    /// A verified cached PNG already exists at `cache_path`.
    Cached,
    /// Image header validated; client should render scaled thumbnail from `source_path`.
    ImageSource,
    /// PDF document; client (`pdfrx`) may render page 1 and persist to `cache_path`.
    PdfClientRender,
    /// Video container; no native frame grabber bundled, render honest metadata poster.
    VideoMetadataPoster,
    /// Format does not currently produce a visual thumbnail.
    Unavailable,
}

impl ThumbnailKind {
    /// Canonical lowercase snake_case wire value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cached => "cached",
            Self::ImageSource => "image_source",
            Self::PdfClientRender => "pdf_client_render",
            Self::VideoMetadataPoster => "video_metadata_poster",
            Self::Unavailable => "unavailable",
        }
    }
}

/// Resolved thumbnail descriptor for a single indexed file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThumbnailDescriptor {
    /// Canonical SQLite `file_id`.
    pub file_id: u64,
    /// Deterministic 24-hex-char SHA-256 cache key prefix.
    pub cache_key: String,
    /// Absolute path to the cached `.png` slot inside the thumbs directory.
    pub cache_path: PathBuf,
    /// Original file absolute path (never moved or mutated).
    pub source_path: PathBuf,
    /// Resolution strategy for the UI layer.
    pub kind: ThumbnailKind,
    /// Lowercase file extension without leading dot.
    pub ext: String,
    /// Clamped target max edge length in pixels.
    pub max_px: u32,
    /// Verified image width when available.
    pub width: Option<u32>,
    /// Verified image height when available.
    pub height: Option<u32>,
    /// Parsed video duration in milliseconds when available.
    pub duration_ms: Option<u64>,
    /// Honest diagnostic note for poster/unavailable fallbacks.
    pub note: Option<String>,
}

/// Resolve the default per-user local thumbnail cache directory (`%LOCALAPPDATA%\NEXUS\thumbs`).
pub fn resolve_default_thumbs_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(base) = std::env::var_os("LOCALAPPDATA").or_else(|| std::env::var_os("APPDATA"))
        {
            return PathBuf::from(base).join("NEXUS").join("thumbs");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("NEXUS")
                .join("thumbs");
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            return PathBuf::from(xdg).join("NEXUS").join("thumbs");
        }
        if let Some(home) = std::env::var_os("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("NEXUS")
                .join("thumbs");
        }
    }
    std::env::temp_dir().join("nexus_thumbs")
}

/// Clamp requested thumbnail pixel edge to `[MIN_THUMB_PX, MAX_THUMB_PX]`.
pub fn clamp_thumb_px(max_px: u32) -> u32 {
    if max_px == 0 {
        DEFAULT_THUMB_MAX_PX
    } else {
        max_px.clamp(MIN_THUMB_PX, MAX_THUMB_PX)
    }
}

/// Compute a deterministic, collision-resistant 24-hex-char cache key.
pub fn thumbnail_cache_key(
    file_id: u64,
    size_bytes: u64,
    mtime_ms: i64,
    content_hash_hex: Option<&str>,
    max_px: u32,
) -> String {
    let clamped = clamp_thumb_px(max_px);
    let mut hasher = Sha256::new();
    hasher.update(file_id.to_le_bytes());
    hasher.update(size_bytes.to_le_bytes());
    hasher.update(mtime_ms.to_le_bytes());
    hasher.update(clamped.to_le_bytes());
    if let Some(h) = content_hash_hex {
        hasher.update(h.as_bytes());
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(24);
    for b in &digest[..12] {
        use std::fmt::Write as _;
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

fn validate_cache_key(cache_key: &str) -> NexusResult<()> {
    if cache_key.is_empty()
        || cache_key.len() > 64
        || !cache_key.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "invalid thumbnail cache key (must be 1..=64 ASCII hex chars)",
            false,
        ));
    }
    Ok(())
}

/// Construct the deterministic `.png` path inside `cache_dir` for a validated hex key.
pub fn thumbnail_cache_path(cache_dir: &Path, cache_key: &str) -> NexusResult<PathBuf> {
    validate_cache_key(cache_key)?;
    Ok(cache_dir.join(format!("{cache_key}.png")))
}

/// Atomically persist verified PNG thumbnail bytes into `cache_dir`.
pub fn write_thumbnail_cache_bytes(
    cache_dir: &Path,
    cache_key: &str,
    png_bytes: &[u8],
) -> NexusResult<PathBuf> {
    let dest = thumbnail_cache_path(cache_dir, cache_key)?;
    if png_bytes.len() < PNG_MAGIC.len() || &png_bytes[..8] != PNG_MAGIC {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "thumbnail payload is not a valid PNG",
            false,
        ));
    }
    if png_bytes.len() > MAX_THUMB_BYTES {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!("thumbnail exceeds {MAX_THUMB_BYTES} byte limit"),
            false,
        ));
    }
    fs::create_dir_all(cache_dir).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot create thumbnail cache directory: {e}"),
            false,
        )
    })?;
    let tmp = cache_dir.join(format!(".{cache_key}.{}.tmp", std::process::id()));
    let mut file = fs::File::create(&tmp).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot create temp thumbnail file: {e}"),
            false,
        )
    })?;
    if let Err(e) = file.write_all(png_bytes).and_then(|_| file.sync_all()) {
        let _ = fs::remove_file(&tmp);
        return Err(NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot write thumbnail file: {e}"),
            false,
        ));
    }
    drop(file);
    fs::rename(&tmp, &dest).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        NexusError::new(
            NexusErrorCode::Internal,
            format!("cannot finalize cached thumbnail: {e}"),
            false,
        )
    })?;
    Ok(dest)
}

/// Look up an existing cached thumbnail or return a validated, honest resolution plan.
#[allow(clippy::too_many_arguments)]
pub fn plan_or_lookup_thumbnail(
    file_id: u64,
    source_path: &Path,
    ext: &str,
    size_bytes: u64,
    mtime_ms: i64,
    content_hash_hex: Option<&str>,
    cache_dir: &Path,
    max_px: u32,
) -> NexusResult<ThumbnailDescriptor> {
    let clamped = clamp_thumb_px(max_px);
    let clean_ext = ext.trim().trim_start_matches('.').to_ascii_lowercase();
    let cache_key = thumbnail_cache_key(file_id, size_bytes, mtime_ms, content_hash_hex, clamped);
    let cache_path = thumbnail_cache_path(cache_dir, &cache_key)?;

    if cache_path.is_file()
        && let Ok(meta) = fs::metadata(&cache_path)
        && meta.len() >= PNG_MAGIC.len() as u64
    {
        return Ok(ThumbnailDescriptor {
            file_id,
            cache_key,
            cache_path,
            source_path: source_path.to_path_buf(),
            kind: ThumbnailKind::Cached,
            ext: clean_ext,
            max_px: clamped,
            width: None,
            height: None,
            duration_ms: None,
            note: None,
        });
    }

    match clean_ext.as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "heic" | "heif" | "tiff" | "tif"
        | "avif" | "svg" => {
            let lim = MediaLimits::default();
            let (width, height, note) = match inspect_image_file_header(source_path, &lim) {
                Ok(header) => (Some(header.width), Some(header.height), None),
                Err(_) => (
                    None,
                    None,
                    Some("Header skipped; delegating decode to platform codec.".to_owned()),
                ),
            };
            Ok(ThumbnailDescriptor {
                file_id,
                cache_key,
                cache_path,
                source_path: source_path.to_path_buf(),
                kind: ThumbnailKind::ImageSource,
                ext: clean_ext,
                max_px: clamped,
                width,
                height,
                duration_ms: None,
                note,
            })
        }
        "pdf" => Ok(ThumbnailDescriptor {
            file_id,
            cache_key,
            cache_path,
            source_path: source_path.to_path_buf(),
            kind: ThumbnailKind::PdfClientRender,
            ext: clean_ext,
            max_px: clamped,
            width: None,
            height: None,
            duration_ms: None,
            note: Some("Render page 1 via pdfrx and store at cache_path.".to_owned()),
        }),
        "mp4" | "mov" | "mkv" | "webm" => {
            let lim = MediaLimits::default();
            let duration_ms = inspect_av_file_header(source_path, &lim)
                .ok()
                .and_then(|h| h.duration_ms);
            Ok(ThumbnailDescriptor {
                file_id,
                cache_key,
                cache_path,
                source_path: source_path.to_path_buf(),
                kind: ThumbnailKind::VideoMetadataPoster,
                ext: clean_ext,
                max_px: clamped,
                width: None,
                height: None,
                duration_ms,
                note: Some(
                    "Metadata poster fallback (no native frame grabber bundled).".to_owned(),
                ),
            })
        }
        _ => Ok(ThumbnailDescriptor {
            file_id,
            cache_key,
            cache_path,
            source_path: source_path.to_path_buf(),
            kind: ThumbnailKind::Unavailable,
            ext: clean_ext,
            max_px: clamped,
            width: None,
            height: None,
            duration_ms: None,
            note: Some("No visual thumbnail generator for this format.".to_owned()),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("nexus-thumbs-{tag}-{nanos}"));
        fs::create_dir_all(&dir).expect("mkdir");
        dir
    }

    fn minimal_png_bytes() -> Vec<u8> {
        // Minimal valid 1x1 PNG header + IHDR chunk (enough for header sniffing & magic check).
        let mut out = Vec::new();
        out.extend_from_slice(PNG_MAGIC);
        out.extend_from_slice(&13u32.to_be_bytes());
        out.extend_from_slice(b"IHDR");
        out.extend_from_slice(&16u32.to_be_bytes()); // width
        out.extend_from_slice(&12u32.to_be_bytes()); // height
        out.extend_from_slice(&[8, 2, 0, 0, 0]);
        out.extend_from_slice(&0u32.to_be_bytes());
        out
    }

    #[test]
    fn cache_key_is_deterministic_hex_and_rejects_traversal() {
        let k1 = thumbnail_cache_key(1, 1024, 5000, Some("abc"), 320);
        let k2 = thumbnail_cache_key(1, 1024, 5000, Some("abc"), 320);
        let k3 = thumbnail_cache_key(1, 1024, 5000, Some("abc"), 128);
        assert_eq!(k1, k2);
        assert_ne!(k1, k3);
        assert_eq!(k1.len(), 24);
        assert!(k1.bytes().all(|b| b.is_ascii_hexdigit()));

        let dir = Path::new("/tmp/thumbs");
        assert!(thumbnail_cache_path(dir, "../escape").is_err());
        assert!(thumbnail_cache_path(dir, "not-hex!").is_err());
    }

    #[test]
    fn plans_image_pdf_cached_and_guards_corrupt_writes() {
        let base = tmp_dir("plan");
        let cache_dir = base.join("thumbs");
        let png_path = base.join("sample.png");
        let pdf_path = base.join("book.pdf");
        let txt_path = base.join("notes.txt");
        let png = minimal_png_bytes();
        fs::write(&png_path, &png).expect("write png");
        fs::write(&pdf_path, b"%PDF-1.7\n").expect("write pdf");
        fs::write(&txt_path, b"hello").expect("write txt");

        // Reject corrupt payload on write.
        assert_eq!(
            write_thumbnail_cache_bytes(&cache_dir, "deadbeef", b"not-a-png")
                .unwrap_err()
                .code,
            NexusErrorCode::CorruptData
        );

        // Image source validates dimensions.
        let desc = plan_or_lookup_thumbnail(
            7,
            &png_path,
            "png",
            png.len() as u64,
            100,
            None,
            &cache_dir,
            256,
        )
        .expect("image plan");
        assert_eq!(desc.kind, ThumbnailKind::ImageSource);
        assert_eq!((desc.width, desc.height), (Some(16), Some(12)));

        // Writing valid PNG bytes flips subsequent lookup to Cached!
        let saved = write_thumbnail_cache_bytes(&cache_dir, &desc.cache_key, &png).expect("save");
        assert!(saved.is_file());
        let cached = plan_or_lookup_thumbnail(
            7,
            &png_path,
            "png",
            png.len() as u64,
            100,
            None,
            &cache_dir,
            256,
        )
        .expect("cached plan");
        assert_eq!(cached.kind, ThumbnailKind::Cached);
        assert_eq!(cached.cache_path, saved);

        // PDF reserves client render path.
        let pdf_desc = plan_or_lookup_thumbnail(8, &pdf_path, "pdf", 9, 100, None, &cache_dir, 0)
            .expect("pdf plan");
        assert_eq!(pdf_desc.kind, ThumbnailKind::PdfClientRender);
        assert_eq!(pdf_desc.max_px, DEFAULT_THUMB_MAX_PX);

        // Plain text reports Unavailable honestly.
        let txt_desc = plan_or_lookup_thumbnail(9, &txt_path, "txt", 5, 100, None, &cache_dir, 320)
            .expect("txt plan");
        assert_eq!(txt_desc.kind, ThumbnailKind::Unavailable);

        // Corrupt/unrecognized image header still delegates cleanly to platform codec
        // so modern camera JPEGs (>256 KiB EXIF/MPF) and HEIC remain visible.
        let weird_jpg = base.join("large_exif.jpg");
        fs::write(&weird_jpg, b"not-standard-jpeg-header").expect("write jpg");
        let jpg_desc =
            plan_or_lookup_thumbnail(10, &weird_jpg, "jpg", 24, 100, None, &cache_dir, 320)
                .expect("fallback image plan");
        assert_eq!(jpg_desc.kind, ThumbnailKind::ImageSource);
        assert_eq!((jpg_desc.width, jpg_desc.height), (None, None));
        assert!(jpg_desc.note.is_some());

        // HEIC/HEIF photos delegate to platform codecs (Android/iOS/macOS).
        let heic_path = base.join("shot.heic");
        fs::write(&heic_path, b"ftypheic").expect("write heic");
        let heic_desc =
            plan_or_lookup_thumbnail(11, &heic_path, "heic", 8, 100, None, &cache_dir, 320)
                .expect("heic plan");
        assert_eq!(heic_desc.kind, ThumbnailKind::ImageSource);

        let _ = fs::remove_dir_all(&base);
    }
}
