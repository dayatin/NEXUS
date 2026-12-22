//! Integration tests for `nexus-semantic`: `i8` recall, permissions, compaction, `NXV1`, and RRF.

use nexus_domain::{Availability, FileRef};
use nexus_kernel::{CancelToken, FileId, NexusErrorCode, RootId};
use nexus_search::{NexusSearchIndex, SearchQuery};
use nexus_semantic::{
    ChunkModality, EmbeddingProvider, QuantizedVectorStore, RrfConfig,
    UnavailableEmbeddingProvider, VectorIndex, VectorRecord, VectorSearchFilter, cosine_f32,
    rrf_fuse,
};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

/// Simple deterministic xorshift64 PRNG (zero test dependencies).
struct Rng(u64);

impl Rng {
    fn next_f32(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        ((x >> 40) as f32 / ((1u64 << 24) as f32)) * 2.0 - 1.0
    }

    fn unit_vec(&mut self, dim: usize) -> Vec<f32> {
        let mut v: Vec<f32> = (0..dim).map(|_| self.next_f32()).collect();
        let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        for x in &mut v {
            *x /= norm;
        }
        v
    }
}

fn temp_dir(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("nexus_semantic_{label}_{nanos}"));
    fs::create_dir_all(&dir).expect("mkdir");
    dir
}

#[test]
fn quantized_i8_recall_at_10_and_exact_rerank() {
    let dim = 128usize;
    let count = 400usize;
    let mut rng = Rng(0x00C0_FFEE_1234_5678);
    let root = RootId("root-a".into());
    let mut store = QuantizedVectorStore::new("synth-test-128", dim).expect("store");
    let mut exact_vecs: HashMap<u64, Vec<f32>> = HashMap::with_capacity(count);

    // Create 8 cluster centroids so nearest-neighbor structure is realistic.
    let centroids: Vec<Vec<f32>> = (0..8).map(|_| rng.unit_vec(dim)).collect();
    for i in 0..count {
        let c = &centroids[i % centroids.len()];
        let noise = rng.unit_vec(dim);
        let emb: Vec<f32> = c
            .iter()
            .zip(noise.iter())
            .map(|(a, b)| a + 0.25 * b)
            .collect();
        let cid = (i + 1) as u64;
        store
            .upsert(VectorRecord {
                chunk_id: cid,
                file_id: FileId(cid),
                root_id: &root,
                modality: ChunkModality::Text,
                embedding: &emb,
            })
            .expect("upsert");
        exact_vecs.insert(cid, emb);
    }

    let queries = 20usize;
    let k = 10usize;
    let mut total_hits = 0usize;
    for q_idx in 0..queries {
        let c = &centroids[q_idx % centroids.len()];
        let noise = rng.unit_vec(dim);
        let q: Vec<f32> = c
            .iter()
            .zip(noise.iter())
            .map(|(a, b)| a + 0.20 * b)
            .collect();

        let mut ground_truth: Vec<(f32, u64)> = exact_vecs
            .iter()
            .map(|(&cid, v)| (cosine_f32(&q, v), cid))
            .collect();
        ground_truth.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
        let truth_set: HashSet<u64> = ground_truth.iter().take(k).map(|x| x.1).collect();

        let approx = store
            .search(
                &q,
                &VectorSearchFilter {
                    limit: k,
                    ..VectorSearchFilter::default()
                },
            )
            .expect("search");
        total_hits += approx
            .iter()
            .filter(|h| truth_set.contains(&h.chunk_id))
            .count();

        // Rerank top-30 with exact f32 should match exact top-1.
        let reranked = store
            .search_with_rerank(
                &q,
                &VectorSearchFilter {
                    limit: k,
                    ..VectorSearchFilter::default()
                },
                30,
                |cid| exact_vecs.get(&cid).cloned(),
            )
            .expect("rerank");
        assert_eq!(reranked[0].chunk_id, ground_truth[0].1);
    }

    let recall = total_hits as f32 / (queries * k) as f32;
    assert!(
        recall >= 0.95,
        "expected recall@10 >= 0.95, got {recall:.4}"
    );
}

