//! Opt-in local multimodal AI model pack manager with real SHA-256 verification
//! and atomic local artifact import (`Subphase 6.2.1` + `Subphase 18.2`, `ADR-007`).
//!
//! Security & licensing invariants (`NFR-LIC-01`, `FR-AI-03`, `FR-AI-07`):
//! - Zero auto-downloads and zero outbound network egress without explicit user action.
//! - Apache-2.0 / MIT weights only.
//! - Original source files imported via [`import_verified_pack_file`] are never moved or modified.
//! - Path traversal (`../`, separators, control chars) is rejected in both manifests and imports.
//! - Honest disk verification: computes actual streaming SHA-256 digests (`64 KiB` buffer) and
//!   never fabricates hashes or marks unverified/mismatched packs as `verified`.

use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

/// Streaming read/copy chunk size (`64 KiB`) keeping RAM bounded for 200–500 MB model files.
const HASH_CHUNK_BYTES: usize = 64 * 1024;

/// Maximum `SHA256SUM` manifest bytes read (`1 MiB`).
const MAX_MANIFEST_BYTES: u64 = 1024 * 1024;

/// Allowlisted extensions for verified local pack imports.
const ALLOWED_PACK_EXTENSIONS: &[&str] = &[
    "onnx",
    "safetensors",
    "json",
    "bin",
    "gguf",
    "dll",
    "so",
    "dylib",
];

/// Stable identifier for NEXUS opt-in local multimodal model packs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ModelPackId {
    /// Text & Docs semantic search pack (`bge-small-en-v1.5`, 384-dim).
    TextDocs,
    /// Visual Search pack (`SigLIP`, 768-dim images & video keyframes).
    VisualSearch,
    /// Speech & Audio pack (`whisper-tiny/base` + optional `CLAP`, 512-dim).
    SpeechAudio,
}

impl ModelPackId {
    /// Wire identifier string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TextDocs => "text_docs",
            Self::VisualSearch => "visual_search",
            Self::SpeechAudio => "speech_audio",
        }
    }

    /// Relative folder name under the models directory.
    pub const fn folder_name(self) -> &'static str {
        match self {
            Self::TextDocs => "text-docs",
            Self::VisualSearch => "visual-search",
            Self::SpeechAudio => "speech-audio",
        }
    }
}

/// Honest verification outcome derived from real on-disk SHA-256 inspection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PackVerificationStatus {
    /// No model artifact exists in `pack_dir`.
    NotInstalled,
    /// Artifact(s) exist, but no `SHA256SUM` manifest is present to verify integrity.
    Unverified,
    /// `SHA256SUM` manifest exists and at least one file is missing, invalid, or mismatched.
    ChecksumMismatch,
    /// Every file listed in `SHA256SUM` exists and matches its computed SHA-256 digest.
    Verified,
}

impl PackVerificationStatus {
    /// Canonical lowercase wire status string.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NotInstalled => "not_installed",
            Self::Unverified => "unverified",
            Self::ChecksumMismatch => "checksum_mismatch",
            Self::Verified => "verified",
        }
    }
}

/// Detailed result from [`verify_pack_checksums`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackVerificationReport {
    /// Overall pack integrity status.
    pub status: PackVerificationStatus,
    /// Filenames verified with matching SHA-256 digests.
    pub verified_files: Vec<String>,
    /// Filenames whose computed SHA-256 did not match `SHA256SUM`.
    pub mismatched_files: Vec<String>,
    /// Filenames listed in `SHA256SUM` that are missing on disk.
    pub missing_files: Vec<String>,
    /// Count of malformed or path-traversal manifest lines rejected.
    pub invalid_lines: usize,
    /// Concise human-readable verification summary.
    pub detail: String,
}

