//! NEXUS Layer 0 canonical domain entities and invariants (zero OS/IO deps).

use nexus_kernel::{FileId, NexusError, RootId};
use serde::{Deserialize, Serialize};

/// Online/availability state of a storage root or indexed file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    /// Accessible right now.
    Online,
    /// Removable or external drive currently disconnected.
    OfflineDrive,
    /// Expected path no longer exists.
    Missing,
    /// OS permission revoked or denied.
    Revoked,
}

/// Canonical file reference preserving original location relative to its root.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileRef {
    /// Local canonical file identifier.
    pub id: FileId,
    /// Owning storage root identifier.
    pub root_id: RootId,
    /// Path relative to the owning root (never mutated by NEXUS).
    pub rel_path: String,
    /// Display filename (preserving Unicode).
    pub display_name: String,
    /// Lowercase extension without leading dot.
    pub ext: String,
    /// Detected MIME type.
    pub mime: String,
    /// File size in bytes.
    pub size_bytes: u64,
    /// Last modification Unix timestamp in milliseconds.
    pub mtime_ms: i64,
    /// Optional SHA-256 or BLAKE3 content digest.
    pub content_hash: Option<[u8; 32]>,
    /// Current accessibility state.
    pub availability: Availability,
    /// Attached manual/rule/AI tags.
    pub tags: Vec<String>,
}

/// Verifiable source span locator inside an indexed document or media item.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CitationLocator {
    /// 1-based page number (PDF/DOCX/ODT).
    Page {
        /// Page index (1-based).
        page: u32,
    },
    /// 1-based inclusive line span (text/Markdown/CSV).
    LineRange {
        /// Starting line.
        start: u32,
        /// Ending line.
        end: u32,
    },
    /// Millisecond interval (audio/video transcript/scene).
    TimestampMs {
        /// Start timestamp in milliseconds.
        start_ms: u64,
        /// End timestamp in milliseconds.
        end_ms: u64,
    },
    /// Normalized bounding box inside an image/page `[0.0, 1.0]`.
    Region {
        /// Left coordinate.
        x: f32,
        /// Top coordinate.
        y: f32,
        /// Width.
        w: f32,
        /// Height.
        h: f32,
    },
}

/// Provenance-backed citation attached to RAG answers and knowledge-graph projections.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Citation {
    /// Source file identifier.
    pub file_id: FileId,
    /// Source display name.
    pub display_name: String,
    /// Exact verifiable span locator.
    pub locator: CitationLocator,
    /// Untrusted quoted excerpt from source content.
    pub excerpt: String,
    /// Digest anchoring the excerpt against external edits.
    pub span_hash: [u8; 16],
    /// Confidence score in `[0.0, 1.0]`.
    pub confidence: f32,
}

/// Lifecycle state for bounded asynchronous jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    /// Waiting in bounded queue.
    Queued,
    /// Actively executing.
    Running,
    /// Paused manually or by adaptive resource policy.
    Paused,
    /// Finished successfully.
    Completed,
    /// Terminated with error.
    Failed,
    /// Stopped by cancellation token.
    Cancelled,
}

/// Progress snapshot for background jobs.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct JobStatus {
    /// Unique job identifier.
    pub job_id: String,
    /// Subsystem job category.
    pub kind: String,
    /// Current state.
    pub state: JobState,
    /// Completion ratio in `[0.0, 1.0]`.
    pub progress: f32,
    /// Items processed so far.
    pub processed: u64,
    /// Optional known total item count.
    pub total: Option<u64>,
    /// Optional reason when throttled (`battery`, `thermal`, `ram`).
    pub throttle_reason: Option<String>,
    /// Optional error payload when failed.
    pub error: Option<NexusError>,
}

/// Kind of user collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CollectionKind {
    /// Curated manually by the user.
    Manual,
    /// Rule-based dynamic smart collection.
    Smart,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unicode_file_ref_and_citation_round_trip() {
        let f = FileRef {
            id: FileId(42),
            root_id: RootId("root-main".into()),
            rel_path: "Docs/年度报告_café.pdf".into(),
            display_name: "年度报告_café.pdf".into(),
            ext: "pdf".into(),
            mime: "application/pdf".into(),
            size_bytes: 2048,
            mtime_ms: 1_750_000_000_000,
            content_hash: None,
            availability: Availability::Online,
            tags: vec!["finance".into(), "🚀".into()],
        };
        let raw = serde_json::to_string(&f).expect("ser file");
        let back: FileRef = serde_json::from_str(&raw).expect("de file");
        assert_eq!(back, f);

        let c = Citation {
            file_id: FileId(42),
            display_name: "تقرير_المشروع.pdf".into(),
            locator: CitationLocator::Page { page: 3 },
            excerpt: "budget summary".into(),
            span_hash: [0xAB; 16],
            confidence: 0.92,
        };
        let raw_c = serde_json::to_string(&c).expect("ser citation");
        let back_c: Citation = serde_json::from_str(&raw_c).expect("de citation");
        assert_eq!(back_c, c);
    }
}
