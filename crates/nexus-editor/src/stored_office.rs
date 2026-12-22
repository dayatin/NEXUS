//! Pure-safe OOXML/ODF text-replacement editor supporting Stored (0) and DEFLATE (8) (`GA-05`).
//!
//! Security & licensing invariants:
//! - Pure-Rust `flate2` (`rust_backend` / `miniz_oxide`, MIT/Apache-2.0); zero C deps, zero `unsafe`, zero AGPL/GPL (`NFR-LIC-01`).
//! - Full `EC-09` ZIP central-directory validation + bounded inflate (`max_entry_bytes + 1`) zip-bomb guard.
//! - Rejects macro/script parts (`vbaProject.bin`, `.js`, etc.) and XML DTD/ENTITY (XXE-safe).
//! - XML-escapes replacement text so structure cannot be corrupted or injected.
//! - Preserves untouched sibling entries verbatim (including original method/CRC/sizes).
//! - Honestly returns `ModelUnavailable` for unsupported compression methods (`!= 0 && != 8`).

use crate::formats::{DocumentFormatEditor, EditingTier};
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use nexus_documents::ArchiveLimits;
use nexus_documents::zip_preview::inspect_zip_central_directory;
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::io::{Read, Write};

/// Parsed raw ZIP entry preserved intact during rebuild.
struct ZipEntryData {
    name: String,
    method: u16,
    mod_time: u16,
    mod_date: u16,
    crc: u32,
    uncompressed_size: u32,
    raw_data: Vec<u8>,
}

/// Pure-safe editor for **uncompressed (Stored / method-0)** `.docx` / `.odt` / `.xlsx` XML parts.
#[derive(Clone, Debug)]
pub struct StoredOfficeEditor {
    format_id: String,
    allowed_parts: Vec<&'static str>,
    archive_limits: ArchiveLimits,
}

impl StoredOfficeEditor {
    /// Create a stored-mode `.docx` editor (`word/document.xml`).
    pub fn docx() -> Self {
        Self {
            format_id: "docx".to_owned(),
            allowed_parts: vec!["word/document.xml"],
            archive_limits: ArchiveLimits::default(),
        }
    }

    /// Create a stored-mode `.odt` editor (`content.xml`).
    pub fn odt() -> Self {
        Self {
            format_id: "odt".to_owned(),
            allowed_parts: vec!["content.xml"],
            archive_limits: ArchiveLimits::default(),
        }
    }

    /// Create a stored-mode `.xlsx` editor (`xl/sharedStrings.xml`, `xl/worksheets/sheet1.xml`).
    pub fn xlsx() -> Self {
        Self {
            format_id: "xlsx".to_owned(),
            allowed_parts: vec!["xl/sharedStrings.xml", "xl/worksheets/sheet1.xml"],
            archive_limits: ArchiveLimits::default(),
        }
    }
}

impl DocumentFormatEditor for StoredOfficeEditor {
    fn format_id(&self) -> &str {
        &self.format_id
    }

    /// Honestly stays [`EditingTier::StructuredEdit`] only for uncompressed stored fixtures;
    /// general DEFLATE Office files remain `ReadOnly` in `format_support_registry()`.
    fn current_tier(&self) -> EditingTier {
        EditingTier::StructuredEdit
    }