/// Pure-Rust descriptor describing an opt-in local multimodal model pack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelPackSpec {
    /// Stable pack ID (`text_docs`, `visual_search`, `speech_audio`).
    pub id: ModelPackId,
    /// Human-readable pack name.
    pub display_name: &'static str,
    /// Plain-English description of unlocked offline search capabilities.
    pub description: &'static str,
    /// Model names included in this pack.
    pub models: Vec<&'static str>,
    /// SPDX license expression (`Apache-2.0` / `MIT`).
    pub license_spdx: &'static str,
    /// Approximate on-disk pack size in bytes (informational estimate).
    pub estimated_bytes: u64,
    /// Approximate minimum free RAM recommended in bytes.
    pub min_ram_bytes: u64,
    /// Associated `NXV1` vector shard filename(s).
    pub target_shards: Vec<&'static str>,
    /// True only when at least one local model artifact file exists inside `pack_dir`.
    pub installed: bool,
    /// True when a valid 64-char SHA-256 verification stamp file (`SHA256SUM`) is present.
    pub checksum_present: bool,
    /// True **only** when every entry in `SHA256SUM` matched its real computed SHA-256 digest.
    pub checksum_verified: bool,
    /// Honest verification status string (`not_installed`, `unverified`, `checksum_mismatch`, `verified`).
    pub status: &'static str,
    /// Concise integrity summary explaining `status`.
    pub verification_detail: String,
    /// Expected local installation directory.
    pub pack_dir: PathBuf,
}

/// Resolve the default `%LOCALAPPDATA%\NEXUS\models` directory (respects `NEXUS_MODELS_DIR`).
pub fn resolve_default_models_dir() -> PathBuf {
    if let Some(override_dir) = std::env::var_os("NEXUS_MODELS_DIR")
        && !override_dir.is_empty()
    {
        return PathBuf::from(override_dir);
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA")
        && !local.is_empty()
    {
        return PathBuf::from(local).join("NEXUS").join("models");
    }
    std::env::temp_dir().join("nexus-models")
}

/// Inspect local disk honestly, verify SHA-256 checksums, and return metadata for all 3 packs.
pub fn list_model_packs(models_dir: Option<&Path>) -> Vec<ModelPackSpec> {
    let base = models_dir
        .map(Path::to_path_buf)
        .unwrap_or_else(resolve_default_models_dir);

    [
        ModelPackSpec {
            id: ModelPackId::TextDocs,
            display_name: "Text & Docs Pack",
            description: "Offline semantic search across PDFs, Markdown, OCR text, transcripts, and code.",
            models: vec!["bge-small-en-v1.5 (i8)"],
            license_spdx: "MIT",
            estimated_bytes: 135 * 1024 * 1024,
            min_ram_bytes: 512 * 1024 * 1024,
            target_shards: vec!["text_semantic.nxv1"],
            installed: false,
            checksum_present: false,
            checksum_verified: false,
            status: "not_installed",
            verification_detail: "Not installed".to_owned(),
            pack_dir: base.join(ModelPackId::TextDocs.folder_name()),
        },
        ModelPackSpec {
            id: ModelPackId::VisualSearch,
            display_name: "Visual Search Pack",
            description: "Offline natural-language search across photos and video keyframes (e.g. 'red car', 'puppy').",
            models: vec!["siglip-base-patch16-224 (i8)"],
            license_spdx: "Apache-2.0",
            estimated_bytes: 420 * 1024 * 1024,
            min_ram_bytes: 1024 * 1024 * 1024,
            target_shards: vec!["visual_semantic.nxv1"],
            installed: false,
            checksum_present: false,
            checksum_verified: false,
            status: "not_installed",
            verification_detail: "Not installed".to_owned(),
            pack_dir: base.join(ModelPackId::VisualSearch.folder_name()),
        },
        ModelPackSpec {
            id: ModelPackId::SpeechAudio,
            display_name: "Speech & Audio Pack",
            description: "Offline spoken-word transcripts (whisper) and optional non-speech audio events (CLAP).",
            models: vec!["whisper-tiny/base", "clap-htsat-unfused (optional)"],
            license_spdx: "MIT AND Apache-2.0",
            estimated_bytes: 340 * 1024 * 1024,
            min_ram_bytes: 1024 * 1024 * 1024,
            target_shards: vec!["text_semantic.nxv1", "audio_event.nxv1"],
            installed: false,
            checksum_present: false,
            checksum_verified: false,
            status: "not_installed",
            verification_detail: "Not installed".to_owned(),
            pack_dir: base.join(ModelPackId::SpeechAudio.folder_name()),
        },
    ]
    .into_iter()
    .map(|mut pack| {
        let installed = has_model_artifact(&pack.pack_dir);
        let manifest_path = pack.pack_dir.join("SHA256SUM");
        let checksum_present = has_valid_sha256_file(&manifest_path);
        let report = verify_pack_checksums(&pack.pack_dir);
        pack.installed = installed;
        pack.checksum_present = checksum_present;
        pack.checksum_verified = report.status == PackVerificationStatus::Verified;
        pack.status = report.status.as_str();
        pack.verification_detail = report.detail;
        pack
    })
    .collect()
}

/// Compute lowercase SHA-256 hex digest of a file using bounded `64 KiB` streaming reads.
pub fn compute_file_sha256_hex(path: &Path) -> NexusResult<String> {
    let mut file = File::open(path).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("failed to open '{}' for hashing: {e}", path.display()),
            false,
        )
    })?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; HASH_CHUNK_BYTES];
    loop {
        let n = file.read(&mut buf).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("failed to read '{}' for hashing: {e}", path.display()),
                false,
            )
        })?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(bytes_to_lower_hex(&hasher.finalize()))
}