#[test]
fn permission_prefilter_and_modality_isolation() {
    let mut store = QuantizedVectorStore::new("perm-test", 4).expect("store");
    let root_public = RootId("root-public".into());
    let root_secret = RootId("root-secret".into());

    // Exact match vector sits in secret root; slightly lower matches in public root.
    store
        .upsert(VectorRecord {
            chunk_id: 1,
            file_id: FileId(1),
            root_id: &root_secret,
            modality: ChunkModality::Text,
            embedding: &[1.0, 0.0, 0.0, 0.0],
        })
        .expect("secret");
    store
        .upsert(VectorRecord {
            chunk_id: 2,
            file_id: FileId(2),
            root_id: &root_public,
            modality: ChunkModality::Text,
            embedding: &[0.8, 0.6, 0.0, 0.0],
        })
        .expect("public text");
    store
        .upsert(VectorRecord {
            chunk_id: 3,
            file_id: FileId(3),
            root_id: &root_public,
            modality: ChunkModality::Image,
            embedding: &[0.99, 0.1, 0.0, 0.0],
        })
        .expect("public image");

    // Empty allowed_roots yields zero results.
    let none = store
        .search(
            &[1.0, 0.0, 0.0, 0.0],
            &VectorSearchFilter {
                allowed_roots: Some(HashSet::new()),
                limit: 10,
                ..VectorSearchFilter::default()
            },
        )
        .expect("search empty");
    assert!(none.is_empty());

    // Only public root allowed: secret chunk MUST NEVER appear.
    let pub_hits = store
        .search(
            &[1.0, 0.0, 0.0, 0.0],
            &VectorSearchFilter {
                allowed_roots: Some(HashSet::from([root_public.clone()])),
                limit: 10,
                ..VectorSearchFilter::default()
            },
        )
        .expect("search public");
    assert_eq!(pub_hits.len(), 2);
    assert!(pub_hits.iter().all(|h| h.root_id == root_public));
    assert_eq!(pub_hits[0].chunk_id, 3);

    // Cross-media filter restricting to Image only.
    let img_hits = store
        .search(
            &[1.0, 0.0, 0.0, 0.0],
            &VectorSearchFilter {
                allowed_roots: Some(HashSet::from([root_public, root_secret])),
                allowed_modalities: Some(HashSet::from([ChunkModality::Image])),
                limit: 10,
            },
        )
        .expect("search image");
    assert_eq!(img_hits.len(), 1);
    assert_eq!(img_hits[0].chunk_id, 3);
    assert_eq!(img_hits[0].modality, ChunkModality::Image);
}

