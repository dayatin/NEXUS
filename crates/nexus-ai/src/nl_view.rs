//! Deterministic natural-language to structured Virtual View parser (`Subphase 6.1.2`).
//!
//! Zero external crates, zero regex backtracking, zero shell evaluation.

/// Structured filter specification extracted from plain-English queries like
/// `"PDFs about Docker over 5 MB from the last 7 days"`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedVirtualView {
    /// Original user prompt string.
    pub original_prompt: String,
    /// Extracted free-text topic/keyword query (lowercased/trimmed).
    pub query: String,
    /// Optional single lowercase extension (e.g. `"pdf"`).
    pub ext: Option<String>,
    /// Matched coarse modalities (`documents`, `images`, `videos`, `audio`).
    pub modalities: Vec<String>,
    /// Optional inclusive minimum file size in bytes.
    pub min_bytes: Option<u64>,
    /// Optional inclusive maximum file size in bytes.
    pub max_bytes: Option<u64>,
    /// Optional recency window in days (`last 7 days` -> `Some(7)`).
    pub modified_after_days: Option<u32>,
    /// Optional matched tag (`finance`, `research`, etc.).
    pub tag: Option<String>,
    /// Concise human-readable description of parsed filters.
    pub summary: String,
}

/// Deterministically parse a plain-English virtual view prompt into structured filters.
pub fn parse_nl_virtual_view(prompt: &str) -> ParsedVirtualView {
    let original = prompt.trim().to_owned();
    let lower = original.to_lowercase();
    let tokens: Vec<&str> = lower
        .split(|c: char| {
            !c.is_alphanumeric() && c != '.' && c != '-' && c != '_' && c != '<' && c != '>'
        })
        .filter(|t| !t.is_empty())
        .collect();

    let mut ext: Option<String> = None;
    let mut modalities: Vec<String> = Vec::new();
    let mut min_bytes: Option<u64> = None;
    let mut max_bytes: Option<u64> = None;
    let mut modified_after_days: Option<u32> = None;
    let mut tag: Option<String> = None;
    let mut skip_indices: Vec<bool> = vec![false; tokens.len()];

    let push_modality = |mods: &mut Vec<String>, m: &str| {
        if !mods.iter().any(|x| x == m) {
            mods.push(m.to_owned());
        }
    };

    // 1. Detect explicit size phrases ("over 5 mb", "under 10 kb", "> 100 mb", "0 byte", "empty")
    for i in 0..tokens.len() {
        let t = tokens[i];
        if t == "empty" || t == "zero-byte" || t == "0-byte" {
            min_bytes = Some(0);
            max_bytes = Some(0);
            skip_indices[i] = true;
            continue;
        }
        if matches!(t, "over" | "above" | "larger" | "bigger" | "greater" | ">")
            || matches!(t, "under" | "below" | "smaller" | "less" | "<")
        {
            let is_min = matches!(t, "over" | "above" | "larger" | "bigger" | "greater" | ">");
            let mut j = i + 1;
            if j < tokens.len() && tokens[j] == "than" {
                skip_indices[j] = true;
                j += 1;
            }
            if j < tokens.len()
                && let Some((bytes, consumed)) = parse_size_tokens(&tokens[j..])
            {
                if is_min {
                    min_bytes = Some(bytes);
                } else {
                    max_bytes = Some(bytes);
                }
                skip_indices[i] = true;
                for k in 0..consumed {
                    skip_indices[j + k] = true;
                }
            }
        }
    }

    // 2. Detect time window phrases ("last 7 days", "past week", "past month", "last year", "today")
    for i in 0..tokens.len() {
        if skip_indices[i] {
            continue;
        }
        let t = tokens[i];
        if t == "today" {
            modified_after_days = Some(1);
            skip_indices[i] = true;
        } else if matches!(t, "last" | "past") && i + 1 < tokens.len() {
            let next = tokens[i + 1];
            if next == "week" {
                modified_after_days = Some(7);
                skip_indices[i] = true;
                skip_indices[i + 1] = true;
            } else if next == "month" {
                modified_after_days = Some(30);
                skip_indices[i] = true;
                skip_indices[i + 1] = true;
            } else if next == "year" {
                modified_after_days = Some(365);
                skip_indices[i] = true;
                skip_indices[i + 1] = true;
            } else if let Ok(n) = next.parse::<u32>()
                && i + 2 < tokens.len()
            {
                let unit = tokens[i + 2];
                let mult = if unit.starts_with("day") {
                    Some(1u32)
                } else if unit.starts_with("week") {
                    Some(7u32)
                } else if unit.starts_with("month") {
                    Some(30u32)
                } else if unit.starts_with("year") {
                    Some(365u32)
                } else {
                    None
                };
                if let Some(m) = mult {
                    modified_after_days = Some(n.saturating_mul(m).max(1));
                    skip_indices[i] = true;
                    skip_indices[i + 1] = true;
                    skip_indices[i + 2] = true;
                }
            }
        }
    }

    // 3. Detect extensions, modalities, and topical tag keywords
    for (i, &t) in tokens.iter().enumerate() {
        if skip_indices[i] {
            continue;
        }
        let clean = t.trim_start_matches('.');
        let matched_ext = match clean {
            "pdf" | "pdfs" => Some("pdf"),
            "md" | "markdown" => Some("md"),
            "txt" | "text" => Some("txt"),
            "csv" | "csvs" => Some("csv"),
            "tsv" => Some("tsv"),
            "docx" | "word" => Some("docx"),
            "xlsx" | "excel" => Some("xlsx"),
            "odt" => Some("odt"),
            "png" | "pngs" => Some("png"),
            "jpg" | "jpeg" | "jpgs" | "jpegs" => Some("jpg"),
            "webp" => Some("webp"),
            "bmp" | "bmps" => Some("bmp"),
            "mp4" | "mp4s" => Some("mp4"),
            "mov" => Some("mov"),
            "mkv" => Some("mkv"),
            "webm" => Some("webm"),
            "mp3" | "mp3s" => Some("mp3"),
            "wav" | "wavs" => Some("wav"),
            "flac" => Some("flac"),
            "zip" | "zips" => Some("zip"),
            "msi" => Some("msi"),
            "exe" => Some("exe"),
            _ => None,
        };
        if let Some(e) = matched_ext {
            if ext.is_none() {
                ext = Some(e.to_owned());
            }
            skip_indices[i] = true;
            continue;
        }

        match clean {
            "doc" | "docs" | "document" | "documents" => {
                push_modality(&mut modalities, "documents");
                skip_indices[i] = true;
            }
            "img" | "image" | "images" | "photo" | "photos" | "picture" | "pictures" => {
                push_modality(&mut modalities, "images");
                skip_indices[i] = true;
            }
            "video" | "videos" | "movie" | "movies" | "clip" | "clips" => {
                push_modality(&mut modalities, "videos");
                skip_indices[i] = true;
            }
            "audio" | "music" | "song" | "songs" | "recording" | "recordings" => {
                push_modality(&mut modalities, "audio");
                skip_indices[i] = true;
            }
            "invoice" | "invoices" | "receipt" | "receipts" | "finance" | "financial" => {
                tag = Some("finance".to_owned());
            }
            "research" | "paper" | "papers" | "whitepaper" => {
                tag = Some("research".to_owned());
            }
            _ => {}
        }
    }

    // 4. Extract topic/keywords skipping common filler words
    const STOPWORDS: &[&str] = &[
        "about",
        "from",
        "the",
        "that",
        "with",
        "files",
        "file",
        "find",
        "show",
        "me",
        "all",
        "in",
        "on",
        "of",
        "for",
        "and",
        "or",
        "is",
        "are",
        "my",
        "to",
        "containing",
        "named",
        "matching",
        "called",
        "size",
        "bytes",
        "byte",
        "at",
        "least",
    ];
    let query_tokens: Vec<&str> = tokens
        .iter()
        .enumerate()
        .filter_map(|(i, &t)| {
            if skip_indices[i] || STOPWORDS.contains(&t) {
                None
            } else {
                Some(t)
            }
        })
        .collect();
    let query = query_tokens.join(" ");

    let mut parts = Vec::new();
    if let Some(e) = &ext {
        parts.push(format!(".{e}"));
    }
    if !modalities.is_empty() {
        parts.push(modalities.join("/"));
    }
    if !query.is_empty() {
        parts.push(format!("matching \"{query}\""));
    }
    if let Some(min_b) = min_bytes {
        if max_bytes == Some(0) && min_b == 0 {
            parts.push("0-byte / empty".to_owned());
        } else {
            parts.push(format!(">= {} B", min_b));
        }
    } else if let Some(max_b) = max_bytes {
        parts.push(format!("<= {} B", max_b));
    }
    if let Some(days) = modified_after_days {
        parts.push(format!("last {days}d"));
    }
    let summary = if parts.is_empty() {
        "All indexed files".to_owned()
    } else {
        parts.join(" · ")
    };

    ParsedVirtualView {
        original_prompt: original,
        query,
        ext,
        modalities,
        min_bytes,
        max_bytes,
        modified_after_days,
        tag,
        summary,
    }
}

