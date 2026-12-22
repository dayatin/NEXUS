//! Tantivy benchmark module.

use crate::corpus::{FileRecord, PLANTED_NEEDLE};
use crate::metrics::{SearchEngineResult, current_rss_mb, dir_size_bytes, summarize_ms};
use std::fs;
use std::ops::Bound;
use std::path::Path;
use std::time::Instant;
use tantivy::collector::{Count, TopDocs};
use tantivy::query::{BooleanQuery, FuzzyTermQuery, Occur, QueryParser, RangeQuery, TermQuery};
use tantivy::schema::{
    FAST, INDEXED, IndexRecordOption, STORED, STRING, Schema, TEXT,
};
use tantivy::{Index, IndexWriter, Term, doc};

fn build_schema() -> (Schema, TantivyFields) {
    let mut builder = Schema::builder();
    let fields = TantivyFields {
        id: builder.add_u64_field("id", INDEXED | STORED | FAST),
        root_id: builder.add_u64_field("root_id", INDEXED | FAST),
        filename: builder.add_text_field("filename", TEXT | STORED),
        ext: builder.add_text_field("ext", STRING | FAST),
        tag: builder.add_text_field("tag", STRING | FAST),
        size_bytes: builder.add_u64_field("size_bytes", FAST | INDEXED),
        mtime: builder.add_i64_field("mtime", FAST | INDEXED),
        body: builder.add_text_field("body", TEXT),
    };
    (builder.build(), fields)
}

#[derive(Clone, Copy)]
struct TantivyFields {
    id: tantivy::schema::Field,
    root_id: tantivy::schema::Field,
    filename: tantivy::schema::Field,
    ext: tantivy::schema::Field,
    tag: tantivy::schema::Field,
    size_bytes: tantivy::schema::Field,
    mtime: tantivy::schema::Field,
    body: tantivy::schema::Field,
}

fn add_all(writer: &mut IndexWriter, f: TantivyFields, records: &[FileRecord]) {
    for r in records {
        writer
            .add_document(doc!(
                f.id => r.id,
                f.root_id => r.root_id as u64,
                f.filename => r.filename.as_str(),
                f.ext => r.ext.as_str(),
                f.tag => r.tag.as_str(),
                f.size_bytes => r.size_bytes,
                f.mtime => r.mtime,
                f.body => r.body.as_str(),
            ))
            .expect("tantivy add doc");
    }
    writer.commit().expect("tantivy commit");
}

