//! Synthetic vector search benchmark: exact f32 scan, i8 scalar-quantized scan, and pure-Rust HNSW.
//! NOTE: Synthetic clustered vectors test latency, RAM, footprint, and ANN recall@10 vs exact f32 —
//! NOT real semantic model quality.

use crate::corpus::Rng;
use crate::metrics::{LatencyStats, current_rss_mb, summarize_ms};
use instant_distance::{Builder, Point, Search};
use serde::Serialize;
use std::collections::HashSet;
use std::time::Instant;

#[derive(Clone, Debug, Serialize)]
pub struct VectorEngineResult {
    pub backend: String,
    pub count: usize,
    pub dim: usize,
    pub build_ms: f64,
    pub approx_index_bytes: u64,
    pub rss_after_build_mb: f64,
    pub query_k10: LatencyStats,
    pub recall_at_10: f64,
    pub skipped_reason: Option<String>,
}

#[derive(Clone)]
struct VecPoint(Vec<f32>);

impl Point for VecPoint {
    fn distance(&self, other: &Self) -> f32 {
        // Cosine distance on unit-normalized vectors: 1 - dot(a, b)
        let mut dot = 0.0f32;
        for (a, b) in self.0.iter().zip(other.0.iter()) {
            dot += a * b;
        }
        1.0 - dot
    }
}

fn normalize(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-12);
    for x in v.iter_mut() {
        *x /= norm;
    }
}

fn gen_clustered_vectors(count: usize, dim: usize, seed: u64) -> (Vec<f32>, Vec<Vec<f32>>) {
    let mut rng = Rng::new(seed);
    let num_clusters = 32usize;
    let mut centroids = vec![0.0f32; num_clusters * dim];
    for c in 0..num_clusters {
        let slice = &mut centroids[c * dim..(c + 1) * dim];
        for x in slice.iter_mut() {
            *x = rng.next_f32_signed();
        }
        normalize(slice);
    }

    // Flat contiguous matrix for fast cache-friendly exact scan.
    let mut data = vec![0.0f32; count * dim];
    for i in 0..count {
        let c = (rng.next_u64() as usize) % num_clusters;
        let centroid = &centroids[c * dim..(c + 1) * dim];
        let row = &mut data[i * dim..(i + 1) * dim];
        for d in 0..dim {
            row[d] = centroid[d] + 0.35 * rng.next_f32_signed();
        }
        normalize(row);
    }

    let queries: Vec<Vec<f32>> = (0..40)
        .map(|_| {
            let c = (rng.next_u64() as usize) % num_clusters;
            let centroid = &centroids[c * dim..(c + 1) * dim];
            let mut q = vec![0.0f32; dim];
            for d in 0..dim {
                q[d] = centroid[d] + 0.35 * rng.next_f32_signed();
            }
            normalize(&mut q);
            q
        })
        .collect();

    (data, queries)
}

