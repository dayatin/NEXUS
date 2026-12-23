//! Deterministic, explainable file classification and tag suggestions (`FR-AI-06`).
//!
//! Uses only MIME/extension families and safe literal keyword heuristics over
//! untrusted filenames/excerpts — never executes content or mutates user originals.

use nexus_kernel::FileId;
use std::collections::BTreeMap;

/// Input metadata and optional excerpt sample for deterministic classification.
#[derive(Clone, Debug)]
pub struct ClassificationCandidate<'a> {
    /// Canonical file ID.
    pub file_id: FileId,
    /// Original display filename (untrusted data).
    pub display_name: &'a str,
    /// Lowercase extension without leading dot.
    pub ext: &'a str,
    /// Sniffed MIME type.
    pub mime: &'a str,
    /// Optional untrusted text excerpt sample (e.g. first chunk).
    pub excerpt_sample: &'a str,
}

/// Explainable tag suggestion (never auto-applied without user/workflow approval).
#[derive(Clone, Debug, PartialEq)]
pub struct TagSuggestion {
    /// Suggested normalized tag name.
    pub tag: &'static str,
    /// Rule confidence score in `[0.0, 1.0]`.
    pub confidence: f32,
    /// Human-readable reason explaining why this tag was suggested.
    pub reason: &'static str,
    /// Provenance source (`"rule"` matching SQLite `file_tags.source`).
    pub source: &'static str,
}

/// Produce deterministic, deduplicated tag suggestions sorted by confidence descending.
pub fn classify_file(candidate: &ClassificationCandidate<'_>) -> Vec<TagSuggestion> {
    let mut best: BTreeMap<&'static str, TagSuggestion> = BTreeMap::new();
    let mut add = |tag: &'static str, confidence: f32, reason: &'static str| {
        let conf = confidence.clamp(0.0, 1.0);
        let replace = best
            .get(tag)
            .is_none_or(|existing| conf > existing.confidence);
        if replace {
            best.insert(
                tag,
                TagSuggestion {
                    tag,
                    confidence: conf,
                    reason,
                    source: "rule",
                },
            );
        }
    };

    let ext = candidate.ext.trim().to_ascii_lowercase();
    let mime = candidate.mime.trim().to_ascii_lowercase();

    // 1. Format/MIME category rules.
    if mime == "application/pdf"
        || matches!(
            ext.as_str(),
            "pdf" | "doc" | "docx" | "odt" | "rtf" | "md" | "txt"
        )
    {
        add("document", 0.95, "document MIME or file extension");
    }
    if mime.contains("spreadsheet")
        || mime == "text/csv"
        || mime == "text/tab-separated-values"
        || matches!(ext.as_str(), "csv" | "tsv" | "xls" | "xlsx" | "ods")
    {
        add("spreadsheet", 0.95, "tabular MIME or file extension");
    }
    if mime.contains("presentation") || matches!(ext.as_str(), "ppt" | "pptx" | "odp") {
        add("presentation", 0.95, "presentation MIME or file extension");
    }
    if mime.starts_with("image/")
        || matches!(
            ext.as_str(),
            "png" | "jpg" | "jpeg" | "webp" | "gif" | "svg" | "heic" | "tiff" | "raw"
        )
    {
        add("image", 0.98, "image MIME or file extension");
    }
    if mime.starts_with("audio/")
        || matches!(
            ext.as_str(),
            "mp3" | "wav" | "flac" | "ogg" | "opus" | "m4a" | "aac"
        )
    {
        add("audio", 0.98, "audio MIME or file extension");
    }
    if mime.starts_with("video/") || matches!(ext.as_str(), "mp4" | "mkv" | "webm" | "mov" | "avi")
    {
        add("video", 0.98, "video MIME or file extension");
    }
    if matches!(
        ext.as_str(),
        "rs" | "dart"
            | "py"
            | "js"
            | "ts"
            | "go"
            | "c"
            | "cpp"
            | "h"
            | "java"
            | "kt"
            | "swift"
            | "sql"
            | "toml"
            | "yaml"
            | "yml"
            | "json"
    ) {
        add("code", 0.92, "source code or config extension");
    }
    if matches!(ext.as_str(), "zip" | "tar" | "gz" | "7z" | "bz2" | "xz") {
        add("archive", 0.95, "archive container extension");
    }
    if matches!(
        ext.as_str(),
        "exe" | "msi" | "dmg" | "pkg" | "deb" | "rpm" | "appimage" | "iso"
    ) {
        add("installer", 0.95, "installer or disk image extension");
    }

    // 2. Literal topical keyword heuristics across filename + excerpt (lowercased Unicode).
    let name_lower = candidate.display_name.to_lowercase();
    let excerpt_lower = candidate.excerpt_sample.to_lowercase();
    if [
        "screenshot",
        "screen shot",
        "screen_shot",
        "capture",
        "snip",
    ]
    .iter()
    .any(|kw| name_lower.contains(kw))
    {
        add("screenshot", 0.88, "screenshot filename match");
    }
    let topic_rules: &[(&'static str, &[&str], &'static str)] = &[
        (
            "finance",
            &[
                "invoice",
                "receipt",
                "budget",
                "forecast",
                "balance sheet",
                "quarterly",
                "tax",
            ],
            "financial keyword match",
        ),
        (
            "legal",
            &[
                "contract",
                "agreement",
                "nda",
                "terms of service",
                "clause",
                "compliance",
            ],
            "legal keyword match",
        ),
        (
            "meeting",
            &[
                "meeting",
                "minutes",
                "transcript",
                "standup",
                "agenda",
                "retrospective",
            ],
            "meeting or transcript keyword match",
        ),
        (
            "research",
            &[
                "abstract",
                "methodology",
                "benchmark",
                "hypothesis",
                "citation",
                "whitepaper",
            ],
            "research keyword match",
        ),
    ];

    for &(tag, keywords, reason) in topic_rules {
        if keywords.iter().any(|kw| name_lower.contains(kw)) {
            add(tag, 0.80, reason);
        } else if keywords.iter().any(|kw| excerpt_lower.contains(kw)) {
            add(tag, 0.65, reason);
        }
    }

    let mut out: Vec<TagSuggestion> = best.into_values().collect();
    out.sort_by(|a, b| {
        b.confidence
            .total_cmp(&a.confidence)
            .then_with(|| a.tag.cmp(b.tag))
    });
    out
}

