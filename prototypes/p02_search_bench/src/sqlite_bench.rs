//! SQLite B-tree + FTS5 benchmark module.

use crate::corpus::{FileRecord, PLANTED_NEEDLE};
use crate::metrics::{SearchEngineResult, current_rss_mb, summarize_ms};
use rusqlite::{Connection, params};
use std::fs;
use std::path::Path;
use std::time::Instant;

const SCHEMA_SQL: &str = "
PRAGMA journal_mode = WAL;
PRAGMA synchronous = NORMAL;
PRAGMA temp_store = MEMORY;
PRAGMA cache_size = -64000;

CREATE TABLE files (
    id INTEGER PRIMARY KEY,
    root_id INTEGER NOT NULL,
    path TEXT NOT NULL,
    filename TEXT NOT NULL,
    ext TEXT NOT NULL,
    size_bytes INTEGER NOT NULL,
    mtime INTEGER NOT NULL,
    tag TEXT NOT NULL,
    body TEXT NOT NULL
);

CREATE VIRTUAL TABLE files_fts USING fts5(
    filename,
    body,
    tag,
    content='files',
    content_rowid='id',
    tokenize='unicode61 remove_diacritics 2'
);

CREATE INDEX idx_files_filename ON files(filename);
CREATE INDEX idx_files_ext_size ON files(ext, size_bytes);
CREATE INDEX idx_files_mtime ON files(mtime);
CREATE INDEX idx_files_root_tag ON files(root_id, tag);
";

