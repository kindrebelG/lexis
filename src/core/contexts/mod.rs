//! Bounded-context discovery: files become vectors over the vocabulary, a
//! nearest-neighbour graph links similar files, and community detection
//! groups them. Deterministic: fixed iteration order.

pub mod communities;
pub mod features;
pub mod neighbours;
pub mod space;

use crate::core::corpus::Corpus;
use crate::core::contexts::space::embedding::Embeddings;
use crate::core::contexts::space::vector::{self, Row};
use crate::ports::SimilarityEngine;
use features::FeatureSpace;
use neighbours::WordVectors;
use std::collections::HashMap;

pub struct Context {
    pub files: Vec<usize>,
    /// Terms that set this context apart (term id, weight), best first.
    pub label: Vec<(u32, f32)>,
    /// Mean similarity of a member to the centre.
    pub cohesion: f32,
    /// The module most of its files live in...
    pub home: usize,
    /// ...and how many modules they are spread over.
    pub spread: usize,
}

pub struct Straddle {
    pub file: usize,
    pub own: usize,
    pub other: usize,
    pub ratio: f32,
}

pub struct Contexts {
    pub contexts: Vec<Context>,
    pub file_ctx: Vec<Option<usize>>,
    pub straddles: Vec<Straddle>,
    pub dims: usize,
    /// Files that said enough to be placed.
    pub placed: usize,
}

#[derive(Clone, Debug)]
pub struct Params {
    pub max_dims: usize,
    pub k: usize,
    pub min_sim: f32,
    pub resolution: f32,
    pub min_size: usize,
    /// Words in more than this share of all files tell nothing apart.
    pub max_share: f32,
    /// A file needs at least this many feature terms to be placed.
    pub min_terms: usize,
    /// Weight of technical vocabulary in file vectors (0 = business only).
    pub tech_weight: f32,
    /// Damp words that are common in library code (`user`, `message`):
    /// weight × 1 / (1 + ppm / damp). 0 disables.
    pub background_damp: f32,
    /// Build the neighbour graph in a latent space of this many dimensions
    /// (0 = on the feature vectors themselves).
    pub latent: usize,
    /// Share of similarity taken from word embeddings (0 = off; needs a
    /// model). Lets `invoice` and `billing` count as related.
    pub embed: f32,
    /// Files to leave out of clustering, judged by path.
    pub leave_out: Option<fn(&str) -> bool>,
}

/// Defaults chosen with `lexis grade-contexts` on two planted six-repo
/// monorepos (see eval/README.md).
impl Default for Params {
    fn default() -> Self {
        Params {
            max_dims: 4096,
            k: 12,
            min_sim: 0.12,
            resolution: 1.0,
            min_size: 3,
            max_share: 0.5,
            min_terms: 2,
            tech_weight: 0.3,
            background_damp: 0.0,
            latent: 0,
            embed: 0.0,
            leave_out: None,
        }
    }
}

/// The files that said enough to be placed, as vectors.
pub struct Placement {
    pub space: FeatureSpace,
    pub rows: Vec<Row>,
    /// The file behind each row.
    pub files: Vec<usize>,
}

pub fn place(c: &Corpus, p: &Params) -> Placement {
    let space = FeatureSpace::of(c, p);
    let mut rows: Vec<Row> = Vec::new();
    let mut files: Vec<usize> = Vec::new();
    for (fi, f) in c.files.iter().enumerate() {
        if p.leave_out.is_some_and(|skip| skip(&f.path)) {
            continue;
        }
        if let Some(row) = space.place(c, f, p) {
            rows.push(row);
            files.push(fi);
        }
    }
    Placement { space, rows, files }
}

pub fn discover(c: &Corpus, engine: &dyn SimilarityEngine, p: &Params, embeddings: Option<&Embeddings>) -> Contexts {
    let placed = place(c, p);
    let Placement { space, rows, .. } = &placed;
    let words = embeddings
        .filter(|_| p.embed > 0.0)
        .map(|e| WordVectors::new(e, space.terms.iter().map(|&t| c.vocab.terms[t as usize].as_str())));
    let links = neighbours::link(rows, space.dims(), words, engine, p);
    summarize(c, &placed, &groups(&communities::louvain(rows.len(), &links, p.resolution), p.min_size))
}

