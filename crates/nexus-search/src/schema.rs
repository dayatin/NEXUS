//! Tantivy schema matching `DATABASE_AND_INDEXING_SPEC.md` (`ADR-003`).

use tantivy::schema::{FAST, Field, INDEXED, STORED, STRING, Schema, TEXT};

/// Strongly-typed field handles for the NEXUS Tantivy secondary index.
#[derive(Clone, Copy, Debug)]
pub struct SearchFields {
    /// Canonical SQLite `files.id`.
    pub file_id: Field,
    /// Exact root ID string for strict permission pre-filtering.
    pub root_id: Field,
    /// Untokenized exact relative path (avoids `_`-splitting pitfall from P0.2/S1).
    pub rel_path_exact: Field,
    /// Tokenized filename for progressive & fuzzy search.
    pub display_name: Field,
    /// Lowercase extension without leading dot.
    pub ext: Field,
    /// MIME type string.
    pub mime: Field,
    /// Exact multi-value tag field.
    pub tags: Field,
    /// File size in bytes (`FAST | INDEXED` for range queries).
    pub size_bytes: Field,
    /// Modification timestamp in Unix ms (`FAST | INDEXED` for sorting/ranges).
    pub mtime_ms: Field,
    /// Non-stored full-text body content for BM25 ranking.
    pub body: Field,
}

/// Build the canonical NEXUS Tantivy schema.
pub fn build_schema() -> (Schema, SearchFields) {
    let mut b = Schema::builder();
    let fields = SearchFields {
        file_id: b.add_u64_field("file_id", INDEXED | STORED | FAST),
        root_id: b.add_text_field("root_id", STRING | FAST),
        rel_path_exact: b.add_text_field("rel_path_exact", STRING),
        display_name: b.add_text_field("display_name", TEXT | STORED),
        ext: b.add_text_field("ext", STRING | FAST),
        mime: b.add_text_field("mime", STRING | FAST),
        tags: b.add_text_field("tags", STRING | FAST),
        size_bytes: b.add_u64_field("size_bytes", FAST | INDEXED),
        mtime_ms: b.add_i64_field("mtime_ms", FAST | INDEXED),
        body: b.add_text_field("body", TEXT),
    };
    (b.build(), fields)
}