/// Parse a `SHA256SUM` manifest into `(entries, invalid_line_count)`.
///
/// Accepts `<64-hex>  <filename>` or `<64-hex> *<filename>`. Rejects absolute paths,
/// separators (`/`, `\`), `..`, and control characters.
pub fn parse_sha256sum_manifest(raw: &str) -> (Vec<(String, String)>, usize) {
    let mut entries = Vec::new();
    let mut invalid = 0usize;
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.splitn(2, char::is_whitespace);
        let Some(hex_raw) = parts.next() else {
            invalid += 1;
            continue;
        };
        let Some(name_raw) = parts.next() else {
            invalid += 1;
            continue;
        };
        let hex = hex_raw.trim().to_ascii_lowercase();
        let name = name_raw.trim().trim_start_matches('*').trim();
        if !is_valid_sha256_hex(&hex) || !is_safe_pack_filename(name) {
            invalid += 1;
            continue;
        }
        entries.push((hex, name.to_owned()));
    }
    (entries, invalid)
}

/// Verify actual streaming SHA-256 digests for all files listed in `<pack_dir>/SHA256SUM`.
pub fn verify_pack_checksums(pack_dir: &Path) -> PackVerificationReport {
    let installed = has_model_artifact(pack_dir);
    let manifest_path = pack_dir.join("SHA256SUM");

    if !installed {
        return PackVerificationReport {
            status: PackVerificationStatus::NotInstalled,
            verified_files: Vec::new(),
            mismatched_files: Vec::new(),
            missing_files: Vec::new(),
            invalid_lines: 0,
            detail: "Not installed".to_owned(),
        };
    }

    let meta = match fs::metadata(&manifest_path) {
        Ok(m) if m.is_file() && m.len() <= MAX_MANIFEST_BYTES => m,
        Ok(_) => {
            return PackVerificationReport {
                status: PackVerificationStatus::ChecksumMismatch,
                verified_files: Vec::new(),
                mismatched_files: Vec::new(),
                missing_files: Vec::new(),
                invalid_lines: 1,
                detail: "SHA256SUM manifest exceeds safe size cap or is not a file".to_owned(),
            };
        }
        Err(_) => {
            return PackVerificationReport {
                status: PackVerificationStatus::Unverified,
                verified_files: Vec::new(),
                mismatched_files: Vec::new(),
                missing_files: Vec::new(),
                invalid_lines: 0,
                detail: "Artifact present without SHA256SUM manifest (unverified)".to_owned(),
            };
        }
    };
    let _ = meta;

    let raw = match fs::read_to_string(&manifest_path) {
        Ok(s) => s,
        Err(e) => {
            return PackVerificationReport {
                status: PackVerificationStatus::ChecksumMismatch,
                verified_files: Vec::new(),
                mismatched_files: Vec::new(),
                missing_files: Vec::new(),
                invalid_lines: 1,
                detail: format!("Failed to read SHA256SUM: {e}"),
            };
        }
    };

    let (entries, invalid_lines) = parse_sha256sum_manifest(&raw);
    if entries.is_empty() {
        return PackVerificationReport {
            status: PackVerificationStatus::ChecksumMismatch,
            verified_files: Vec::new(),
            mismatched_files: Vec::new(),
            missing_files: Vec::new(),
            invalid_lines: invalid_lines.max(1),
            detail: "SHA256SUM contains zero valid entries".to_owned(),
        };
    }

    let mut verified_files = Vec::new();
    let mut mismatched_files = Vec::new();
    let mut missing_files = Vec::new();

    for (expected_hex, filename) in entries {
        let target = pack_dir.join(&filename);
        if !target.is_file() {
            missing_files.push(filename);
            continue;
        }
        match compute_file_sha256_hex(&target) {
            Ok(actual_hex) if ct_eq_bytes(actual_hex.as_bytes(), expected_hex.as_bytes()) => {
                verified_files.push(filename);
            }
            Ok(_) | Err(_) => {
                mismatched_files.push(filename);
            }
        }
    }

    if invalid_lines > 0 || !mismatched_files.is_empty() || !missing_files.is_empty() {
        let detail = format!(
            "Verification failed ({} verified, {} mismatched, {} missing, {} invalid)",
            verified_files.len(),
            mismatched_files.len(),
            missing_files.len(),
            invalid_lines
        );
        PackVerificationReport {
            status: PackVerificationStatus::ChecksumMismatch,
            verified_files,
            mismatched_files,
            missing_files,
            invalid_lines,
            detail,
        }
    } else {
        let detail = format!("Verified {} file(s) via SHA-256", verified_files.len());
        PackVerificationReport {
            status: PackVerificationStatus::Verified,
            verified_files,
            mismatched_files,
            missing_files,
            invalid_lines: 0,
            detail,
        }
    }
}