fn parse_size_tokens(slice: &[&str]) -> Option<(u64, usize)> {
    let first = slice.first()?;
    // Support compact "5mb", "10kb", "2gb" OR split "5", "mb".
    let digit_end = first
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(first.len());
    let num_str = &first[..digit_end];
    if num_str.is_empty() {
        return None;
    }
    let value: f64 = num_str.parse().ok()?;
    let (unit_str, consumed) = if digit_end < first.len() {
        (&first[digit_end..], 1)
    } else if slice.len() >= 2 {
        (slice[1], 2)
    } else {
        ("b", 1)
    };
    let mult: f64 = match unit_str {
        "b" | "byte" | "bytes" => 1.0,
        "k" | "kb" | "kib" => 1024.0,
        "m" | "mb" | "mib" => 1024.0 * 1024.0,
        "g" | "gb" | "gib" => 1024.0 * 1024.0 * 1024.0,
        _ => return None,
    };
    Some(((value * mult).round() as u64, consumed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pdfs_docker_over_5mb_and_time_window() {
        let parsed = parse_nl_virtual_view("PDFs about Docker over 5 MB from the last 7 days");
        assert_eq!(parsed.ext.as_deref(), Some("pdf"));
        assert_eq!(parsed.query, "docker");
        assert_eq!(parsed.min_bytes, Some(5 * 1024 * 1024));
        assert_eq!(parsed.max_bytes, None);
        assert_eq!(parsed.modified_after_days, Some(7));
        assert!(parsed.summary.contains(".pdf"));
    }

    #[test]
    fn parses_compact_size_modalities_and_empty() {
        let img = parse_nl_virtual_view("photos under 500kb past month");
        assert_eq!(img.modalities, vec!["images"]);
        assert_eq!(img.max_bytes, Some(500 * 1024));
        assert_eq!(img.modified_after_days, Some(30));

        let empty = parse_nl_virtual_view("empty files");
        assert_eq!(empty.min_bytes, Some(0));
        assert_eq!(empty.max_bytes, Some(0));
    }
}
