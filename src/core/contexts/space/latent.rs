//! Latent semantic analysis: a deterministic randomised truncated SVD of the
//! file × term TF-IDF matrix. Files that use related (not identical) words
//! land near each other in the latent space.

use crate::core::contexts::space::vector::{normalize, Row};
use rayon::prelude::*;

/// Project sparse, L2-normalised rows into `rank` latent dimensions.
/// Returns dense rows (as `Row` with every dimension), L2-normalised.
pub fn project(rows: &[Row], dim: usize, rank: usize) -> Vec<Row> {
    let n = rows.len();
    if n == 0 || dim == 0 {
        return vec![];
    }
    let l = (rank + 16).min(n).min(dim).max(1);

    // Ω: dim × l, deterministic pseudo-random in [-1, 1].
    let mut state = 0x9E3779B97F4A7C15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f32 / (1u64 << 53) as f32 * 2.0 - 1.0
    };
    let omega: Vec<f32> = (0..dim * l).map(|_| next()).collect();

    // Y = X Ω  (n × l)
    let mut y = mul_sparse_dense(rows, &omega, l);
    orthonormalize(&mut y, n, l);
    // Two power iterations sharpen the spectrum: Y = X (Xᵀ Y).
    for _ in 0..2 {
        let z = mul_sparse_t_dense(rows, &y, dim, l);
        y = mul_sparse_dense(rows, &z, l);
        orthonormalize(&mut y, n, l);
    }
    // B = Qᵀ X (l × dim), via Xᵀ Q (dim × l).
    let bt = mul_sparse_t_dense(rows, &y, dim, l);
    // BBᵀ = (Xᵀ Q)ᵀ (Xᵀ Q): l × l.
    let mut g = vec![0f32; l * l];
    for i in 0..l {
        for j in i..l {
            let s: f32 = (0..dim).map(|k| bt[k * l + i] * bt[k * l + j]).sum();
            g[i * l + j] = s;
            g[j * l + i] = s;
        }
    }
    let (vals, vecs) = jacobi_eigen(&mut g, l);
    let mut order: Vec<usize> = (0..l).collect();
    order.sort_by(|&a, &b| vals[b].total_cmp(&vals[a]));
    let r = rank.min(l);

    // Embedding = Q · U_b · Σ  (n × r)
    (0..n)
        .into_par_iter()
        .map(|i| {
            let q = &y[i * l..(i + 1) * l];
            let mut row: Row = order[..r]
                .iter()
                .enumerate()
                .map(|(c, &e)| {
                    let sigma = vals[e].max(0.0).sqrt();
                    let v: f32 = (0..l).map(|k| q[k] * vecs[k * l + e]).sum();
                    (c as u32, v * sigma)
                })
                .collect();
            normalize(&mut row);
            row
        })
        .collect()
}

/// X (n × dim, sparse) · D (dim × l, dense row-major) -> n × l.
fn mul_sparse_dense(rows: &[Row], d: &[f32], l: usize) -> Vec<f32> {
    let mut out = vec![0f32; rows.len() * l];
    out.par_chunks_mut(l).zip(rows.par_iter()).for_each(|(o, row)| {
        for &(c, w) in row {
            let src = &d[c as usize * l..(c as usize + 1) * l];
            for (x, s) in o.iter_mut().zip(src) {
                *x += w * s;
            }
        }
    });
    out
}

/// Xᵀ (dim × n) · Y (n × l) -> dim × l.
fn mul_sparse_t_dense(rows: &[Row], y: &[f32], dim: usize, l: usize) -> Vec<f32> {
    let mut out = vec![0f32; dim * l];
    for (i, row) in rows.iter().enumerate() {
        let src = &y[i * l..(i + 1) * l];
        for &(c, w) in row {
            let dst = &mut out[c as usize * l..(c as usize + 1) * l];
            for (x, s) in dst.iter_mut().zip(src) {
                *x += w * s;
            }
        }
    }
    out
}

/// Modified Gram-Schmidt on the columns of an n × l row-major matrix.
fn orthonormalize(m: &mut [f32], n: usize, l: usize) {
    for j in 0..l {
        for p in 0..j {
            let d: f32 = (0..n).map(|i| m[i * l + j] * m[i * l + p]).sum();
            for i in 0..n {
                m[i * l + j] -= d * m[i * l + p];
            }
        }
        let norm = (0..n).map(|i| m[i * l + j] * m[i * l + j]).sum::<f32>().sqrt();
        let inv = if norm > 1e-12 { 1.0 / norm } else { 0.0 };
        for i in 0..n {
            m[i * l + j] *= inv;
        }
    }
}

/// Cyclic Jacobi eigen-decomposition of a symmetric l × l matrix.
/// Returns (eigenvalues, eigenvectors as columns, row-major).
fn jacobi_eigen(a: &mut [f32], l: usize) -> (Vec<f32>, Vec<f32>) {
    let mut v = vec![0f32; l * l];
    for i in 0..l {
        v[i * l + i] = 1.0;
    }
    for _sweep in 0..60 {
        let off: f32 = (0..l).flat_map(|i| (0..l).filter(move |&j| j != i).map(move |j| (i, j))).map(|(i, j)| a[i * l + j].powi(2)).sum();
        if off < 1e-10 {
            break;
        }
        for p in 0..l {
            for q in p + 1..l {
                let apq = a[p * l + q];
                if apq.abs() < 1e-12 {
                    continue;
                }
                let theta = (a[q * l + q] - a[p * l + p]) / (2.0 * apq);
                let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..l {
                    let akp = a[k * l + p];
                    let akq = a[k * l + q];
                    a[k * l + p] = c * akp - s * akq;
                    a[k * l + q] = s * akp + c * akq;
                }
                for k in 0..l {
                    let apk = a[p * l + k];
                    let aqk = a[q * l + k];
                    a[p * l + k] = c * apk - s * aqk;
                    a[q * l + k] = s * apk + c * aqk;
                }
                for k in 0..l {
                    let vkp = v[k * l + p];
                    let vkq = v[k * l + q];
                    v[k * l + p] = c * vkp - s * vkq;
                    v[k * l + q] = s * vkp + c * vkq;
                }
            }
        }
    }
    ((0..l).map(|i| a[i * l + i]).collect(), v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::contexts::space::vector::dot;

    #[test]
    fn related_files_are_close() {
        // Two topics; files 0/1 share no word but co-occur with word 1.
        let mut rows: Vec<Row> = vec![
            vec![(0, 1.0), (1, 1.0)],
            vec![(1, 1.0), (2, 1.0)],
            vec![(0, 1.0), (2, 1.0)],
            vec![(5, 1.0), (6, 1.0)],
            vec![(6, 1.0), (7, 1.0)],
            vec![(5, 1.0), (7, 1.0)],
        ];
        rows.iter_mut().for_each(normalize);
        let z = project(&rows, 8, 2);
        assert!(dot(&z[0], &z[1]) > 0.8);
        assert!(dot(&z[0], &z[4]).abs() < 0.3);
    }
}