/// Safely copy a user-selected local model/runtime artifact into `pack_dir`, verifying its
/// streaming SHA-256 digest **before** atomically installing it and updating `SHA256SUM`.
///
/// Never moves or modifies `source_path`, and deletes temporary bytes on any mismatch or error.
pub fn import_verified_pack_file(
    pack_dir: &Path,
    dest_filename: &str,
    source_path: &Path,
    expected_sha256_hex: &str,
) -> NexusResult<PathBuf> {
    if !is_safe_pack_filename(dest_filename) {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid or unsafe pack filename '{dest_filename}'"),
            false,
        ));
    }
    let ext = Path::new(dest_filename)
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();
    if !ALLOWED_PACK_EXTENSIONS.contains(&ext.as_str()) {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("unsupported pack artifact extension '.{ext}'"),
            false,
        ));
    }
    let expected = expected_sha256_hex.trim().to_ascii_lowercase();
    if !is_valid_sha256_hex(&expected) {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "expected SHA-256 must be a 64-character hexadecimal string",
            false,
        ));
    }
    if !source_path.is_file() {
        return Err(NexusError::new(
            NexusErrorCode::NotFound,
            format!("source artifact '{}' not found", source_path.display()),
            false,
        ));
    }

    fs::create_dir_all(pack_dir).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("failed to create pack dir '{}': {e}", pack_dir.display()),
            false,
        )
    })?;

    let tmp_path = pack_dir.join(format!(".import-{dest_filename}.tmp"));
    let final_path = pack_dir.join(dest_filename);

    let copy_res = (|| -> NexusResult<String> {
        let mut src = File::open(source_path).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("failed to open source '{}': {e}", source_path.display()),
                false,
            )
        })?;
        let mut dst = File::create(&tmp_path).map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("failed to create temp file '{}': {e}", tmp_path.display()),
                false,
            )
        })?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; HASH_CHUNK_BYTES];
        loop {
            let n = src.read(&mut buf).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("failed reading source artifact: {e}"),
                    false,
                )
            })?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
            dst.write_all(&buf[..n]).map_err(|e| {
                NexusError::new(
                    NexusErrorCode::Internal,
                    format!("failed writing temp artifact: {e}"),
                    false,
                )
            })?;
        }
        dst.sync_all().map_err(|e| {
            NexusError::new(
                NexusErrorCode::Internal,
                format!("failed syncing temp artifact: {e}"),
                false,
            )
        })?;
        Ok(bytes_to_lower_hex(&hasher.finalize()))
    })();

    let actual = match copy_res {
        Ok(hex) => hex,
        Err(e) => {
            let _ = fs::remove_file(&tmp_path);
            return Err(e);
        }
    };

    if !ct_eq_bytes(actual.as_bytes(), expected.as_bytes()) {
        let _ = fs::remove_file(&tmp_path);
        return Err(NexusError::new(
            NexusErrorCode::CorruptData,
            format!(
                "SHA-256 checksum mismatch for '{dest_filename}' (expected {expected}, got {actual})"
            ),
            false,
        ));
    }

    fs::rename(&tmp_path, &final_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        NexusError::new(
            NexusErrorCode::Internal,
            format!(
                "failed to atomically install '{}': {e}",
                final_path.display()
            ),
            false,
        )
    })?;

    upsert_manifest_entry(&pack_dir.join("SHA256SUM"), dest_filename, &actual)?;
    Ok(final_path)
}

