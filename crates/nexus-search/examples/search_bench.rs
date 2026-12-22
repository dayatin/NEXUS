//! Reproducible local Tantivy search benchmark (`S4-P4.1-02`).
//!
//! Run with: `cargo run --release -p nexus-search --example search_bench`
//! Outputs real measured JSON metrics with zero fabricated numbers.

use nexus_domain::{Availability, FileRef};
use nexus_kernel::{CancelToken, FileId, RootId};
use nexus_search::{NexusSearchIndex, SearchQuery};
use nexus_storage::NexusStore;
use nexus_storage::repo::{StorageRootRecord, UpsertFileInput};
use std::time::Instant;

const CORPUS_SIZE: usize = 10_000;
const FACET_PAGE_CORPUS: usize = 2_000;

fn pct(sorted_us: &[u128], p: f64) -> f64 {
    if sorted_us.is_empty() {
        return 0.0;
    }
    let idx = (((sorted_us.len() - 1) as f64) * p).round() as usize;
    sorted_us[idx.min(sorted_us.len() - 1)] as f64 / 1_000.0
}

fn main() {
    let cancel = CancelToken::new();
    let exts = ["md", "txt", "pdf", "rs", "csv"];

    // 1. Bulk ingest throughput (10k synthetic docs in RAM)
    let docs: Vec<(FileRef, String)> = (0..CORPUS_SIZE)
        .map(|i| {
            let ext = exts[i % exts.len()];
            let rid = if i % 2 == 0 { "r1" } else { "r2" };
            let name = format!("project_{}_doc_{i}.{ext}", i % 50);
            let body = format!(
                "nexus benchmark corpus document {i} module_{} keyword_alpha keyword_beta_{}",
                i % 20,
                i % 7
            );
            (
                FileRef {
                    id: FileId((i + 1) as u64),
                    root_id: RootId(rid.into()),
                    rel_path: format!("dir_{}/{name}", i % 100),
                    display_name: name,
                    ext: ext.into(),
                    mime: "text/plain".into(),
                    size_bytes: 512 + (i as u64 % 4096),
                    mtime_ms: 1_700_000_000_000 + i as i64,
                    content_hash: None,
                    availability: Availability::Online,
                    tags: Vec::new(),
                },
                body,
            )
        })
        .collect();
    let doc_refs: Vec<(&FileRef, &str)> = docs.iter().map(|(f, b)| (f, b.as_str())).collect();

    let idx = NexusSearchIndex::open_in_ram().expect("ram index");
    let t_ingest = Instant::now();
    let ingested = idx
        .bulk_upsert_documents(&doc_refs, &cancel)
        .expect("bulk ingest");
    let ingest_secs = t_ingest.elapsed().as_secs_f64();
    let ingest_rate = ingested as f64 / ingest_secs.max(1e-6);

    // 2. BM25 search latency (100 queries)
    let mut bm25_us = Vec::with_capacity(100);
    for i in 0..100 {
        let q = SearchQuery {
            text: format!("keyword_beta_{} module_{}", i % 7, i % 20),
            limit: 20,
            ..SearchQuery::default()
        };
        let t0 = Instant::now();
        let _ = idx.search(&q).expect("bm25 search");
        bm25_us.push(t0.elapsed().as_micros());
    }
    bm25_us.sort_unstable();

    // 3. Fuzzy typo-1 filename search latency (50 queries)
    let mut fuzzy_us = Vec::with_capacity(50);
    for i in 0..50 {
        let q = SearchQuery {
            text: format!("projct_{}", i % 50),
            fuzzy: true,
            limit: 20,
            ..SearchQuery::default()
        };
        let t0 = Instant::now();
        let _ = idx.search(&q).expect("fuzzy search");
        fuzzy_us.push(t0.elapsed().as_micros());
    }
    fuzzy_us.sort_unstable();

    // 4. Full search_page (facets + offset pagination + SQLite snippet hydration) on 2k corpus
    let mut store = NexusStore::open_in_memory(1_000).expect("sqlite");
    for id in ["r1", "r2"] {
        store
            .upsert_root(&StorageRootRecord {
                id: RootId(id.into()),
                label: id.into(),
                canonical_uri: format!("/{id}"),
                volume_uuid: None,
                availability: Availability::Online,
                sync_enabled: false,
                created_at_ms: 1_000,
            })
            .expect("root");
    }
    for (f, body) in docs.iter().take(FACET_PAGE_CORPUS) {
        let (fid, _) = store
            .upsert_file(
                &UpsertFileInput {
                    root_id: f.root_id.clone(),
                    rel_path: f.rel_path.clone(),
                    display_name: f.display_name.clone(),
                    ext: f.ext.clone(),
                    mime: f.mime.clone(),
                    size_bytes: f.size_bytes,
                    mtime_ms: f.mtime_ms,
                    ctime_ms: None,
                    availability: Availability::Online,
                },
                1_000,
            )
            .expect("upsert");
        store
            .insert_chunk(
                fid,
                "text",
                r#"{"line_start":1,"line_end":1}"#,
                Some(body),
                b"0123",
                1,
            )
            .expect("chunk");
    }
    let page_idx = NexusSearchIndex::open_in_ram().expect("page ram");
    let t_rebuild = Instant::now();
    let rebuilt = page_idx
        .rebuild_from_store_cancellable(&store, &cancel)
        .expect("rebuild");
    let rebuild_ms = t_rebuild.elapsed().as_secs_f64() * 1_000.0;

    let mut page_us = Vec::with_capacity(40);
    for i in 0..40 {
        let q = SearchQuery {
            text: format!("keyword_beta_{}", i % 7),
            limit: 25,
            offset: (i % 3) * 25,
            ..SearchQuery::default()
        };
        let t0 = Instant::now();
        let page = page_idx.search_page(&q, &store, &cancel).expect("page");
        assert!(!page.cancelled && page.total_hits > 0);
        page_us.push(t0.elapsed().as_micros());
    }
    page_us.sort_unstable();

    println!(
        "{{\n  \"corpus_size\": {CORPUS_SIZE},\n  \"ingest_secs\": {ingest_secs:.3},\n  \"ingest_docs_per_sec\": {ingest_rate:.1},\n  \"bm25_p50_ms\": {:.3},\n  \"bm25_p95_ms\": {:.3},\n  \"bm25_p99_ms\": {:.3},\n  \"fuzzy_p95_ms\": {:.3},\n  \"facet_page_corpus\": {rebuilt},\n  \"rebuild_ms\": {rebuild_ms:.2},\n  \"search_page_p50_ms\": {:.3},\n  \"search_page_p95_ms\": {:.3}\n}}",
        pct(&bm25_us, 0.50),
        pct(&bm25_us, 0.95),
        pct(&bm25_us, 0.99),
        pct(&fuzzy_us, 0.95),
        pct(&page_us, 0.50),
        pct(&page_us, 0.95),
    );
}
