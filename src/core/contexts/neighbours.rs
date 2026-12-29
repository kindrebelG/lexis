//! The neighbour graph: which files are most alike. Works on the raw feature
//! vectors, or on a latent or embedding-enriched version of them.

use super::Params;
use crate::core::contexts::space::embedding::Embeddings;
use crate::core::contexts::space::latent;
use crate::core::contexts::space::vector::Row;
use crate::ports::SimilarityEngine;
use std::collections::HashMap;

/// An undirected link between two rows.
pub type Link = (u32, u32, f32);

/// Link every row to its nearest neighbours, sorted by row.
/// `words` holds an embedding per dimension, when embeddings are in use.
pub fn link(rows: &[Row], dims: usize, words: Option<WordVectors>, engine: &dyn SimilarityEngine, p: &Params) -> Vec<Link> {
    if rows.is_empty() {
        return vec![];
    }
    let nearest = if let Some(words) = words {
        let enriched: Vec<Row> = rows.iter().map(|r| words.enrich(r, dims, p.embed)).collect();
        engine.knn(&enriched, dims + words.dim, p.k)
    } else if p.latent > 0 {
        let projected = latent::project(rows, dims, p.latent);
        let rank = projected.first().map_or(1, |r| r.len().max(1));
        engine.knn(&projected, rank, p.k)
    } else {
        engine.knn(rows, dims.max(1), p.k)
    };

    let mut strongest: HashMap<(u32, u32), f32> = HashMap::new();
    for (i, list) in nearest.iter().enumerate() {
        let i = i as u32;
        for &(j, s) in list.iter().filter(|(_, s)| *s >= p.min_sim) {
            let e = strongest.entry((i.min(j), i.max(j))).or_insert(0.0);
            *e = e.max(s);
        }
    }
    let mut links: Vec<Link> = strongest.into_iter().map(|((a, b), w)| (a, b, w)).collect();
    links.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));
    links
}

/// One embedding per feature dimension.
pub struct WordVectors {
    dim: usize,
    of: Vec<Option<Vec<f32>>>,
}

impl WordVectors {
    pub fn new<'a>(e: &Embeddings, words: impl Iterator<Item = &'a str>) -> Self {
        WordVectors { dim: e.dim, of: words.map(|w| e.word(w)).collect() }
    }

    /// Append the row's mean word meaning, holding `share` of its similarity.
    fn enrich(&self, row: &Row, dims: usize, share: f32) -> Row {
        let (own, meaning) = ((1.0 - share).sqrt(), share.sqrt());
        let mut dense = vec![0f32; self.dim];
        for &(d, w) in row {
            if let Some(v) = &self.of[d as usize] {
                dense.iter_mut().zip(v).for_each(|(o, x)| *o += w * x);
            }
        }
        let norm = dense.iter().map(|x| x * x).sum::<f32>().sqrt();
        let mut out: Row = row.iter().map(|&(d, w)| (d, w * own)).collect();
        if norm > 1e-9 {
            out.extend(dense.iter().enumerate().map(|(i, x)| ((dims + i) as u32, x / norm * meaning)));
        }
        out
    }
}
