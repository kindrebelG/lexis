//! The feature space contexts are found in: discriminative terms, weighted
//! by sublinear term frequency × inverse document frequency.

use super::Params;
use crate::core::corpus::{Corpus, FileStat};
use crate::core::contexts::space::vector::{self, Row};
use crate::core::vocabulary::dictionary::Layer;
use std::collections::HashMap;

pub struct FeatureSpace {
    /// The term behind each dimension, strongest first.
    pub terms: Vec<u32>,
    dimension: HashMap<u32, u32>,
}

impl FeatureSpace {
    /// Terms shared by at least two files but by no more than `max_share` of them.
    pub fn of(c: &Corpus, p: &Params) -> Self {
        let n = c.files.len();
        let max_df = ((n as f32) * p.max_share).max(2.0) as u32;
        let admitted = |t: usize| match c.vocab.layer[t] {
            Layer::Domain => true,
            Layer::Technical => p.tech_weight > 0.0,
            Layer::Generic => false,
        };
        let mut ranked: Vec<(u32, f32)> = (0..c.vocab.len())
            .filter(|&t| admitted(t) && c.vocab.df[t] >= 2 && c.vocab.df[t] <= max_df)
            .map(|t| (t as u32, c.vocab.total[t] * c.vocab.idf(t as u32, n)))
            .collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        ranked.truncate(p.max_dims);
        let terms: Vec<u32> = ranked.into_iter().map(|(t, _)| t).collect();
        let dimension = terms.iter().enumerate().map(|(d, &t)| (t, d as u32)).collect();
        FeatureSpace { terms, dimension }
    }

    pub fn dims(&self) -> usize {
        self.terms.len()
    }

    /// Unit vector of one file; `None` when it says too little to be placed.
    pub fn place(&self, c: &Corpus, f: &FileStat, p: &Params) -> Option<Row> {
        let mut row: Row = f
            .terms
            .iter()
            .filter_map(|&(t, w)| {
                let d = *self.dimension.get(&t)?;
                Some((d, emphasis(c, t, p) * (1.0 + w.ln().max(0.0)) * c.vocab.idf(t, c.files.len())))
            })
            .collect();
        if row.len() < p.min_terms {
            return None;
        }
        row.sort_by_key(|x| x.0);
        vector::normalize(&mut row);
        Some(row)
    }
}

/// How strongly a term counts before frequency is considered.
fn emphasis(c: &Corpus, term: u32, p: &Params) -> f32 {
    let base = if c.vocab.layer[term as usize] == Layer::Domain { 1.0 } else { p.tech_weight };
    if p.background_damp > 0.0 {
        let ppm = c.dict.background_rate(&c.vocab.terms[term as usize]) as f32 * 1e6;
        base / (1.0 + ppm / p.background_damp)
    } else {
        base
    }
}
