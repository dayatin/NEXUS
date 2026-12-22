//! Perceptual image similarity clustering, provenance-backed scene indexing, and
//! runtime-probed local Whisper CLI STT adapter (`S4-P4.3-02`).
//!
//! Security & licensing invariants:
//! - Zero GPL FFmpeg (`libx264`/`libx265`), zero `libfdk_aac`, zero new dependencies.
//! - Zero shell invocation; strict language/path checks; all transcripts tagged `untrusted = true`.
//! - Honest `ModelUnavailable` when `whisper-cli` or model weights are absent (`ENV-05`).

use crate::algorithms::{detect_scene_boundaries, hamming_distance};
use crate::providers::{Transcriber, TranscriptSegment};
use nexus_domain::CitationLocator;
use nexus_kernel::{CancelToken, FileId, NexusError, NexusErrorCode, NexusResult};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Hard cap on captured STT stdout (16 MiB).
pub const MAX_STT_OUTPUT_BYTES: usize = 16 * 1024 * 1024;

/// Default maximum pairwise clustering cap preventing unbounded $O(n^2)$ spikes.
pub const DEFAULT_MAX_SIMILARITY_ITEMS: usize = 10_000;

/// Group of perceptually similar images sharing `dHash` Hamming distance `<= max_hamming`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimilarImageGroup {
    /// Representative anchor image ID (smallest canonical `FileId` in group).
    pub anchor_id: FileId,
    /// All grouped image IDs ordered ascending.
    pub members: Vec<FileId>,
    /// Maximum pairwise distance observed between `anchor_id` and group members.
    pub max_distance: u32,
}

/// Group perceptually similar images deterministically using bounded union-find over `dHash`.
pub fn find_similar_images(
    items: &[(FileId, u64)],
    max_hamming: u32,
    max_items: usize,
) -> NexusResult<Vec<SimilarImageGroup>> {
    if items.len() > max_items {
        return Err(NexusError::new(
            NexusErrorCode::ResourceLimit,
            format!(
                "image similarity batch {} exceeds safety cap {max_items}",
                items.len()
            ),
            false,
        ));
    }
    if items.len() < 2 {
        return Ok(Vec::new());
    }

    let n = items.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn find(parent: &mut [usize], mut x: usize) -> usize {
        while parent[x] != x {
            parent[x] = parent[parent[x]];
            x = parent[x];
        }
        x
    }
    for i in 0..n {
        for j in (i + 1)..n {
            if hamming_distance(items[i].1, items[j].1) <= max_hamming {
                let ri = find(&mut parent, i);
                let rj = find(&mut parent, j);
                if ri != rj {
                    parent[rj] = ri;
                }
            }
        }
    }

    let mut buckets: std::collections::BTreeMap<usize, Vec<(FileId, u64)>> =
        std::collections::BTreeMap::new();
    for (idx, &(fid, hash)) in items.iter().enumerate() {
        let root = find(&mut parent, idx);
        buckets.entry(root).or_default().push((fid, hash));
    }

    let mut groups = Vec::new();
    for (_, mut members) in buckets {
        if members.len() < 2 {
            continue;
        }
        members.sort_by_key(|(id, _)| id.0);
        let (anchor_id, anchor_hash) = members[0];
        let max_distance = members
            .iter()
            .map(|(_, h)| hamming_distance(anchor_hash, *h))
            .max()
            .unwrap_or(0);
        groups.push(SimilarImageGroup {
            anchor_id,
            members: members.into_iter().map(|(id, _)| id).collect(),
            max_distance,
        });
    }
    groups.sort_by_key(|g| g.anchor_id.0);
    Ok(groups)
}

/// Provenance-anchored video scene segment linking back to canonical `FileId`.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneIndexEntry {
    /// Owning video file ID.
    pub file_id: FileId,
    /// Zero-based sequential scene number.
    pub scene_index: usize,
    /// Exact verifiable `TimestampMs` citation locator.
    pub locator: CitationLocator,
    /// Scene duration in milliseconds.
    pub duration_ms: u64,
}

/// Build provenance-anchored scene index entries from frame timestamps and mean luma series.
pub fn build_scene_index(
    file_id: FileId,
    frame_timestamps_ms: &[u64],
    frame_luma_means: &[f32],
    delta_threshold: f32,
) -> NexusResult<Vec<SceneIndexEntry>> {
    let locators = detect_scene_boundaries(frame_timestamps_ms, frame_luma_means, delta_threshold)?;
    Ok(locators
        .into_iter()
        .enumerate()
        .map(|(scene_index, locator)| {
            let duration_ms = match locator {
                CitationLocator::TimestampMs { start_ms, end_ms } => {
                    end_ms.saturating_sub(start_ms)
                }
                _ => 0,
            };
            SceneIndexEntry {
                file_id,
                scene_index,
                locator,
                duration_ms,
            }
        })
        .collect())
}

