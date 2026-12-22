//! Safe UTF-8 Plain Text and Markdown editor preserving BOM, line endings & frontmatter.

use crate::session::EditSession;
use nexus_documents::looks_binary;
use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

/// UTF-8 byte order mark.
const UTF8_BOM: &[u8; 3] = b"\xEF\xBB\xBF";

/// Detected line-ending convention of a text document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    /// Unix `\n`.
    Lf,
    /// Windows `\r\n`.
    CrLf,
    /// Mixed `\r\n` and `\n` (rewritten using `\n` on line-level mutation).
    Mixed,
}

impl LineEnding {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Lf | Self::Mixed => "\n",
            Self::CrLf => "\r\n",
        }
    }
}

/// Detected encoding/formatting metadata preserved across saves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextFormatMeta {
    /// Whether the file began with a UTF-8 BOM.
    pub has_utf8_bom: bool,
    /// Detected line-ending style.
    pub line_ending: LineEnding,
    /// Whether the file ended with a trailing newline sequence.
    pub trailing_newline: bool,
}

/// Editable UTF-8 text or Markdown document anchored to preserved format metadata.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextDocument {
    meta: TextFormatMeta,
    lines: Vec<String>,
    raw_if_clean_mixed: Option<String>,
}

impl TextDocument {
    /// Parse raw bytes as a UTF-8 text document, rejecting binary-spoofed input (`EC-08`).
    pub fn parse(bytes: &[u8]) -> NexusResult<Self> {
        if looks_binary(bytes) {
            return Err(NexusError::new(
                NexusErrorCode::CorruptData,
                "binary bytes detected in text document",
                false,
            ));
        }
        let (has_utf8_bom, body_bytes) = if bytes.starts_with(UTF8_BOM) {
            (true, &bytes[3..])
        } else {
            (false, bytes)
        };
        let text = std::str::from_utf8(body_bytes).map_err(|_| {
            NexusError::new(
                NexusErrorCode::CorruptData,
                "document is not valid UTF-8",
                false,
            )
        })?;

        let line_ending = detect_line_ending(text);
        let trailing_newline = text.ends_with('\n');
        let raw_if_clean_mixed = if line_ending == LineEnding::Mixed {
            Some(text.to_owned())
        } else {
            None
        };

        let trimmed = if let Some(s) = text.strip_suffix("\r\n") {
            s
        } else if let Some(s) = text.strip_suffix('\n') {
            s
        } else {
            text
        };

        let lines = if trimmed.is_empty() && !trailing_newline {
            Vec::new()
        } else {
            trimmed
                .split('\n')
                .map(|l| l.strip_suffix('\r').unwrap_or(l).to_owned())
                .collect()
        };

        Ok(Self {
            meta: TextFormatMeta {
                has_utf8_bom,
                line_ending,
                trailing_newline,
            },
            lines,
            raw_if_clean_mixed,
        })
    }

    /// Detected format metadata.
    pub fn meta(&self) -> TextFormatMeta {
        self.meta
    }

    /// Document lines without line-ending terminators.
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// Replace a single 0-based line.
    pub fn replace_line(&mut self, index: usize, new_line: impl Into<String>) -> NexusResult<()> {
        let slot = self.lines.get_mut(index).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("line index {index} out of bounds"),
                false,
            )
        })?;
        *slot = new_line.into();
        self.raw_if_clean_mixed = None;
        Ok(())
    }

    /// Insert a new line at 0-based `index` (`index == lines.len()` appends).
    pub fn insert_line(&mut self, index: usize, line: impl Into<String>) -> NexusResult<()> {
        if index > self.lines.len() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                format!("insert index {index} out of bounds"),
                false,
            ));
        }
        self.lines.insert(index, line.into());
        self.raw_if_clean_mixed = None;
        Ok(())
    }

    /// Replace or prepend a YAML frontmatter block (`---\n...\n---`) keeping body lines intact.
    pub fn set_markdown_frontmatter(&mut self, yaml_body: &str) {
        let mut fm_lines: Vec<String> = vec!["---".to_owned()];
        for l in yaml_body.lines() {
            fm_lines.push(l.to_owned());
        }
        fm_lines.push("---".to_owned());

        let existing_end = if self.lines.first().map(String::as_str) == Some("---") {
            self.lines
                .iter()
                .enumerate()
                .skip(1)
                .find(|(_, l)| l.as_str() == "---")
                .map(|(i, _)| i)
        } else {
            None
        };

        if let Some(end_idx) = existing_end {
            self.lines.splice(0..=end_idx, fm_lines);
        } else {
            self.lines.splice(0..0, fm_lines);
        }
        self.raw_if_clean_mixed = None;
    }

    /// Serialize back to bytes preserving BOM, line ending style, and trailing newline.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        if self.meta.has_utf8_bom {
            out.extend_from_slice(UTF8_BOM);
        }
        if let Some(raw) = &self.raw_if_clean_mixed {
            out.extend_from_slice(raw.as_bytes());
            return out;
        }
        let sep = self.meta.line_ending.as_str();
        out.extend_from_slice(self.lines.join(sep).as_bytes());
        if self.meta.trailing_newline {
            out.extend_from_slice(sep.as_bytes());
        }
        out
    }

    /// Commit current serialized document bytes into an [`EditSession`] (supports undo/redo/recovery).
    pub fn apply_to_session(&self, session: &mut EditSession) {
        session.apply_edit(self.to_bytes());
    }
}

pub(crate) fn detect_line_ending(text: &str) -> LineEnding {
    let mut has_crlf = false;
    let mut has_lf = false;
    let bytes = text.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        if b == b'\n' {
            if i > 0 && bytes[i - 1] == b'\r' {
                has_crlf = true;
            } else {
                has_lf = true;
            }
        }
    }
    match (has_crlf, has_lf) {
        (true, true) => LineEnding::Mixed,
        (true, false) => LineEnding::CrLf,
        _ => LineEnding::Lf,
    }
}