fn upsert_manifest_entry(
    manifest_path: &Path,
    filename: &str,
    sha256_hex: &str,
) -> NexusResult<()> {
    let mut map: BTreeMap<String, String> = BTreeMap::new();
    if let Ok(raw) = fs::read_to_string(manifest_path) {
        let (entries, _) = parse_sha256sum_manifest(&raw);
        for (hex, name) in entries {
            map.insert(name, hex);
        }
    }
    map.insert(filename.to_owned(), sha256_hex.to_owned());

    let mut content = String::new();
    for (name, hex) in map {
        content.push_str(&hex);
        content.push_str("  ");
        content.push_str(&name);
        content.push('\n');
    }

    let tmp = manifest_path.with_extension("tmp");
    fs::write(&tmp, content.as_bytes()).map_err(|e| {
        NexusError::new(
            NexusErrorCode::Internal,
            format!("failed to write SHA256SUM temp file: {e}"),
            false,
        )
    })?;
    fs::rename(&tmp, manifest_path).map_err(|e| {
        let _ = fs::remove_file(&tmp);
        NexusError::new(
            NexusErrorCode::Internal,
            format!("failed to update SHA256SUM: {e}"),
            false,
        )
    })
}

fn has_model_artifact(dir: &Path) -> bool {
    let Ok(entries) = fs::read_dir(dir) else {
        return false;
    };
    entries.flatten().any(|entry| {
        let path = entry.path();
        if !path.is_file() {
            return false;
        }
        matches!(
            path.extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase)
                .as_deref(),
            Some("onnx" | "safetensors" | "bin" | "gguf")
        )
    })
}

fn has_valid_sha256_file(path: &Path) -> bool {
    let Ok(raw) = fs::read_to_string(path) else {
        return false;
    };
    let (entries, _) = parse_sha256sum_manifest(&raw);
    !entries.is_empty()
}

fn is_valid_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_safe_pack_filename(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains(':')
        && !name.chars().any(char::is_control)
        && Path::new(name).file_name().and_then(|n| n.to_str()) == Some(name)
}