#[test]
fn tombstone_compaction_and_nxv1_integrity() {
    let dir = temp_dir("nxv1");
    let shard_path = dir.join("vectors").join("test_d4.nxv");

    let mut store = QuantizedVectorStore::new("nxv1-test", 4).expect("store");
    let r1 = RootId("r1".into());
    let r2 = RootId("r2".into());

    for i in 1..=10u64 {
        let root = if i <= 2 { &r2 } else { &r1 };
        store
            .upsert(VectorRecord {
                chunk_id: i,
                file_id: FileId(i / 2 + 1),
                root_id: root,
                modality: ChunkModality::Transcript,
                embedding: &[1.0, i as f32 * 0.1, 0.0, 0.0],
            })
            .expect("insert");
    }
    assert_eq!(store.live_count(), 10);
    assert_eq!(store.root_table_len(), 2);
    assert!(!store.needs_compaction());

    // Delete file 1 (chunks 1) and chunk 2 -> 2/10 = 20% > 15% compaction threshold.
    assert!(store.delete_chunk(1));
    assert!(!store.delete_chunk(1)); // idempotent
    assert!(store.delete_chunk(2));
    assert_eq!(store.live_count(), 8);
    assert_eq!(store.tombstone_count(), 2);
    assert!(store.needs_compaction());

    // Save before compaction preserves tombstones too.
    store.save_to_path(&shard_path).expect("save shard");
    let loaded = QuantizedVectorStore::load_from_path(&shard_path).expect("load shard");
    assert_eq!(loaded.live_count(), 8);
    assert_eq!(loaded.tombstone_count(), 2);
    assert_eq!(loaded.generation(), store.generation());

    // Compacting reclaims dead slots and prunes unused root r2.
    store.compact();
    assert_eq!(store.live_count(), 8);
    assert_eq!(store.tombstone_count(), 0);
    assert_eq!(store.total_slots(), 8);
    assert_eq!(store.root_table_len(), 1);
    assert!(!store.needs_compaction());

    // Deleting by file removes all chunks for that file.
    assert_eq!(store.delete_file(FileId(3)), 2); // chunks 4 and 5
    assert_eq!(store.live_count(), 6);

    // Flipping a byte in NXV1 payload must fail checksum verification.
    let mut bytes = store.save_to_bytes().expect("bytes");
    let last = bytes.len() - 1;
    bytes[last] ^= 0xFF;
    let err = QuantizedVectorStore::load_from_bytes(&bytes).expect_err("corrupt expected");
    assert_eq!(err.code, NexusErrorCode::CorruptData);

    // Truncated shard and bad magic must fail with CorruptData.
    assert_eq!(
        QuantizedVectorStore::load_from_bytes(b"NXV1")
            .expect_err("trunc")
            .code,
        NexusErrorCode::CorruptData
    );
    let mut bad_magic = store.save_to_bytes().expect("bytes");
    bad_magic[0] = b'X';
    assert_eq!(
        QuantizedVectorStore::load_from_bytes(&bad_magic)
            .expect_err("magic")
            .code,
        NexusErrorCode::CorruptData
    );

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn hybrid_rrf_with_real_tantivy_and_validation_guards() {
    // 1. Real Tantivy lexical search index.
    let lexical_idx = NexusSearchIndex::open_in_ram().expect("tantivy ram");
    let root = RootId("root-docs".into());
    for (id, name, body) in [
        (1u64, "budget.md", "quarterly financial forecast notes"),
        (2u64, "roadmap.md", "architecture milestones and planning"),
        (3u64, "meeting.md", "quarterly sync transcript summary"),
    ] {
        lexical_idx
            .upsert_document(
                &FileRef {
                    id: FileId(id),
                    root_id: root.clone(),
                    rel_path: name.into(),
                    display_name: name.into(),
                    ext: "md".into(),
                    mime: "text/markdown".into(),
                    size_bytes: body.len() as u64,
                    mtime_ms: 1000,
                    content_hash: None,
                    availability: Availability::Online,
                    tags: vec![],
                },
                body,
            )
            .expect("upsert doc");
    }
    let lex_hits = lexical_idx
        .search(&SearchQuery {
            text: "quarterly".into(),
            limit: 10,
            ..SearchQuery::default()
        })
        .expect("lex search");
    assert_eq!(lex_hits.len(), 2);

    // 2. Semantic index where file 3 has two matching chunks (dedup check).
    let mut vec_idx = QuantizedVectorStore::new("hybrid-test", 3).expect("vec");
    vec_idx
        .upsert(VectorRecord {
            chunk_id: 30,
            file_id: FileId(3),
            root_id: &root,
            modality: ChunkModality::Transcript,
            embedding: &[1.0, 0.0, 0.0],
        })
        .expect("v30");
    vec_idx
        .upsert(VectorRecord {
            chunk_id: 31,
            file_id: FileId(3),
            root_id: &root,
            modality: ChunkModality::Text,
            embedding: &[0.98, 0.1, 0.0],
        })
        .expect("v31");
    vec_idx
        .upsert(VectorRecord {
            chunk_id: 20,
            file_id: FileId(2),
            root_id: &root,
            modality: ChunkModality::Text,
            embedding: &[0.7, 0.7, 0.0],
        })
        .expect("v20");

    let sem_hits = vec_idx
        .search(
            &[1.0, 0.0, 0.0],
            &VectorSearchFilter {
                allowed_roots: Some(HashSet::from([root.clone()])),
                limit: 10,
                ..VectorSearchFilter::default()
            },
        )
        .expect("sem search");

    let fused = rrf_fuse(&lex_hits, &sem_hits, &RrfConfig::default());
    // File 3 appears in BOTH lexical and semantic -> must rank #1 with best chunk 30.
    assert_eq!(fused[0].file_id, FileId(3));
    assert_eq!(fused[0].best_chunk_id, Some(30));
    assert_eq!(fused[0].best_modality, Some(ChunkModality::Transcript));
    assert!(fused[0].lexical_rank.is_some());
    assert_eq!(fused[0].semantic_rank, Some(1));
    // File 2 is semantic rank #2 (chunk 31 deduplicated!).
    let f2 = fused
        .iter()
        .find(|h| h.file_id == FileId(2))
        .expect("file 2");
    assert_eq!(f2.semantic_rank, Some(2));
    assert_eq!(f2.best_chunk_id, Some(20));

    // 3. Reject NaN, Inf, zero vector, and dim mismatch.
    for bad in [
        vec![f32::NAN, 1.0, 0.0],
        vec![f32::INFINITY, 0.0, 0.0],
        vec![0.0, 0.0, 0.0],
        vec![1.0, 0.0],
    ] {
        let err = vec_idx
            .upsert(VectorRecord {
                chunk_id: 99,
                file_id: FileId(99),
                root_id: &root,
                modality: ChunkModality::Text,
                embedding: &bad,
            })
            .expect_err("invalid expected");
        assert_eq!(err.code, NexusErrorCode::InvalidArgument);
    }

    // 4. UnavailableEmbeddingProvider returns honest ModelUnavailable.
    let provider = UnavailableEmbeddingProvider::new("no local model installed");
    let err = provider
        .embed_batch(&["hello"], &CancelToken::new())
        .expect_err("unavailable expected");
    assert_eq!(err.code, NexusErrorCode::ModelUnavailable);
}
