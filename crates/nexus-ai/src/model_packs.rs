//! Opt-in local multimodal AI model pack manager (`Subphase 6.2.1`).
//!
//! Security & licensing invariants (`NFR-LIC-01`, `FR-AI-03`):
//! - Zero auto-downloads without explicit user action.
//! - Apache-2.0 / MIT weights only.
//! - Honest disk presence inspection: never marks uninstalled packs as available,
//!   and never fabricates SHA-256 digests.

use std::path::{Path, PathBuf};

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
    /// Honest status string (`installed`, `not_installed`).
    pub status: &'static str,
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

/// Inspect local disk honestly and return metadata for all 3 opt-in local model packs.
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
            status: "not_installed",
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
            status: "not_installed",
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
            status: "not_installed",
            pack_dir: base.join(ModelPackId::SpeechAudio.folder_name()),
        },
    ]
    .into_iter()
    .map(|mut pack| {
        let installed = has_model_artifact(&pack.pack_dir);
        let checksum_present = has_valid_sha256_file(&pack.pack_dir.join("SHA256SUM"));
        pack.installed = installed;
        pack.checksum_present = checksum_present;
        pack.status = if installed {
            "installed"
        } else {
            "not_installed"
        };
        pack
    })
    .collect()
}

fn has_model_artifact(dir: &Path) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else {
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
    let Ok(raw) = std::fs::read_to_string(path) else {
        return false;
    };
    raw.lines().any(|line| {
        line.split_whitespace()
            .next()
            .is_some_and(|hex| hex.len() == 64 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn list_model_packs_reports_not_installed_honestly_and_detects_local_artifact() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("nexus_packs_test_{nanos}"));

        let initial = list_model_packs(Some(&dir));
        assert_eq!(initial.len(), 3);
        assert!(
            initial
                .iter()
                .all(|p| !p.installed && p.status == "not_installed")
        );

        let visual_dir = dir.join("visual-search");
        std::fs::create_dir_all(&visual_dir).unwrap();
        std::fs::write(visual_dir.join("siglip.onnx"), b"stub-bytes").unwrap();
        std::fs::write(
            visual_dir.join("SHA256SUM"),
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef  siglip.onnx\n",
        )
        .unwrap();

        let after = list_model_packs(Some(&dir));
        let visual = after
            .iter()
            .find(|p| p.id == ModelPackId::VisualSearch)
            .unwrap();
        assert!(visual.installed);
        assert!(visual.checksum_present);
        assert_eq!(visual.status, "installed");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