    fn apply_patch(
        &self,
        original_bytes: &[u8],
        patch_json: &str,
        cancel: &CancelToken,
    ) -> NexusResult<Vec<u8>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "stored Office edit cancelled",
                false,
            ));
        }

        let (target_part, find_text, replace_text) = parse_patch_json(patch_json)?;
        if !self.allowed_parts.contains(&target_part.as_str()) {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!(
                    "part '{target_part}' is not an editable XML part for '{}'",
                    self.format_id
                ),
                false,
            ));
        }
        if find_text.is_empty() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "patch 'find' string must not be empty",
                false,
            ));
        }

        let mut entries = parse_stored_zip(original_bytes, &self.archive_limits)?;
        // Refuse macro-enabled archives rather than silently carrying or executing macros.
        for e in &entries {
            let lower = e.name.to_ascii_lowercase();
            if lower.ends_with("vbaproject.bin")
                || lower.ends_with(".js")
                || lower.contains("macros/")
            {
                return Err(NexusError::new(
                    NexusErrorCode::PermissionDenied,
                    format!(
                        "refusing to edit macro/script-bearing Office archive ('{}')",
                        e.name
                    ),
                    false,
                ));
            }
        }

        let mut found_part = false;
        let escaped_find = escape_xml(&find_text);
        let escaped_replace = escape_xml(&replace_text);

        for entry in &mut entries {
            if entry.name == target_part {
                found_part = true;
                let plain_bytes = match entry.method {
                    0 => entry.raw_data.clone(),
                    8 => {
                        let mut inflated = Vec::new();
                        let mut decoder = DeflateDecoder::new(&entry.raw_data[..])
                            .take(self.archive_limits.max_entry_bytes.saturating_add(1));
                        decoder.read_to_end(&mut inflated).map_err(|e| {
                            NexusError::new(
                                NexusErrorCode::CorruptData,
                                format!(
                                    "corrupt DEFLATE stream in Office entry '{}': {e}",
                                    entry.name
                                ),
                                false,
                            )
                        })?;
                        if (inflated.len() as u64) > self.archive_limits.max_entry_bytes {
                            return Err(NexusError::new(
                                NexusErrorCode::ResourceLimit,
                                format!(
                                    "inflated Office entry '{}' exceeds {} byte cap (zip-bomb guard)",
                                    entry.name, self.archive_limits.max_entry_bytes
                                ),
                                false,
                            ));
                        }
                        inflated
                    }
                    other => {
                        return Err(NexusError::new(
                            NexusErrorCode::ModelUnavailable,
                            format!(
                                "Office entry '{}' uses unsupported compression method {other} (only Stored/0 and DEFLATE/8 are supported)",
                                entry.name
                            ),
                            false,
                        ));
                    }
                };
                let xml = std::str::from_utf8(&plain_bytes).map_err(|_| {
                    NexusError::new(
                        NexusErrorCode::CorruptData,
                        format!("Office XML part '{}' is not valid UTF-8", entry.name),
                        false,
                    )
                })?;
                let upper = xml.to_ascii_uppercase();
                if upper.contains("<!DOCTYPE") || upper.contains("<!ENTITY") {
                    return Err(NexusError::new(
                        NexusErrorCode::CorruptData,
                        "XML DTD/ENTITY declarations are rejected (XXE protection)",
                        false,
                    ));
                }
                if !xml.contains(&escaped_find) {
                    return Err(NexusError::new(
                        NexusErrorCode::NotFound,
                        format!("target text not found in '{target_part}'"),
                        false,
                    ));
                }
                let updated = xml.replace(&escaped_find, &escaped_replace).into_bytes();
                entry.crc = crc32_ieee(&updated);
                entry.uncompressed_size = updated.len() as u32;
                entry.raw_data = if entry.method == 8 {
                    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
                    encoder.write_all(&updated).map_err(|e| {
                        NexusError::new(NexusErrorCode::Internal, e.to_string(), false)
                    })?;
                    encoder.finish().map_err(|e| {
                        NexusError::new(NexusErrorCode::Internal, e.to_string(), false)
                    })?
                } else {
                    updated
                };
            }
        }

        if !found_part {
            return Err(NexusError::new(
                NexusErrorCode::NotFound,
                format!("expected Office XML part '{target_part}' not found"),
                false,
            ));
        }

        Ok(build_stored_zip(&entries))
    }
}

/// Minimal dependency-free parser for `{"part":"...","find":"...","replace":"..."}`.
fn parse_patch_json(raw: &str) -> NexusResult<(String, String, String)> {
    let trimmed = raw.trim();
    if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "patch_json must be a JSON object with 'part', 'find', and 'replace' string fields",
            false,
        ));
    }
    let part = extract_json_string_field(trimmed, "part")?;
    let find = extract_json_string_field(trimmed, "find")?;
    let replace = extract_json_string_field(trimmed, "replace")?;
    Ok((part, find, replace))
}