/// Parse timestamped Whisper/SRT text lines into `untrusted = true` [`TranscriptSegment`]s.
pub fn parse_whisper_srt(srt: &str) -> Vec<TranscriptSegment> {
    let mut segments = Vec::new();
    let mut lines = srt.lines().peekable();
    while let Some(line) = lines.next() {
        let trimmed = line.trim();
        if let Some((start_s, end_s)) = trimmed.split_once("-->")
            && let (Some(start_ms), Some(end_ms)) = (parse_srt_ms(start_s), parse_srt_ms(end_s))
        {
            let mut text_lines = Vec::new();
            while let Some(&next) = lines.peek() {
                if next.trim().is_empty() {
                    lines.next();
                    break;
                }
                text_lines.push(next.trim());
                lines.next();
            }
            let text = text_lines.join(" ");
            if !text.is_empty() {
                segments.push(TranscriptSegment {
                    start_ms,
                    end_ms: end_ms.max(start_ms),
                    text,
                    // Plain SRT output lacks token logprobs; report 0.0 honestly.
                    confidence: 0.0,
                    untrusted: true,
                });
            }
        }
    }
    segments
}

fn parse_srt_ms(raw: &str) -> Option<u64> {
    let s = raw.trim().replace(',', ".");
    let mut parts = s.split(':');
    let h: u64 = parts.next()?.parse().ok()?;
    let m: u64 = parts.next()?.parse().ok()?;
    let sec_part = parts.next()?;
    let (sec_str, ms_str) = sec_part.split_once('.').unwrap_or((sec_part, "0"));
    let sec: u64 = sec_str.parse().ok()?;
    let mut ms_norm = ms_str.chars().take(3).collect::<String>();
    while ms_norm.len() < 3 {
        ms_norm.push('0');
    }
    let ms: u64 = ms_norm.parse().ok()?;
    Some(((h * 3_600) + (m * 60) + sec) * 1_000 + ms)
}

/// Sanitize a Whisper language tag (`en`, `auto`, `fr`, etc.) to prevent flag injection.
pub fn sanitize_stt_language(lang: &str) -> NexusResult<String> {
    let trimmed = lang.trim();
    if trimmed.is_empty()
        || trimmed.starts_with('-')
        || trimmed.len() > 16
        || !trimmed
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!("invalid STT language tag: '{lang}'"),
            false,
        ));
    }
    Ok(trimmed.to_owned())
}

/// Runtime-probed local `whisper.cpp` CLI adapter (MIT/Unlicense; never bundled or auto-downloaded).
#[derive(Clone, Debug)]
pub struct CliWhisperTranscriber {
    /// Executable name or path (`whisper-cli` by default).
    pub binary: String,
    /// Optional explicit path to a user-provided GGML/GGUF Whisper model file.
    pub model_path: Option<PathBuf>,
}

impl Default for CliWhisperTranscriber {
    fn default() -> Self {
        Self {
            binary: "whisper-cli".to_owned(),
            model_path: None,
        }
    }
}

impl CliWhisperTranscriber {
    /// Check whether both the configured executable and model file exist locally.
    pub fn is_available(&self) -> bool {
        let Some(model) = &self.model_path else {
            return false;
        };
        if !model.is_file() {
            return false;
        }
        Command::new(&self.binary)
            .arg("--help")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}

impl Transcriber for CliWhisperTranscriber {
    fn transcribe(
        &self,
        path: &Path,
        language: Option<&str>,
        cancel: &CancelToken,
    ) -> NexusResult<Vec<TranscriptSegment>> {
        if cancel.is_cancelled() {
            return Err(NexusError::new(
                NexusErrorCode::Cancelled,
                "transcription cancelled",
                false,
            ));
        }
        let lang = match language {
            Some(l) => Some(sanitize_stt_language(l)?),
            None => None,
        };
        let Some(model) = &self.model_path else {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                "no local Whisper model file configured (user opt-in required; zero silent downloads)",
                false,
            ));
        };
        if !model.is_file() || !self.is_available() {
            return Err(NexusError::new(
                NexusErrorCode::ModelUnavailable,
                format!(
                    "'{}' or model '{}' unavailable (ENV-05)",
                    self.binary,
                    model.display()
                ),
                false,
            ));
        }

        let mut cmd = Command::new(&self.binary);
        cmd.arg("-m").arg(model).arg("-f").arg(path).arg("-osrt");
        if let Some(l) = lang {
            cmd.args(["-l", &l]);
        }
        let mut child = cmd
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| {
                NexusError::new(
                    NexusErrorCode::ModelUnavailable,
                    format!("cannot spawn '{}': {e}", self.binary),
                    false,
                )
            })?;

        let mut buf = Vec::new();
        if let Some(stdout) = child.stdout.take() {
            stdout
                .take(MAX_STT_OUTPUT_BYTES as u64)
                .read_to_end(&mut buf)
                .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
        }
        let status = child
            .wait()
            .map_err(|e| NexusError::new(NexusErrorCode::Internal, e.to_string(), false))?;
        if !status.success() {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                format!("'{}' exited with status {status}", self.binary),
                false,
            ));
        }
        let text = String::from_utf8_lossy(&buf);
        Ok(parse_whisper_srt(&text))
    }
}