pub fn run_tantivy_bench(
    records: &[FileRecord],
    index_dir: &Path,
    query_iters: usize,
) -> SearchEngineResult {
    let _ = fs::remove_dir_all(index_dir);
    fs::create_dir_all(index_dir).expect("create tantivy dir");

    let (schema, f) = build_schema();
    let index = Index::create_in_dir(index_dir, schema.clone()).expect("create tantivy index");
    let writer_heap = if records.len() >= 200_000 {
        128 * 1024 * 1024
    } else {
        64 * 1024 * 1024
    };
    let mut writer: IndexWriter = index.writer(writer_heap).expect("tantivy writer");

    // 1. Bulk ingest
    let t0 = Instant::now();
    add_all(&mut writer, f, records);
    let ingest_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let ingest_files_per_sec = records.len() as f64 / (ingest_ms / 1000.0);
    let rss_after_ingest_mb = current_rss_mb();
    let index_bytes = dir_size_bytes(index_dir);

    let reader = index.reader().expect("tantivy reader");
    let searcher = reader.searcher();

    // 2. Queries
    let fn_parser = QueryParser::for_index(&index, vec![f.filename]);
    let fn_terms = [
        "architecture",
        "budget",
        "security",
        "café",
        "report",
        "contract",
    ];
    let mut fn_ms = Vec::with_capacity(query_iters);
    for i in 0..query_iters {
        let q = fn_parser
            .parse_query(fn_terms[i % fn_terms.len()])
            .expect("parse fn");
        let ts = Instant::now();
        let _hits = searcher
            .search(&q, &TopDocs::with_limit(50).order_by_score())
            .expect("fn search");
        fn_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
    }

    let exts = ["pdf", "md", "docx", "xlsx", "mp4", "png"];
    let tags = ["work", "finance", "legal", "final"];
    let mut meta_ms = Vec::with_capacity(query_iters);
    for i in 0..query_iters {
        let ext_q = TermQuery::new(
            Term::from_field_text(f.ext, exts[i % exts.len()]),
            IndexRecordOption::Basic,
        );
        let tag_q = TermQuery::new(
            Term::from_field_text(f.tag, tags[i % tags.len()]),
            IndexRecordOption::Basic,
        );
        let size_q = RangeQuery::new(
            Bound::Excluded(Term::from_field_u64(f.size_bytes, 1_000_000)),
            Bound::Unbounded,
        );
        let q = BooleanQuery::new(vec![
            (Occur::Must, Box::new(ext_q)),
            (Occur::Must, Box::new(tag_q)),
            (Occur::Must, Box::new(size_q)),
        ]);
        let ts = Instant::now();
        let _hits = searcher
            .search(&q, &TopDocs::with_limit(50).order_by_fast_field::<i64>("mtime", tantivy::Order::Desc))
            .expect("meta search");
        meta_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
    }

    let body_parser = QueryParser::for_index(&index, vec![f.filename, f.body, f.tag]);
    let fts_queries = [
        "nexus AND architecture",
        "budget AND invoice",
        "security encryption",
        "prototype benchmark",
        "café",
        "roadmap timeline",
    ];
    let mut fts_ms = Vec::with_capacity(query_iters);
    for i in 0..query_iters {
        let q = body_parser
            .parse_query(fts_queries[i % fts_queries.len()])
            .expect("parse fts");
        let ts = Instant::now();
        let _hits = searcher
            .search(&q, &TopDocs::with_limit(50).order_by_score())
            .expect("fts search");
        fts_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
    }

    // Native Levenshtein fuzzy query (edit distance 1)
    let typos = ["archtecture", "encrption", "prototyp", "benchmrk", "retreval", "secuity"];
    let mut fuzzy_ms = Vec::with_capacity(query_iters);
    for i in 0..query_iters {
        let term = Term::from_field_text(f.body, typos[i % typos.len()]);
        let q = FuzzyTermQuery::new(term, 1, true);
        let ts = Instant::now();
        let _hits = searcher
            .search(&q, &TopDocs::with_limit(50).order_by_score())
            .expect("fuzzy search");
        fuzzy_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
    }

    let needle_q = body_parser
        .parse_query(PLANTED_NEEDLE)
        .expect("parse needle query");
    let needle_hits = searcher.search(&needle_q, &Count).expect("needle count");

    // 3. Incremental 1,000 updates (500 update + 250 insert + 250 delete)
    let batch = 500.min(records.len());
    let t_inc = Instant::now();
    for i in 0..batch {
        let r = &records[i];
        writer.delete_term(Term::from_field_u64(f.id, r.id));
        let new_body = format!("{} updated_token", r.body);
        writer
            .add_document(doc!(
                f.id => r.id,
                f.root_id => r.root_id as u64,
                f.filename => r.filename.as_str(),
                f.ext => r.ext.as_str(),
                f.tag => r.tag.as_str(),
                f.size_bytes => r.size_bytes,
                f.mtime => r.mtime,
                f.body => new_body.as_str(),
            ))
            .expect("update doc");
    }
    let half = batch / 2;
    for i in 0..half {
        let id = (records.len() + i) as u64;
        writer
            .add_document(doc!(
                f.id => id,
                f.root_id => 0u64,
                f.filename => "inc_new.md",
                f.ext => "md",
                f.tag => "work",
                f.size_bytes => 1024u64,
                f.mtime => 1_750_000_000i64,
                f.body => "incremental insert nexus",
            ))
            .expect("inc insert");
    }
    for i in 0..half {
        let r = &records[records.len() - 1 - i];
        writer.delete_term(Term::from_field_u64(f.id, r.id));
    }
    writer.commit().expect("inc commit");
    let incremental_1k_ms = t_inc.elapsed().as_secs_f64() * 1000.0;

    // 4. Full rebuild into fresh dir (mirrors secondary index rebuild)
    drop(reader);
    drop(writer);
    drop(index);
    let _ = fs::remove_dir_all(index_dir);
    fs::create_dir_all(index_dir).expect("recreate tantivy dir");
    let t_reb = Instant::now();
    let idx2 = Index::create_in_dir(index_dir, schema).expect("recreate index");
    let mut w2: IndexWriter = idx2.writer(writer_heap).expect("writer2");
    add_all(&mut w2, f, records);
    let rebuild_ms = t_reb.elapsed().as_secs_f64() * 1000.0;

    let r2 = idx2.reader().expect("reader2");
    let num_docs = r2.searcher().num_docs() as usize;

    SearchEngineResult {
        engine: "tantivy".to_string(),
        count: records.len(),
        ingest_ms,
        ingest_files_per_sec,
        incremental_1k_ms,
        rebuild_ms,
        index_bytes,
        rss_after_ingest_mb,
        integrity_ok: num_docs == records.len(),
        filename_query: summarize_ms(fn_ms),
        metadata_filter_query: summarize_ms(meta_ms),
        fts_query: summarize_ms(fts_ms),
        fuzzy_or_prefix_query: summarize_ms(fuzzy_ms),
        needle_hits,
    }
}