fn ct_eq_bytes(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn bytes_to_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        out.push(HEX[(b >> 4) as usize] as char);
        out.push(HEX[(b & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("nexus_packs_{tag}_{nanos}"))
    }

    #[test]
    fn list_model_packs_verifies_real_sha256_and_flags_unverified_or_mismatch() {
        let dir = temp_dir("verify");
        let initial = list_model_packs(Some(&dir));
        assert_eq!(initial.len(), 3);
        assert!(
            initial
                .iter()
                .all(|p| { !p.installed && !p.checksum_verified && p.status == "not_installed" })
        );

        let visual_dir = dir.join("visual-search");
        fs::create_dir_all(&visual_dir).unwrap();
        let artifact = visual_dir.join("vision_model_int8.onnx");
        fs::write(&artifact, b"verified-model-payload").unwrap();

        // 1. Artifact without SHA256SUM is honestly reported as unverified.
        let unverified = list_model_packs(Some(&dir))
            .into_iter()
            .find(|p| p.id == ModelPackId::VisualSearch)
            .unwrap();
        assert!(unverified.installed);
        assert!(!unverified.checksum_present);
        assert!(!unverified.checksum_verified);
        assert_eq!(unverified.status, "unverified");

        // 2. Wrong SHA256SUM digest is caught as checksum_mismatch.
        fs::write(
            visual_dir.join("SHA256SUM"),
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  vision_model_int8.onnx\n",
        )
        .unwrap();
        let bad = list_model_packs(Some(&dir))
            .into_iter()
            .find(|p| p.id == ModelPackId::VisualSearch)
            .unwrap();
        assert!(bad.installed);
        assert!(bad.checksum_present);
        assert!(!bad.checksum_verified);
        assert_eq!(bad.status, "checksum_mismatch");

        // 3. Real matching digest passes verification cleanly.
        let real_hash = compute_file_sha256_hex(&artifact).unwrap();
        fs::write(
            visual_dir.join("SHA256SUM"),
            format!("{real_hash}  vision_model_int8.onnx\n"),
        )
        .unwrap();
        let ok = list_model_packs(Some(&dir))
            .into_iter()
            .find(|p| p.id == ModelPackId::VisualSearch)
            .unwrap();
        assert!(ok.installed);
        assert!(ok.checksum_present);
        assert!(ok.checksum_verified);
        assert_eq!(ok.status, "verified");

        // 4. Tampering with file bytes invalidates verification immediately.
        fs::write(&artifact, b"tampered-bytes").unwrap();
        let tampered = verify_pack_checksums(&visual_dir);
        assert_eq!(tampered.status, PackVerificationStatus::ChecksumMismatch);
        assert_eq!(tampered.mismatched_files, vec!["vision_model_int8.onnx"]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn manifest_parser_rejects_path_traversal_and_missing_files() {
        let dir = temp_dir("traversal");
        fs::create_dir_all(&dir).unwrap();
        let valid_hex = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
        let (entries, invalid) = parse_sha256sum_manifest(&format!(
            "{valid_hex}  ../evil.onnx\n{valid_hex}  sub/bad.onnx\n{valid_hex} *good.onnx\n"
        ));
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].1, "good.onnx");
        assert_eq!(invalid, 2);

        fs::write(dir.join("other.onnx"), b"x").unwrap();
        fs::write(
            dir.join("SHA256SUM"),
            format!("{valid_hex}  missing.onnx\n"),
        )
        .unwrap();
        let report = verify_pack_checksums(&dir);
        assert_eq!(report.status, PackVerificationStatus::ChecksumMismatch);
        assert_eq!(report.missing_files, vec!["missing.onnx"]);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_verified_pack_file_copies_atomically_and_rejects_mismatch_or_traversal() {
        let dir = temp_dir("import");
        let src_dir = dir.join("downloads");
        let pack_dir = dir.join("visual-search");
        fs::create_dir_all(&src_dir).unwrap();

        let source = src_dir.join("model.onnx");
        fs::write(&source, b"authentic-siglip-onnx").unwrap();
        let expected_hash = compute_file_sha256_hex(&source).unwrap();

        // Reject traversal filename.
        assert_eq!(
            import_verified_pack_file(&pack_dir, "../escape.onnx", &source, &expected_hash)
                .unwrap_err()
                .code,
            NexusErrorCode::InvalidArgument
        );

        // Reject checksum mismatch and leave zero leftover .tmp files.
        let wrong_hash = "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff";
        assert_eq!(
            import_verified_pack_file(&pack_dir, "vision_model_int8.onnx", &source, wrong_hash)
                .unwrap_err()
                .code,
            NexusErrorCode::CorruptData
        );
        assert!(!pack_dir.join(".import-vision_model_int8.onnx.tmp").exists());
        assert!(!pack_dir.join("vision_model_int8.onnx").exists());

        // Succeed with matching SHA-256, keeping source intact and updating SHA256SUM.
        let installed =
            import_verified_pack_file(&pack_dir, "vision_model_int8.onnx", &source, &expected_hash)
                .unwrap();
        assert!(installed.is_file());
        assert!(source.is_file());
        assert_eq!(fs::read(&source).unwrap(), b"authentic-siglip-onnx");
        let report = verify_pack_checksums(&pack_dir);
        assert_eq!(report.status, PackVerificationStatus::Verified);
        assert_eq!(report.verified_files, vec!["vision_model_int8.onnx"]);

        let _ = fs::remove_dir_all(&dir);
    }
}