/// Describe a division that is known already.
pub fn given(c: &Corpus, division: &[Vec<String>], p: &Params) -> Contexts {
    let placed = place(c, &Params { min_terms: 1, ..p.clone() });
    let row: HashMap<&str, usize> = placed.files.iter().enumerate().map(|(r, &f)| (c.files[f].path.as_str(), r)).collect();
    let groups: Vec<Vec<usize>> = division.iter().map(|g| g.iter().filter_map(|p| row.get(p.as_str()).copied()).collect()).filter(|g: &Vec<usize>| !g.is_empty()).collect();
    summarize(c, &placed, &groups)
}

/// Describe groups of rows: what sets each apart, and who stands between two.
pub fn summarize(c: &Corpus, placed: &Placement, groups: &[Vec<usize>]) -> Contexts {
    let Placement { space, rows, files: row_file } = placed;
    let everywhere = mean(rows, 0..rows.len(), space.dims());
    let mut centres: Vec<Row> = Vec::new();
    let mut contexts = Vec::new();
    for g in groups {
        let here = mean(rows, g.iter().copied(), space.dims());
        let mut centre: Row = here.iter().enumerate().filter(|(_, w)| **w > 0.0).map(|(d, w)| (d as u32, *w)).collect();
        vector::normalize(&mut centre);
        let mut label: Vec<(u32, f32)> =
            here.iter().enumerate().map(|(d, w)| (space.terms[d], w - everywhere[d])).filter(|x| x.1 > 0.0).collect();
        label.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        label.truncate(12);
        let cohesion = g.iter().map(|&r| vector::dot(&rows[r], &centre)).sum::<f32>() / g.len() as f32;
        contexts.push(describe(c, g.iter().map(|&r| row_file[r]).collect(), label, cohesion));
        centres.push(centre);
    }

    let mut file_ctx = vec![None; c.files.len()];
    let mut straddles = Vec::new();
    for (own, g) in groups.iter().enumerate() {
        for &r in g {
            file_ctx[row_file[r]] = Some(own);
            straddles.extend(straddle(&rows[r], own, &centres).map(|(other, ratio)| Straddle { file: row_file[r], own, other, ratio }));
        }
    }
    straddles.sort_by(|a, b| b.ratio.total_cmp(&a.ratio));

    Contexts { contexts, file_ctx, straddles, dims: space.dims(), placed: rows.len() }
}

/// Members of each community that is large enough, largest first.
pub fn groups(community: &[u32], min_size: usize) -> Vec<Vec<usize>> {
    let mut members: HashMap<u32, Vec<usize>> = HashMap::new();
    for (row, &id) in community.iter().enumerate() {
        members.entry(id).or_default().push(row);
    }
    let mut groups: Vec<Vec<usize>> = members.into_values().filter(|g| g.len() >= min_size).collect();
    groups.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
    groups
}

fn mean(rows: &[Row], members: impl ExactSizeIterator<Item = usize>, dims: usize) -> Vec<f32> {
    let n = members.len().max(1) as f32;
    let mut sum = vec![0f32; dims];
    for r in members {
        for &(d, w) in &rows[r] {
            sum[d as usize] += w;
        }
    }
    sum.iter_mut().for_each(|s| *s /= n);
    sum
}

fn describe(c: &Corpus, files: Vec<usize>, label: Vec<(u32, f32)>, cohesion: f32) -> Context {
    let mut homes: HashMap<usize, usize> = HashMap::new();
    for &f in &files {
        *homes.entry(c.files[f].module).or_insert(0) += 1;
    }
    let home = homes.iter().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0))).map_or(0, |(m, _)| *m);
    Context { files, label, cohesion, home, spread: homes.len() }
}

/// The closest foreign context, when it is almost as close as the own one.
fn straddle(row: &Row, own: usize, centres: &[Row]) -> Option<(usize, f32)> {
    let closeness = vector::dot(row, &centres[own]);
    let (other, s) = centres
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != own)
        .map(|(i, centre)| (i, vector::dot(row, centre)))
        .max_by(|a, b| a.1.total_cmp(&b.1))?;
    (s >= 0.2 && closeness > 0.0 && s >= 0.8 * closeness).then(|| (other, s / closeness))
}