/// Map deterministic classification tags and filename cues to ambient Smart Lens IDs (`Subphase 6.1.1`).
pub fn smart_lenses_for_file(
    tags: &[TagSuggestion],
    ext: &str,
    display_name: &str,
) -> Vec<&'static str> {
    let mut lenses = Vec::new();
    let has = |name: &str| tags.iter().any(|t| t.tag == name);
    let ext_l = ext.trim().to_ascii_lowercase();
    let name_l = display_name.to_lowercase();

    if has("research")
        || matches!(ext_l.as_str(), "epub" | "mobi" | "pdf" | "md")
            && (has("research")
                || ["book", "paper", "guide", "manual", "report", "whitepaper"]
                    .iter()
                    .any(|kw| name_l.contains(kw)))
    {
        lenses.push("books_research");
    }
    if has("finance")
        || [
            "invoice",
            "receipt",
            "statement",
            "tax",
            "budget",
            "payroll",
        ]
        .iter()
        .any(|kw| name_l.contains(kw))
    {
        lenses.push("finance_invoices");
    }
    if has("code")
        || matches!(
            ext_l.as_str(),
            "dockerfile" | "sh" | "ps1" | "bat" | "tf" | "hcl" | "lock" | "ini" | "conf"
        )
        || name_l == "dockerfile"
        || name_l.contains("docker-compose")
    {
        lenses.push("code_devops");
    }
    if has("screenshot")
        || (has("image") && (name_l.contains("receipt") || name_l.contains("img_")))
    {
        lenses.push("screenshots_receipts");
    }
    if has("installer") || has("archive") {
        lenses.push("installers_archives");
    }
    lenses
}