fn top_k_exact_f32(data: &[f32], dim: usize, query: &[f32], k: usize) -> Vec<usize> {
    let count = data.len() / dim;
    let mut best: Vec<(f32, usize)> = Vec::with_capacity(k + 1);
    for i in 0..count {
        let row = &data[i * dim..(i + 1) * dim];
        let mut dot = 0.0f32;
        for d in 0..dim {
            dot += row[d] * query[d];
        }
        if best.len() < k {
            best.push((dot, i));
            if best.len() == k {
                best.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
        } else if dot > best[0].0 {
            best[0] = (dot, i);
            best.sort_by(|a, b| a.0.total_cmp(&b.0));
        }
    }
    best.into_iter().rev().map(|(_, idx)| idx).collect()
}

fn quantize_i8(data: &[f32]) -> (Vec<i8>, f32) {
    let max_abs = data
        .iter()
        .fold(0.0f32, |acc, &x| acc.max(x.abs()))
        .max(1e-8);
    let scale = 127.0 / max_abs;
    let q = data
        .iter()
        .map(|&x| (x * scale).round().clamp(-127.0, 127.0) as i8)
        .collect();
    (q, scale)
}

fn top_k_i8(data: &[i8], dim: usize, query: &[i8], k: usize) -> Vec<usize> {
    let count = data.len() / dim;
    let mut best: Vec<(i32, usize)> = Vec::with_capacity(k + 1);
    for i in 0..count {
        let row = &data[i * dim..(i + 1) * dim];
        let mut dot = 0i32;
        for d in 0..dim {
            dot += row[d] as i32 * query[d] as i32;
        }
        if best.len() < k {
            best.push((dot, i));
            if best.len() == k {
                best.sort_by_key(|x| x.0);
            }
        } else if dot > best[0].0 {
            best[0] = (dot, i);
            best.sort_by_key(|x| x.0);
        }
    }
    best.into_iter().rev().map(|(_, idx)| idx).collect()
}

fn recall_at_k(truth: &[Vec<usize>], approx: &[Vec<usize>], k: usize) -> f64 {
    let mut hits = 0usize;
    for (t, a) in truth.iter().zip(approx.iter()) {
        let set: HashSet<usize> = t.iter().copied().take(k).collect();
        hits += a.iter().take(k).filter(|id| set.contains(id)).count();
    }
    hits as f64 / (truth.len() * k) as f64
}

pub fn run_vector_bench(count: usize, dim: usize, hnsw_max: usize) -> Vec<VectorEngineResult> {
    let k = 10usize;
    let (data, queries) = gen_clustered_vectors(count, dim, 42);
    let mut out = Vec::new();

    // 1. Exact f32 brute-force scan
    let rss_f32 = current_rss_mb();
    let mut f32_ms = Vec::with_capacity(queries.len());
    let mut truth = Vec::with_capacity(queries.len());
    for q in &queries {
        let ts = Instant::now();
        let res = top_k_exact_f32(&data, dim, q, k);
        f32_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
        truth.push(res);
    }
    out.push(VectorEngineResult {
        backend: "exact_f32_scan".to_string(),
        count,
        dim,
        build_ms: 0.0,
        approx_index_bytes: (data.len() * 4) as u64,
        rss_after_build_mb: rss_f32,
        query_k10: summarize_ms(f32_ms),
        recall_at_10: 1.0,
        skipped_reason: None,
    });

    // 2. Scalar-quantized i8 scan
    let t_q = Instant::now();
    let (qdata, scale) = quantize_i8(&data);
    let q_build_ms = t_q.elapsed().as_secs_f64() * 1000.0;
    let rss_i8 = current_rss_mb();
    let mut i8_ms = Vec::with_capacity(queries.len());
    let mut i8_hits = Vec::with_capacity(queries.len());
    for q in &queries {
        let qq: Vec<i8> = q
            .iter()
            .map(|&x| (x * scale).round().clamp(-127.0, 127.0) as i8)
            .collect();
        let ts = Instant::now();
        let res = top_k_i8(&qdata, dim, &qq, k);
        i8_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
        i8_hits.push(res);
    }
    out.push(VectorEngineResult {
        backend: "quantized_i8_scan".to_string(),
        count,
        dim,
        build_ms: q_build_ms,
        approx_index_bytes: qdata.len() as u64,
        rss_after_build_mb: rss_i8,
        query_k10: summarize_ms(i8_ms),
        recall_at_10: recall_at_k(&truth, &i8_hits, k),
        skipped_reason: None,
    });
    drop(qdata);

    // 3. Pure-Rust HNSW (instant-distance)
    if count <= hnsw_max {
        let points: Vec<VecPoint> = data
            .chunks_exact(dim)
            .map(|chunk| VecPoint(chunk.to_vec()))
            .collect();
        let values: Vec<usize> = (0..count).collect();
        let t_h = Instant::now();
        let hnsw = Builder::default().ef_construction(100).build(points, values);
        let h_build_ms = t_h.elapsed().as_secs_f64() * 1000.0;
        let rss_h = current_rss_mb();
        let mut h_ms = Vec::with_capacity(queries.len());
        let mut h_hits = Vec::with_capacity(queries.len());
        let mut search = Search::default();
        for q in &queries {
            let qp = VecPoint(q.clone());
            let ts = Instant::now();
            let res: Vec<usize> = hnsw
                .search(&qp, &mut search)
                .take(k)
                .map(|item| *item.value)
                .collect();
            h_ms.push(ts.elapsed().as_secs_f64() * 1000.0);
            h_hits.push(res);
        }
        // Estimate raw vectors + ~64B graph adjacency overhead per node
        let est_bytes = (count * (dim * 4 + 64)) as u64;
        out.push(VectorEngineResult {
            backend: "hnsw_instant_distance".to_string(),
            count,
            dim,
            build_ms: h_build_ms,
            approx_index_bytes: est_bytes,
            rss_after_build_mb: rss_h,
            query_k10: summarize_ms(h_ms),
            recall_at_10: recall_at_k(&truth, &h_hits, k),
            skipped_reason: None,
        });
    } else {
        out.push(VectorEngineResult {
            backend: "hnsw_instant_distance".to_string(),
            count,
            dim,
            build_ms: 0.0,
            approx_index_bytes: 0,
            rss_after_build_mb: 0.0,
            query_k10: summarize_ms(vec![0.0]),
            recall_at_10: 0.0,
            skipped_reason: Some(format!("count {count} > --hnsw-max {hnsw_max}")),
        });
    }

    out
}

#[cfg(test)]
pub fn sanity_check_recall() -> (f64, f64) {
    let res = run_vector_bench(500, 64, 500);
    (res[1].recall_at_10, res[2].recall_at_10)
}
