//! Reproducible `--release` `NXV1` `i8` quantized vector benchmark (`S5-P5.1-02`).
//!
//! Run with: `cargo run --release -p nexus-semantic --example vector_bench`
//! Measures real ingest, `NXV1` SHA-256 save/load, p50/p95/p99 latency, and `recall@10` vs exact `f32`.

use nexus_kernel::{FileId, RootId};
use nexus_semantic::{
    ChunkModality, QuantizedVectorStore, VectorIndex, VectorRecord, VectorSearchFilter, cosine_f32,
};
use std::collections::HashSet;
use std::time::Instant;

const COUNT: usize = 10_000;
const DIM: usize = 384;
const QUERIES: usize = 40;
const TOP_K: usize = 10;

/// Deterministic xorshift64* PRNG (zero deps) for reproducible synthetic embeddings.
struct Rng(u64);
impl Rng {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        let u = (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 40) as f32 / ((1u32 << 24) as f32);
        u * 2.0 - 1.0
    }
}

fn gen_unit_vec(rng: &mut Rng, dim: usize) -> Vec<f32> {
    let mut v: Vec<f32> = (0..dim).map(|_| rng.next_f32()).collect();
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-8);
    for x in &mut v {
        *x /= norm;
    }
    v
}

fn pct(sorted_us: &[u128], p: f64) -> f64 {
    let idx = (((sorted_us.len() - 1) as f64) * p).round() as usize;
    sorted_us[idx.min(sorted_us.len() - 1)] as f64 / 1_000.0
}

fn main() {
    let mut rng = Rng(0xDEAD_BEEF_CAFE_BABEu64);
    let roots = [RootId("r1".into()), RootId("r2".into())];
    let mods = [
        ChunkModality::Text,
        ChunkModality::Ocr,
        ChunkModality::Transcript,
        ChunkModality::Image,
    ];

    let corpus: Vec<Vec<f32>> = (0..COUNT).map(|_| gen_unit_vec(&mut rng, DIM)).collect();
    let queries: Vec<Vec<f32>> = (0..QUERIES).map(|_| gen_unit_vec(&mut rng, DIM)).collect();

    let mut store = QuantizedVectorStore::new("bench-384", DIM).expect("store");
    let t_ingest = Instant::now();
    for (i, vec) in corpus.iter().enumerate() {
        store
            .upsert(VectorRecord {
                chunk_id: (i + 1) as u64,
                file_id: FileId((i + 1) as u64),
                root_id: &roots[i % 2],
                modality: mods[i % mods.len()],
                embedding: vec,
            })
            .expect("upsert");
    }
    let ingest_secs = t_ingest.elapsed().as_secs_f64();

    let t_save = Instant::now();
    let shard = store.save_to_bytes().expect("save");
    let save_ms = t_save.elapsed().as_secs_f64() * 1_000.0;

    let t_load = Instant::now();
    let reloaded = QuantizedVectorStore::load_from_bytes(&shard).expect("load");
    let load_ms = t_load.elapsed().as_secs_f64() * 1_000.0;
    assert_eq!(reloaded.live_count(), COUNT);

    let filter = VectorSearchFilter {
        allowed_roots: None,
        allowed_modalities: None,
        limit: TOP_K,
    };

    let mut latencies_us = Vec::with_capacity(QUERIES);
    let mut recall_sum = 0.0f64;
    for q in &queries {
        let t0 = Instant::now();
        let approx = reloaded.search(q, &filter).expect("search");
        latencies_us.push(t0.elapsed().as_micros());

        let mut exact: Vec<(f32, u64)> = corpus
            .iter()
            .enumerate()
            .map(|(i, v)| (cosine_f32(q, v), (i + 1) as u64))
            .collect();
        exact.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let truth: HashSet<u64> = exact.iter().take(TOP_K).map(|(_, id)| *id).collect();
        let hits = approx
            .iter()
            .filter(|h| truth.contains(&h.chunk_id))
            .count();
        recall_sum += hits as f64 / TOP_K as f64;
    }
    latencies_us.sort_unstable();
    let mean_recall = recall_sum / QUERIES as f64;

    println!(
        "{{\n  \"count\": {COUNT},\n  \"dim\": {DIM},\n  \"queries\": {QUERIES},\n  \"ingest_secs\": {ingest_secs:.3},\n  \"ingest_vecs_per_sec\": {:.1},\n  \"shard_bytes\": {},\n  \"save_ms\": {save_ms:.2},\n  \"load_verify_ms\": {load_ms:.2},\n  \"search_p50_ms\": {:.3},\n  \"search_p95_ms\": {:.3},\n  \"search_p99_ms\": {:.3},\n  \"recall_at_10\": {mean_recall:.4}\n}}",
        COUNT as f64 / ingest_secs.max(1e-6),
        shard.len(),
        pct(&latencies_us, 0.50),
        pct(&latencies_us, 0.95),
        pct(&latencies_us, 0.99),
    );
}
