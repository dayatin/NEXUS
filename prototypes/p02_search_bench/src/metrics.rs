//! Timing, percentile, RSS memory, and directory-size helpers.

use serde::Serialize;
use std::fs;
use std::path::Path;
use sysinfo::{Pid, ProcessesToUpdate, System};

#[derive(Clone, Debug, Serialize)]
pub struct LatencyStats {
    pub count: usize,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub mean_ms: f64,
}

pub fn summarize_ms(mut samples: Vec<f64>) -> LatencyStats {
    assert!(!samples.is_empty(), "latency sample list must not be empty");
    samples.sort_by(|a, b| a.total_cmp(b));
    let n = samples.len();
    let idx = |p: f64| -> usize { ((n as f64 * p).ceil() as usize).saturating_sub(1).min(n - 1) };
    let mean_ms = samples.iter().sum::<f64>() / n as f64;
    LatencyStats {
        count: n,
        p50_ms: samples[idx(0.50)],
        p95_ms: samples[idx(0.95)],
        p99_ms: samples[idx(0.99)],
        mean_ms,
    }
}

pub fn current_rss_mb() -> f64 {
    let Ok(mut sys) = System::new() else {
        return 0.0;
    };
    let pid = Pid::from_u32(std::process::id());
    sys.refresh_processes(ProcessesToUpdate::Some(&[pid]), true);
    sys.process(pid)
        .map(|p| p.memory() as f64 / (1024.0 * 1024.0))
        .unwrap_or(0.0)
}

pub fn dir_size_bytes(path: &Path) -> u64 {
    if !path.exists() {
        return 0;
    }
    if path.is_file() {
        return fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    }
    let mut total = 0u64;
    if let Ok(entries) = fs::read_dir(path) {
        for entry in entries.flatten() {
            let p = entry.path();
            if p.is_dir() {
                total += dir_size_bytes(&p);
            } else if let Ok(m) = entry.metadata() {
                total += m.len();
            }
        }
    }
    total
}

#[derive(Clone, Debug, Serialize)]
pub struct SearchEngineResult {
    pub engine: String,
    pub count: usize,
    pub ingest_ms: f64,
    pub ingest_files_per_sec: f64,
    pub incremental_1k_ms: f64,
    pub rebuild_ms: f64,
    pub index_bytes: u64,
    pub rss_after_ingest_mb: f64,
    pub integrity_ok: bool,
    pub filename_query: LatencyStats,
    pub metadata_filter_query: LatencyStats,
    pub fts_query: LatencyStats,
    pub fuzzy_or_prefix_query: LatencyStats,
    pub needle_hits: usize,
}