fn extract_json_string_field(json: &str, key: &str) -> NexusResult<String> {
    let needle = format!("\"{key}\"");
    let key_pos = json.find(&needle).ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("missing patch field '{key}'"),
            false,
        )
    })?;
    let after_key = json[key_pos + needle.len()..].trim_start();
    let after_colon = after_key.strip_prefix(':').ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("expected ':' after field '{key}'"),
            false,
        )
    })?;
    let after_ws = after_colon.trim_start();
    let rest = after_ws.strip_prefix('"').ok_or_else(|| {
        NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("field '{key}' must be a JSON string"),
            false,
        )
    })?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => return Ok(out),
            '\\' => {
                let esc = chars.next().ok_or_else(|| {
                    NexusError::new(
                        NexusErrorCode::InvalidArgument,
                        "unterminated escape sequence in patch JSON",
                        false,
                    )
                })?;
                match esc {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    '/' => out.push('/'),
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    _ => {
                        return Err(NexusError::new(
                            NexusErrorCode::InvalidArgument,
                            format!("unsupported JSON escape '\\{esc}' in patch"),
                            false,
                        ));
                    }
                }
            }
            c => out.push(c),
        }
    }
    Err(NexusError::new(
        NexusErrorCode::InvalidArgument,
        format!("unterminated string value for field '{key}'"),
        false,
    ))
}

fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// Standard IEEE 802.3 CRC-32 checksum used by ZIP headers.
pub fn crc32_ieee(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

fn parse_stored_zip(bytes: &[u8], limits: &ArchiveLimits) -> NexusResult<Vec<ZipEntryData>> {
    if bytes.len() < 22 {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "buffer too small to be a ZIP-based Office document",
            false,
        ));
    }
    let search_start = bytes.len().saturating_sub(22 + 65_535);
    let eocd_pos = (search_start..=bytes.len() - 22)
        .rev()
        .find(|&p| &bytes[p..p + 4] == b"PK\x05\x06")
        .ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "missing ZIP EOCD signature",
                false,
            )
        })?;
    let eocd = &bytes[eocd_pos..];
    let cd_size = u32::from_le_bytes([eocd[12], eocd[13], eocd[14], eocd[15]]) as usize;
    let cd_offset = u32::from_le_bytes([eocd[16], eocd[17], eocd[18], eocd[19]]) as usize;
    if cd_offset.saturating_add(cd_size) > bytes.len() || cd_size > 8 * 1024 * 1024 {
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            "invalid ZIP central directory bounds",
            false,
        ));
    }
    let cd = &bytes[cd_offset..cd_offset + cd_size];
    // Full EC-09 validation before touching any entry payload.
    let _ = inspect_zip_central_directory(cd, limits)?;

    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 46 <= cd.len() {
        let method = u16::from_le_bytes([cd[i + 10], cd[i + 11]]);
        let mod_time = u16::from_le_bytes([cd[i + 12], cd[i + 13]]);
        let mod_date = u16::from_le_bytes([cd[i + 14], cd[i + 15]]);
        let crc = u32::from_le_bytes([cd[i + 16], cd[i + 17], cd[i + 18], cd[i + 19]]);
        let compressed =
            u32::from_le_bytes([cd[i + 20], cd[i + 21], cd[i + 22], cd[i + 23]]) as usize;
        let uncompressed_size =
            u32::from_le_bytes([cd[i + 24], cd[i + 25], cd[i + 26], cd[i + 27]]);
        let name_len = usize::from(u16::from_le_bytes([cd[i + 28], cd[i + 29]]));
        let extra_len = usize::from(u16::from_le_bytes([cd[i + 30], cd[i + 31]]));
        let comment_len = usize::from(u16::from_le_bytes([cd[i + 32], cd[i + 33]]));
        let local_offset =
            u32::from_le_bytes([cd[i + 42], cd[i + 43], cd[i + 44], cd[i + 45]]) as usize;
        let name_start = i + 46;
        let name_end = name_start + name_len;
        let next = name_end + extra_len + comment_len;
        if next > cd.len() {
            break;
        }
        let name = String::from_utf8_lossy(&cd[name_start..name_end]).into_owned();
        if local_offset.saturating_add(30) > bytes.len()
            || &bytes[local_offset..local_offset + 4] != b"PK\x03\x04"
        {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "invalid ZIP local file header",
                false,
            ));
        }
        let lh_name_len = usize::from(u16::from_le_bytes([
            bytes[local_offset + 26],
            bytes[local_offset + 27],
        ]));
        let lh_extra_len = usize::from(u16::from_le_bytes([
            bytes[local_offset + 28],
            bytes[local_offset + 29],
        ]));
        let data_start = local_offset + 30 + lh_name_len + lh_extra_len;
        let data_end = data_start.saturating_add(compressed);
        if data_end > bytes.len() {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "ZIP entry payload extends past EOF",
                false,
            ));
        }
        let mut raw_data = Vec::with_capacity(compressed);
        let _ = (&bytes[data_start..data_end])
            .take(compressed as u64)
            .read_to_end(&mut raw_data);
        out.push(ZipEntryData {
            name,
            method,
            mod_time,
            mod_date,
            crc,
            uncompressed_size,
            raw_data,
        });
        i = next;
    }
    Ok(out)
}

