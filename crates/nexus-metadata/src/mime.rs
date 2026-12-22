//! Read-only magic-byte and extension MIME detection (never executes file content).

/// Detect MIME type from leading magic bytes with lowercase extension fallback.
pub fn detect_mime(header: &[u8], ext: &str) -> &'static str {
    // 1. Magic-byte sniffing for high-confidence binary signatures.
    if header.starts_with(b"\x89PNG\r\n\x1a\n") {
        return "image/png";
    }
    if header.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return "image/jpeg";
    }
    if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
        return "image/webp";
    }
    if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WAVE" {
        return "audio/wav";
    }
    if header.starts_with(b"GIF87a") || header.starts_with(b"GIF89a") {
        return "image/gif";
    }
    if header.starts_with(b"%PDF-") {
        return "application/pdf";
    }
    if header.starts_with(b"fLaC") {
        return "audio/flac";
    }
    if header.starts_with(b"ID3")
        || (header.len() >= 2 && header[0] == 0xFF && (header[1] & 0xE0) == 0xE0)
    {
        return "audio/mpeg";
    }
    if header.starts_with(b"OggS") {
        return "audio/ogg";
    }
    if header.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        return if ext == "webm" {
            "video/webm"
        } else {
            "video/x-matroska"
        };
    }
    if header.len() >= 8 && &header[4..8] == b"ftyp" {
        return match ext {
            "m4a" | "aac" => "audio/mp4",
            "mov" => "video/quicktime",
            "heic" | "heif" => "image/heif",
            _ => "video/mp4",
        };
    }
    if header.starts_with(&[0x37, 0x7A, 0xBC, 0xAF, 0x27, 0x1C]) {
        return "application/x-7z-compressed";
    }
    if header.starts_with(b"PK\x03\x04") {
        return match ext {
            "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            "odt" => "application/vnd.oasis.opendocument.text",
            _ => "application/zip",
        };
    }

    // 2. Extension fallback across FORMAT_MATRIX.md families.
    match ext {
        "md" | "markdown" => "text/markdown",
        "txt" | "log" | "rs" | "dart" => "text/plain",
        "csv" => "text/csv",
        "tsv" => "text/tab-separated-values",
        "json" => "application/json",
        "yaml" | "yml" => "application/yaml",
        "xml" => "application/xml",
        "toml" => "application/toml",
        "svg" => "image/svg+xml",
        "tif" | "tiff" => "image/tiff",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "heic" | "heif" => "image/heif",
        "pdf" => "application/pdf",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "odt" => "application/vnd.oasis.opendocument.text",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "aac" | "m4a" => "audio/mp4",
        "ogg" => "audio/ogg",
        "opus" => "audio/opus",
        "mp4" => "video/mp4",
        "mkv" => "video/x-matroska",
        "mov" => "video/quicktime",
        "webm" => "video/webm",
        "zip" => "application/zip",
        "tar" => "application/x-tar",
        "7z" => "application/x-7z-compressed",
        _ => "application/octet-stream",
    }
}
