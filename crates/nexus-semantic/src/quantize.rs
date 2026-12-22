//! Symmetric `i8` scalar quantization and similarity helpers (`ADR-004`).

use nexus_kernel::{NexusError, NexusErrorCode, NexusResult};

/// Minimum L2 norm accepted for non-degenerate embeddings.
const MIN_NORM: f32 = 1.0e-12;

/// Validate finite values, expected dimension, and return an L2-normalized copy.
pub fn validate_and_normalize(vec: &[f32], expected_dim: usize) -> NexusResult<Vec<f32>> {
    if expected_dim == 0 {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "embedding dimension must be > 0",
            false,
        ));
    }
    if vec.len() != expected_dim {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            format!(
                "embedding dimension mismatch: expected {expected_dim}, got {}",
                vec.len()
            ),
            false,
        ));
    }
    let mut sum_sq = 0.0f64;
    for &x in vec {
        if !x.is_finite() {
            return Err(NexusError::new(
                NexusErrorCode::InvalidArgument,
                "embedding contains non-finite value (NaN or Inf)",
                false,
            ));
        }
        let xf = x as f64;
        sum_sq += xf * xf;
    }
    let norm = sum_sq.sqrt() as f32;
    if !norm.is_finite() || norm < MIN_NORM {
        return Err(NexusError::new(
            NexusErrorCode::InvalidArgument,
            "embedding norm is zero or degenerate",
            false,
        ));
    }
    Ok(vec.iter().map(|&x| x / norm).collect())
}

/// Symmetrically quantize a validated unit vector to `i8`, returning `(quantized, scale)`.
///
/// Reconstructed approximation is `quantized[i] as f32 * scale`.
pub fn quantize_symmetric_i8(unit_vec: &[f32]) -> (Vec<i8>, f32) {
    let mut max_abs = 0.0f32;
    for &x in unit_vec {
        let a = x.abs();
        if a > max_abs {
            max_abs = a;
        }
    }
    if max_abs < MIN_NORM {
        return (vec![0i8; unit_vec.len()], 0.0);
    }
    let scale = max_abs / 127.0;
    let inv_scale = 127.0 / max_abs;
    let q = unit_vec
        .iter()
        .map(|&x| (x * inv_scale).round().clamp(-127.0, 127.0) as i8)
        .collect();
    (q, scale)
}

/// Compute exact integer dot product and candidate squared L2 norm for `i8` cosine similarity.
pub fn dot_and_norm_i8(query: &[i8], candidate: &[i8]) -> (i32, i32) {
    debug_assert_eq!(query.len(), candidate.len());
    let mut dot = 0i32;
    let mut cand_norm_sq = 0i32;
    for (&x, &y) in query.iter().zip(candidate.iter()) {
        let yi = y as i32;
        dot += (x as i32) * yi;
        cand_norm_sq += yi * yi;
    }
    (dot, cand_norm_sq)
}

/// Compute exact integer dot product between two equal-length `i8` vectors.
pub fn dot_i8_i32(a: &[i8], b: &[i8]) -> i32 {
    debug_assert_eq!(a.len(), b.len());
    let mut acc = 0i32;
    for (&x, &y) in a.iter().zip(b.iter()) {
        acc += (x as i32) * (y as i32);
    }
    acc
}

/// Compute exact `f32` cosine similarity between two equal-length vectors.
pub fn cosine_f32(a: &[f32], b: &[f32]) -> f32 {
    debug_assert_eq!(a.len(), b.len());
    let mut dot = 0.0f64;
    let mut na = 0.0f64;
    let mut nb = 0.0f64;
    for (&x, &y) in a.iter().zip(b.iter()) {
        let xf = x as f64;
        let yf = y as f64;
        dot += xf * yf;
        na += xf * xf;
        nb += yf * yf;
    }
    let denom = (na * nb).sqrt();
    if denom < MIN_NORM as f64 {
        return 0.0;
    }
    (dot / denom) as f32
}
