//! The semantic map: a 2-D embedding of the most important terms, placed so
//! that words used in the same files sit near each other. Classical MDS
//! (power iteration) for the initial layout, then stress refinement.

use crate::core::corpus::Corpus;
use crate::core::contexts::Contexts;
use crate::core::vocabulary::dictionary::Layer;
use crate::core::contexts::space::vector::{self, Row};
use crate::ports::SimilarityEngine;

pub struct MapTerm {
    pub term: u32,
    pub x: f32,
    pub y: f32,
    pub ctx: Option<usize>,
    pub weight: f32,
}

pub fn build(c: &Corpus, ctx: &Contexts, engine: &dyn SimilarityEngine, n_domain: usize, n_tech: usize) -> Vec<MapTerm> {
    let nf = c.files.len();
    let score = |t: u32| c.vocab.total[t as usize] * c.vocab.idf(t, nf);
    let pick = |layer: Layer, n: usize| {
        let mut v: Vec<u32> = (0..c.vocab.len() as u32)
            .filter(|&t| c.vocab.layer[t as usize] == layer && c.vocab.df[t as usize] >= 2)
            .collect();
        v.sort_by(|&a, &b| score(b).total_cmp(&score(a)).then(a.cmp(&b)));
        v.truncate(n);
        v
    };
    let mut terms = pick(Layer::Domain, n_domain);
    terms.extend(pick(Layer::Technical, n_tech));
    if terms.len() < 3 {
        return vec![];
    }

    // Term vectors over files.
    let index: std::collections::HashMap<u32, usize> = terms.iter().enumerate().map(|(i, &t)| (t, i)).collect();
    let mut rows: Vec<Row> = vec![vec![]; terms.len()];
    let mut ctx_mass: Vec<Vec<f32>> = vec![vec![0.0; ctx.contexts.len()]; terms.len()];
    for (fi, f) in c.files.iter().enumerate() {
        for &(t, w) in &f.terms {
            if let Some(&i) = index.get(&t) {
                rows[i].push((fi as u32, 1.0 + w.ln().max(0.0)));
                if let Some(cx) = ctx.file_ctx[fi] {
                    ctx_mass[i][cx] += w;
                }
            }
        }
    }
    rows.iter_mut().for_each(vector::normalize);
    let n = rows.len();
    let s = engine.gram(&rows, nf);

    // Target distances on the unit sphere: d = sqrt(2 - 2cos).
    let dist: Vec<f32> = s.iter().map(|&v| (2.0 - 2.0 * v.clamp(-1.0, 1.0)).max(0.0).sqrt()).collect();
    let mut pos = classical_mds(&dist, n);
    refine(&mut pos, &dist, n, 200);

    // Normalise into [-1, 1].
    let (mut minx, mut maxx, mut miny, mut maxy) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
    for p in &pos {
        minx = minx.min(p[0]);
        maxx = maxx.max(p[0]);
        miny = miny.min(p[1]);
        maxy = maxy.max(p[1]);
    }
    let sx = (maxx - minx).max(1e-6) / 2.0;
    let sy = (maxy - miny).max(1e-6) / 2.0;

    terms
        .iter()
        .enumerate()
        .map(|(i, &t)| {
            let total: f32 = ctx_mass[i].iter().sum();
            let best = ctx_mass[i].iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1).then(b.0.cmp(&a.0)));
            let ctx = best.filter(|(_, m)| total > 0.0 && **m / total >= 0.4).map(|(j, _)| j);
            MapTerm {
                term: t,
                x: (pos[i][0] - minx) / sx - 1.0,
                y: (pos[i][1] - miny) / sy - 1.0,
                ctx,
                weight: score(t),
            }
        })
        .collect()
}

/// Classical MDS to 2-D via power iteration on the double-centred matrix.
fn classical_mds(dist: &[f32], n: usize) -> Vec<[f32; 2]> {
    let mut b: Vec<f32> = dist.iter().map(|d| -0.5 * d * d).collect();
    let row_mean: Vec<f32> = (0..n).map(|i| b[i * n..(i + 1) * n].iter().sum::<f32>() / n as f32).collect();
    let all_mean = row_mean.iter().sum::<f32>() / n as f32;
    for i in 0..n {
        for j in 0..n {
            b[i * n + j] = b[i * n + j] - row_mean[i] - row_mean[j] + all_mean;
        }
    }
    let mut coords = vec![[0f32; 2]; n];
    let mut found: Vec<(Vec<f32>, f32)> = vec![];
    for axis in 0..2 {
        // Deterministic start vector.
        let mut v: Vec<f32> = (0..n).map(|i| ((i * 7919 + axis * 104729) % 1000) as f32 / 1000.0 - 0.5).collect();
        let mut lambda = 0.0;
        for _ in 0..300 {
            for (u, _) in &found {
                let d: f32 = v.iter().zip(u).map(|(a, b)| a * b).sum();
                v.iter_mut().zip(u).for_each(|(a, b)| *a -= d * b);
            }
            let mut w = vec![0f32; n];
            for i in 0..n {
                w[i] = (0..n).map(|j| b[i * n + j] * v[j]).sum();
            }
            let norm = w.iter().map(|x| x * x).sum::<f32>().sqrt();
            if norm < 1e-9 {
                break;
            }
            lambda = norm;
            v = w.into_iter().map(|x| x / norm).collect();
        }
        let scale = lambda.max(0.0).sqrt();
        for i in 0..n {
            coords[i][axis] = v[i] * scale;
        }
        found.push((v, lambda));
    }
    coords
}

/// A few rounds of stress-majorisation-style gradient steps so local
/// neighbourhoods match the target distances better than linear MDS.
fn refine(pos: &mut [[f32; 2]], dist: &[f32], n: usize, iters: usize) {
    for it in 0..iters {
        let lr = 0.05 * (1.0 - it as f32 / iters as f32) + 0.005;
        let mut grad = vec![[0f32; 2]; n];
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let dx = pos[i][0] - pos[j][0];
                let dy = pos[i][1] - pos[j][1];
                let d = (dx * dx + dy * dy).sqrt().max(1e-4);
                let target = dist[i * n + j];
                // Weight near pairs more: local structure is what we read.
                let w = 1.0 / (target * target + 0.05);
                let g = w * (d - target) / d;
                grad[i][0] += g * dx;
                grad[i][1] += g * dy;
            }
        }
        let scale = lr / n as f32;
        for i in 0..n {
            pos[i][0] -= scale * grad[i][0];
            pos[i][1] -= scale * grad[i][1];
        }
    }
}
