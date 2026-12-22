//! Format-specific safe extractors for plain text, Markdown, CSV, and TSV.

use nexus_domain::CitationLocator;
use nexus_kernel::CancelToken;
use sha2::{Digest, Sha256};

/// Heading extracted from a Markdown outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HeadingEntry {
    /// ATX heading depth (`1`..=`6`).
    pub level: u8,
    /// Heading label text (untrusted).
    pub text: String,
    /// 1-based line number.
    pub line: u32,
}

/// Non-fatal security or truncation warning surfaced during extraction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentWarning {
    /// CSV/TSV cell starts with spreadsheet formula character (`=`, `+`, `-`, `@`).
    FormulaInjectionRisk {
        /// 1-based row number.
        row: u32,
    },
    /// File exceeded configured byte cap and was truncated safely.
    TruncatedSizeCap,
    /// Document exceeded configured chunk cap and stopped safely.
    TruncatedChunkCap,
}

/// Citation-anchored chunk derived from untrusted document content.
#[derive(Clone, Debug, PartialEq)]
pub struct ExtractedChunk {
    /// Modality (`text`).
    pub modality: &'static str,
    /// Exact 1-based inclusive line span.
    pub locator: CitationLocator,
    /// Untrusted chunk text.
    pub text: String,
    /// Deterministic 16-byte SHA-256 prefix anchoring the excerpt.
    pub span_hash: [u8; 16],
    /// Mandatory prompt-injection firewall marker (`FR-AI-07`).
    pub untrusted: bool,
}

/// Compute deterministic 16-byte SHA-256 prefix for citation provenance.
pub fn compute_span_hash(text: &str) -> [u8; 16] {
    let digest = Sha256::digest(text.as_bytes());
    let mut out = [0u8; 16];
    out.copy_from_slice(&digest[..16]);
    out
}

/// Check whether a raw buffer appears to be binary (contains NUL byte).
pub fn looks_binary(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(8192)];
    sample.contains(&0)
}

/// Extract Markdown YAML frontmatter flag and ATX headings (ignoring fenced code blocks).
pub fn extract_markdown_structure(text: &str) -> (bool, Vec<HeadingEntry>) {
    let lines: Vec<&str> = text.lines().collect();
    let has_frontmatter = lines.first().copied() == Some("---")
        && lines
            .iter()
            .skip(1)
            .take(64)
            .any(|l| *l == "---" || *l == "...");

    let mut headings = Vec::new();
    let mut in_fence = false;
    let mut fence_char = '\0';

    for (idx, raw) in lines.iter().enumerate() {
        let trimmed = raw.trim_start();
        if (trimmed.starts_with("```") || trimmed.starts_with("~~~"))
            && let Some(ch) = trimmed.chars().next()
        {
            if !in_fence {
                in_fence = true;
                fence_char = ch;
            } else if ch == fence_char {
                in_fence = false;
            }
            continue;
        }
        if in_fence {
            continue;
        }
        let hashes = trimmed.chars().take_while(|&c| c == '#').count();
        if (1..=6).contains(&hashes) {
            let rest = &trimmed[hashes..];
            if rest.starts_with(' ') || rest.starts_with('\t') {
                headings.push(HeadingEntry {
                    level: hashes as u8,
                    text: rest.trim().to_string(),
                    line: (idx + 1) as u32,
                });
            }
        }
    }
    (has_frontmatter, headings)
}

/// Count CSV/TSV rows and flag potential formula-injection cells (`=`, `+`, `-`, `@`).
pub fn inspect_delimited(text: &str, delimiter: char) -> (usize, Vec<DocumentWarning>) {
    let mut rows = 0usize;
    let mut warnings = Vec::new();
    for (idx, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        rows += 1;
        let risky = line.split(delimiter).any(|cell| {
            let c = cell.trim().trim_start_matches('"');
            c.starts_with('=') || c.starts_with('+') || c.starts_with('-') || c.starts_with('@')
        });
        if risky && warnings.len() < 32 {
            warnings.push(DocumentWarning::FormulaInjectionRisk {
                row: (idx + 1) as u32,
            });
        }
    }
    (rows, warnings)
}

/// Chunk text strictly along line boundaries (UTF-8 safe) with accurate 1-based `LineRange`s.
pub fn chunk_lines(
    text: &str,
    max_chunk_chars: usize,
    max_chunks: usize,
    overlap_lines: usize,
    cancel: &CancelToken,
) -> (Vec<ExtractedChunk>, bool, bool) {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() {
        return (Vec::new(), false, false);
    }
    let char_cap = max_chunk_chars.max(64);
    let mut chunks = Vec::new();
    let mut i = 0usize;

    while i < lines.len() {
        if cancel.is_cancelled() {
            return (chunks, true, false);
        }
        if chunks.len() >= max_chunks {
            return (chunks, false, true);
        }
        let start_idx = i;
        let mut buf = String::new();
        while i < lines.len() {
            let line = lines[i];
            let add_len = line.chars().count() + usize::from(!buf.is_empty());
            if !buf.is_empty() && buf.chars().count() + add_len > char_cap {
                break;
            }
            if !buf.is_empty() {
                buf.push('\n');
            }
            // Guarantee single ultra-long line stays char-boundary capped.
            if line.chars().count() > char_cap && buf.is_empty() {
                buf.extend(line.chars().take(char_cap));
                i += 1;
                break;
            }
            buf.push_str(line);
            i += 1;
        }
        let end_idx = i.max(start_idx + 1);
        let span_hash = compute_span_hash(&buf);
        chunks.push(ExtractedChunk {
            modality: "text",
            locator: CitationLocator::LineRange {
                start: (start_idx + 1) as u32,
                end: end_idx as u32,
            },
            text: buf,
            span_hash,
            untrusted: true,
        });
        if i < lines.len() && overlap_lines > 0 {
            let step_back = overlap_lines.min(end_idx - start_idx - 1);
            i -= step_back;
        }
    }
    (chunks, false, false)
}