/// Build a valid uncompressed (Stored / method-0) ZIP archive buffer from entries.
pub fn build_stored_zip_from_parts(parts: &[(&str, &[u8])]) -> Vec<u8> {
    let entries: Vec<ZipEntryData> = parts
        .iter()
        .map(|&(name, data)| ZipEntryData {
            name: name.to_owned(),
            method: 0,
            mod_time: 0,
            mod_date: 0,
            crc: crc32_ieee(data),
            uncompressed_size: data.len() as u32,
            raw_data: data.to_vec(),
        })
        .collect();
    build_stored_zip(&entries)
}

/// Build a valid DEFLATE-compressed (method-8) ZIP archive buffer from entries (`GA-05`).
pub fn build_deflated_zip_from_parts(parts: &[(&str, &[u8])]) -> NexusResult<Vec<u8>> {
    let mut entries = Vec::with_capacity(parts.len());
    for &(name, data) in parts {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        encoder
            .write_all(data)
            .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
        let compressed = encoder
            .finish()
            .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
        entries.push(ZipEntryData {
            name: name.to_owned(),
            method: 8,
            mod_time: 0,
            mod_date: 0,
            crc: crc32_ieee(data),
            uncompressed_size: data.len() as u32,
            raw_data: compressed,
        });
    }
    Ok(build_stored_zip(&entries))
}

fn build_stored_zip(entries: &[ZipEntryData]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut cd = Vec::new();

    for entry in entries {
        let local_offset = out.len() as u32;
        let name_bytes = entry.name.as_bytes();
        let name_len = name_bytes.len() as u16;
        let crc = entry.crc;
        let comp_size = entry.raw_data.len() as u32;
        let uncomp_size = entry.uncompressed_size;

        // Local file header
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&entry.method.to_le_bytes());
        out.extend_from_slice(&entry.mod_time.to_le_bytes());
        out.extend_from_slice(&entry.mod_date.to_le_bytes());
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&comp_size.to_le_bytes());
        out.extend_from_slice(&uncomp_size.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(&entry.raw_data);

        // Central directory header
        cd.extend_from_slice(b"PK\x01\x02");
        cd.extend_from_slice(&20u16.to_le_bytes()); // version made by
        cd.extend_from_slice(&20u16.to_le_bytes()); // version needed
        cd.extend_from_slice(&0u16.to_le_bytes()); // flags
        cd.extend_from_slice(&entry.method.to_le_bytes());
        cd.extend_from_slice(&entry.mod_time.to_le_bytes());
        cd.extend_from_slice(&entry.mod_date.to_le_bytes());
        cd.extend_from_slice(&crc.to_le_bytes());
        cd.extend_from_slice(&comp_size.to_le_bytes());
        cd.extend_from_slice(&uncomp_size.to_le_bytes());
        cd.extend_from_slice(&name_len.to_le_bytes());
        cd.extend_from_slice(&0u16.to_le_bytes()); // extra len
        cd.extend_from_slice(&0u16.to_le_bytes()); // comment len
        cd.extend_from_slice(&0u16.to_le_bytes()); // disk number
        cd.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
        cd.extend_from_slice(&0u32.to_le_bytes()); // external attrs
        cd.extend_from_slice(&local_offset.to_le_bytes());
        cd.extend_from_slice(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = cd.len() as u32;
    let count = entries.len() as u16;
    out.extend_from_slice(&cd);

    // End of Central Directory (EOCD)
    out.extend_from_slice(b"PK\x05\x06");
    out.extend_from_slice(&0u16.to_le_bytes()); // disk
    out.extend_from_slice(&0u16.to_le_bytes()); // cd disk
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes()); // comment len
    out
}