fn ingest_records(conn: &mut Connection, records: &[FileRecord]) {
    let tx = conn.transaction().expect("begin tx");
    {
        let mut ins_file = tx
            .prepare_cached(
                "INSERT INTO files (id, root_id, path, filename, ext, size_bytes, mtime, tag, body)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )
            .expect("prepare file insert");
        let mut ins_fts = tx
            .prepare_cached(
                "INSERT INTO files_fts (rowid, filename, body, tag) VALUES (?1, ?2, ?3, ?4)",
            )
            .expect("prepare fts insert");
        for r in records {
            ins_file
                .execute(params![
                    r.id as i64,
                    r.root_id as i64,
                    &r.path,
                    &r.filename,
                    &r.ext,
                    r.size_bytes as i64,
                    r.mtime,
                    &r.tag,
                    &r.body,
                ])
                .expect("insert file");
            ins_fts
                .execute(params![r.id as i64, &r.filename, &r.body, &r.tag])
                .expect("insert fts");
        }
    }
    tx.commit().expect("commit ingest");
}

fn db_total_bytes(db_path: &Path) -> u64 {
    let mut sum = 0u64;
    for suffix in ["", "-wal", "-shm"] {
        let p = format!("{}{}", db_path.display(), suffix);
        if let Ok(m) = fs::metadata(p) {
            sum += m.len();
        }
    }
    sum
}

pub fn run_sqlite_bench(
    records: &[FileRecord],
    db_path: &Path,
    query_iters: usize,
) -> SearchEngineResult {
    let _ = fs::remove_file(db_path);
    let _ = fs::remove_file(format!("{}-wal", db_path.display()));
    let _ = fs::remove_file(format!("{}-shm", db_path.display()));

    let mut conn = Connection::open(db_path).expect("open sqlite db");
    conn.execute_batch(SCHEMA_SQL).expect("init sqlite schema");

    // 1. Bulk ingest
    let t0 = Instant::now();
    ingest_records(&mut conn, records);
    conn.execute_batch("INSERT INTO files_fts(files_fts) VALUES('optimize');")
        .expect("optimize fts");
    let ingest_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let ingest_files_per_sec = records.len() as f64 / (ingest_ms / 1000.0);
    let rss_after_ingest_mb = current_rss_mb();
    let index_bytes = db_total_bytes(db_path);

    // 2. Queries
    let fn_patterns = [
        "architecture_%",
        "budget_%",
        "security_%",
        "café_%",
        "report_%",
        "contract_%",
    ];
    let mut fn_ms = Vec::with_capacity(query_iters);
    {
        let mut stmt = conn
            .prepare_cached("SELECT id, filename FROM files WHERE filename LIKE ?1 LIMIT 50")
            .expect("prep filename query");
        for i in 0..query_iters {
            let pat = fn_patterns[i % fn_patterns.len()];
            let ts = Instant::now();
            let mut rows = stmt.query(params![pat]).expect("run fn query");
            let mut _n = 0usize;
            while rows.next().expect("row").is_some() {
                _n += 1;
            }
            fn_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
        }
    }

    let exts = ["pdf", "md", "docx", "xlsx", "mp4", "png"];
    let tags = ["work", "finance", "legal", "final"];
    let mut meta_ms = Vec::with_capacity(query_iters);
    {
        let mut stmt = conn
            .prepare_cached(
                "SELECT id FROM files
                 WHERE ext = ?1 AND tag = ?2 AND size_bytes > 1000000
                 ORDER BY mtime DESC LIMIT 50",
            )
            .expect("prep meta query");
        for i in 0..query_iters {
            let ts = Instant::now();
            let mut rows = stmt
                .query(params![exts[i % exts.len()], tags[i % tags.len()]])
                .expect("run meta query");
            let mut _n = 0usize;
            while rows.next().expect("row").is_some() {
                _n += 1;
            }
            meta_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
        }
    }

    let fts_queries = [
        "nexus AND architecture",
        "budget AND invoice",
        "security encryption",
        "prototype benchmark",
        "cafe", // diacritic-folded check
        "roadmap timeline",
    ];
    let mut fts_ms = Vec::with_capacity(query_iters);
    {
        let mut stmt = conn
            .prepare_cached(
                "SELECT rowid, bm25(files_fts) AS score
                 FROM files_fts WHERE files_fts MATCH ?1
                 ORDER BY score LIMIT 50",
            )
            .expect("prep fts query");
        for i in 0..query_iters {
            let ts = Instant::now();
            let mut rows = stmt
                .query(params![fts_queries[i % fts_queries.len()]])
                .expect("run fts query");
            let mut _n = 0usize;
            while rows.next().expect("row").is_some() {
                _n += 1;
            }
            fts_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
        }
    }

    // SQLite FTS5 unicode61 supports prefix queries (no built-in Levenshtein fuzzy).
    let prefix_queries = ["arch*", "encr*", "prot*", "bench*", "retr*", "secu*"];
    let mut prefix_ms = Vec::with_capacity(query_iters);
    {
        let mut stmt = conn
            .prepare_cached(
                "SELECT rowid FROM files_fts WHERE files_fts MATCH ?1 LIMIT 50",
            )
            .expect("prep prefix query");
        for i in 0..query_iters {
            let ts = Instant::now();
            let mut rows = stmt
                .query(params![prefix_queries[i % prefix_queries.len()]])
                .expect("run prefix query");
            let mut _n = 0usize;
            while rows.next().expect("row").is_some() {
                _n += 1;
            }
            prefix_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
        }
    }

    let needle_hits: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM files_fts WHERE files_fts MATCH ?1",
            params![PLANTED_NEEDLE],
            |r| r.get(0),
        )
        .expect("needle count");

    // 3. Incremental 1,000 updates (500 update + 250 insert + 250 delete)
    let batch = 500.min(records.len());
    let t_inc = Instant::now();
    {
        let tx = conn.transaction().expect("begin inc tx");
        for i in 0..batch {
            let id = i as i64;
            tx.execute(
                "INSERT INTO files_fts(files_fts, rowid, filename, body, tag)
                 VALUES('delete', ?1, ?2, ?3, ?4)",
                params![id, &records[i].filename, &records[i].body, &records[i].tag],
            )
            .expect("fts del old");
            let new_body = format!("{} updated_token", records[i].body);
            tx.execute(
                "UPDATE files SET body = ?1 WHERE id = ?2",
                params![&new_body, id],
            )
            .expect("update file");
            tx.execute(
                "INSERT INTO files_fts(rowid, filename, body, tag) VALUES(?1, ?2, ?3, ?4)",
                params![id, &records[i].filename, &new_body, &records[i].tag],
            )
            .expect("fts add new");
        }
        let half = batch / 2;
        for i in 0..half {
            let id = (records.len() + i) as i64;
            tx.execute(
                "INSERT INTO files (id, root_id, path, filename, ext, size_bytes, mtime, tag, body)
                 VALUES (?1, 0, '/inc/new.md', 'inc_new.md', 'md', 1024, 1750000000, 'work', 'incremental insert nexus')",
                params![id],
            ).expect("inc insert");
            tx.execute(
                "INSERT INTO files_fts(rowid, filename, body, tag)
                 VALUES (?1, 'inc_new.md', 'incremental insert nexus', 'work')",
                params![id],
            )
            .expect("inc fts insert");
        }
        for i in 0..half {
            let idx = records.len() - 1 - i;
            let id = idx as i64;
            tx.execute(
                "INSERT INTO files_fts(files_fts, rowid, filename, body, tag)
                 VALUES('delete', ?1, ?2, ?3, ?4)",
                params![id, &records[idx].filename, &records[idx].body, &records[idx].tag],
            )
            .expect("inc fts del");
            tx.execute("DELETE FROM files WHERE id = ?1", params![id])
                .expect("inc del");
        }
        tx.commit().expect("commit inc");
    }
    let incremental_1k_ms = t_inc.elapsed().as_secs_f64() * 1000.0;

    // 4. Rebuild FTS5 index from canonical table
    let t_reb = Instant::now();
    conn.execute_batch("INSERT INTO files_fts(files_fts) VALUES('rebuild');")
        .expect("rebuild fts");
    let rebuild_ms = t_reb.elapsed().as_secs_f64() * 1000.0;

    // 5. Integrity check
    let integrity: String = conn
        .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
        .expect("integrity check");

    SearchEngineResult {
        engine: "sqlite_fts5".to_string(),
        count: records.len(),
        ingest_ms,
        ingest_files_per_sec,
        incremental_1k_ms,
        rebuild_ms,
        index_bytes,
        rss_after_ingest_mb,
        integrity_ok: integrity == "ok",
        filename_query: summarize_ms(fn_ms),
        metadata_filter_query: summarize_ms(meta_ms),
        fts_query: summarize_ms(fts_ms),
        fuzzy_or_prefix_query: summarize_ms(prefix_ms),
        needle_hits: needle_hits as usize,
    }
}
