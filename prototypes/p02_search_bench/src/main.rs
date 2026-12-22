mod corpus;
mod metrics;
mod sqlite_bench;
mod tantivy_bench;
mod vector_bench;

use clap::Parser;
use metrics::SearchEngineResult;
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use vector_bench::VectorEngineResult;

#[derive(Parser, Debug)]
#[command(name = "p02_search_bench", about = "NEXUS Stage 0 P0.2/S1 Search & Vector Benchmark")]
struct Args {
    /// Comma-separated file counts to benchmark (e.g. 10000,100000,500000)
    #[arg(long, default_value = "10000,100000,500000")]
    counts: String,

    /// Ephemeral scratch directory for SQLite DB and Tantivy index
    #[arg(long, default_value = "C:\\nexus-bench\\data")]
    data_dir: PathBuf,

    /// Output JSON path
    #[arg(long, default_value = "C:\\nexus-bench\\results.json")]
    out: PathBuf,

    /// Number of iterations per query type
    #[arg(long, default_value_t = 60)]
    query_iters: usize,

    /// Vector embedding dimension
    #[arg(long, default_value_t = 384)]
    dim: usize,

    /// Max count for HNSW build (avoids long build / high RAM on 15.8GB host)
    #[arg(long, default_value_t = 100000)]
    hnsw_max: usize,

    /// Skip vector benchmarks
    #[arg(long, default_value_t = false)]
    skip_vector: bool,
}

#[derive(Serialize)]
struct Report {
    rustc_note: String,
    search_results: Vec<SearchEngineResult>,
    vector_results: Vec<VectorEngineResult>,
}

fn main() {
    let args = Args::parse();
    fs::create_dir_all(&args.data_dir).expect("create data_dir");
    if let Some(parent) = args.out.parent() {
        fs::create_dir_all(parent).expect("create out parent");
    }

    let counts: Vec<usize> = args
        .counts
        .split(',')
        .map(|s| s.trim().parse::<usize>().expect("invalid count"))
        .collect();

    let mut search_results = Vec::new();
    let mut vector_results = Vec::new();

    for count in counts {
        println!("\n=== SCALE: {count} files ===");
        let records = corpus::generate_corpus(count, 2026_12_22);

        let sqlite_path = args.data_dir.join(format!("nexus_{count}.sqlite"));
        let sq = sqlite_bench::run_sqlite_bench(&records, &sqlite_path, args.query_iters);
        println!(
            "[sqlite_fts5] ingest={:.1}ms ({:.0}/s) inc1k={:.1}ms rebuild={:.1}ms size={:.2}MB rss={:.1}MB fn_p95={:.2}ms meta_p95={:.2}ms fts_p95={:.2}ms pref_p95={:.2}ms needle={} ok={}",
            sq.ingest_ms,
            sq.ingest_files_per_sec,
            sq.incremental_1k_ms,
            sq.rebuild_ms,
            sq.index_bytes as f64 / (1024.0 * 1024.0),
            sq.rss_after_ingest_mb,
            sq.filename_query.p95_ms,
            sq.metadata_filter_query.p95_ms,
            sq.fts_query.p95_ms,
            sq.fuzzy_or_prefix_query.p95_ms,
            sq.needle_hits,
            sq.integrity_ok
        );
        search_results.push(sq);
        let _ = fs::remove_file(&sqlite_path);
        let _ = fs::remove_file(format!("{}-wal", sqlite_path.display()));
        let _ = fs::remove_file(format!("{}-shm", sqlite_path.display()));

        let tantivy_dir = args.data_dir.join(format!("tantivy_{count}"));
        let tv = tantivy_bench::run_tantivy_bench(&records, &tantivy_dir, args.query_iters);
        println!(
            "[tantivy]     ingest={:.1}ms ({:.0}/s) inc1k={:.1}ms rebuild={:.1}ms size={:.2}MB rss={:.1}MB fn_p95={:.2}ms meta_p95={:.2}ms fts_p95={:.2}ms fuzzy_p95={:.2}ms needle={} ok={}",
            tv.ingest_ms,
            tv.ingest_files_per_sec,
            tv.incremental_1k_ms,
            tv.rebuild_ms,
            tv.index_bytes as f64 / (1024.0 * 1024.0),
            tv.rss_after_ingest_mb,
            tv.filename_query.p95_ms,
            tv.metadata_filter_query.p95_ms,
            tv.fts_query.p95_ms,
            tv.fuzzy_or_prefix_query.p95_ms,
            tv.needle_hits,
            tv.integrity_ok
        );
        search_results.push(tv);
        let _ = fs::remove_dir_all(&tantivy_dir);
        drop(records);

        if !args.skip_vector {
            let vres = vector_bench::run_vector_bench(count, args.dim, args.hnsw_max);
            for v in vres {
                if let Some(reason) = &v.skipped_reason {
                    println!("[vector:{}] SKIPPED ({reason})", v.backend);
                } else {
                    println!(
                        "[vector:{}] build={:.1}ms est_size={:.2}MB rss={:.1}MB k10_p95={:.2}ms recall@10={:.3}",
                        v.backend,
                        v.build_ms,
                        v.approx_index_bytes as f64 / (1024.0 * 1024.0),
                        v.rss_after_build_mb,
                        v.query_k10.p95_ms,
                        v.recall_at_10
                    );
                }
                vector_results.push(v);
            }
        }
    }

    let report = Report {
        rustc_note: "x86_64-pc-windows-gnullvm release".to_string(),
        search_results,
        vector_results,
    };
    let json = serde_json::to_string_pretty(&report).expect("serialize report");
    fs::write(&args.out, json).expect("write report json");
    println!("\nSaved JSON report to {}", args.out.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corpus_is_deterministic_and_unicode_safe() {
        let a = corpus::generate_corpus(200, 123);
        let b = corpus::generate_corpus(200, 123);
        assert_eq!(a.len(), 200);
        assert_eq!(a[10].filename, b[10].filename);
        assert_eq!(a[100].body, b[100].body);
        // Verify NFC normalization collapses NFD cafe
        assert_eq!(
            corpus::normalize_nfc("cafe\u{0301}"),
            corpus::normalize_nfc("café")
        );
        assert!(a.iter().any(|r| r.body.contains(corpus::PLANTED_NEEDLE)));
    }

    #[test]
    fn sqlite_and_tantivy_parity_on_planted_needle() {
        let records = corpus::generate_corpus(1000, 77);
        let tmp = std::env::temp_dir().join("nexus_p02_parity_test");
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let sq = sqlite_bench::run_sqlite_bench(&records, &tmp.join("t.sqlite"), 5);
        let tv = tantivy_bench::run_tantivy_bench(&records, &tmp.join("tv"), 5);
        assert!(sq.integrity_ok);
        assert!(tv.integrity_ok);
        assert_eq!(sq.needle_hits, 1);
        assert_eq!(tv.needle_hits, 1);

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn vector_recall_sanity() {
        let (r_i8, r_hnsw) = vector_bench::sanity_check_recall();
        assert!(r_i8 >= 0.90, "expected i8 recall >= 0.90, got {r_i8}");
        assert!(r_hnsw >= 0.85, "expected hnsw recall >= 0.85, got {r_hnsw}");
    }
}
