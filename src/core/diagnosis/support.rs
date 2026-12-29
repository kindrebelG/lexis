//! Is there really a boundary? Clustering always finds groups, also in noise.
//! So the words are dealt again: every file keeps its number of words, every
//! word its number of files, and only which words occur *together* is left to
//! chance. A boundary is supported when the groups found in the code stand
//! further apart than the groups the same method finds in that noise.

use crate::core::contexts::{communities, neighbours, Params};
use crate::core::diagnosis::sampling::Stream;
use crate::core::contexts::space::vector::{self, Row};
use crate::ports::SimilarityEngine;
use std::collections::{BTreeMap, HashSet};

/// How far apart groups stand, found and by chance.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Support {
    /// Mean, over files, of similarity to the own group (without the file
    /// itself) minus similarity to the closest other group.
    pub margin: f64,
    pub margin_by_chance: f64,
    /// Share of the links between similar files that stay inside a group,
    /// beyond what the sizes of the groups explain: 1 is all of them.
    /// (Modularity divided by its maximum for these sizes. Modularity itself
    /// cannot be compared between two large and ten small groups.)
    pub closure: f64,
    pub closure_by_chance: f64,
}

impl Support {
    /// By how much both measures beat the best of the chance draws.
    pub fn excess(&self) -> f64 {
        (self.margin - self.margin_by_chance).min(self.closure - self.closure_by_chance)
    }
}

pub struct Trial<'a> {
    pub engine: &'a dyn SimilarityEngine,
    pub params: &'a Params,
    pub dims: usize,
    /// How often the words are dealt again.
    pub draws: usize,
    /// At most this many files take part.
    pub sample: usize,
}

impl Trial<'_> {
    /// `group[i]` is the group of `rows[i]`.
    pub fn support(&self, rows: &[&Row], group: &[usize]) -> Support {
        let step = rows.len().div_ceil(self.sample).max(1);
        let group: Vec<usize> = group.iter().copied().step_by(step).collect();
        let rows: Vec<Row> = rows.iter().step_by(step).map(|r| (*r).clone()).collect();
        let (margin, closure) = self.apart(&rows, |_| group);
        let mut stream = Stream::new(rows.len() as u64);
        let mut chance = (f64::MIN, f64::MIN);
        for _ in 0..self.draws {
            let dealt = deal_again(&rows, &mut stream);
            let regroup = |links: &[neighbours::Link]| {
                communities::louvain(dealt.len(), links, self.params.resolution).into_iter().map(|c| c as usize).collect()
            };
            let (m, q) = self.apart(&dealt, regroup);
            chance = (chance.0.max(m), chance.1.max(q));
        }
        Support { margin, margin_by_chance: chance.0, closure, closure_by_chance: chance.1 }
    }

    fn apart(&self, rows: &[Row], grouping: impl FnOnce(&[neighbours::Link]) -> Vec<usize>) -> (f64, f64) {
        let links = neighbours::link(rows, self.dims, None, self.engine, self.params);
        let group = grouping(&links);
        (margin(rows, &group, self.dims, self.params.min_size), closure(&links, &group))
    }
}

fn margin(rows: &[Row], group: &[usize], dims: usize, min_size: usize) -> f64 {
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (r, &g) in group.iter().enumerate() {
        members.entry(g).or_default().push(r);
    }
    members.retain(|_, m| m.len() >= min_size);
    let sums: Vec<(Vec<f32>, f32)> = members
        .values()
        .map(|m| {
            let mut sum = vec![0f32; dims];
            m.iter().flat_map(|&r| &rows[r]).for_each(|&(d, w)| sum[d as usize] += w);
            let squared = sum.iter().map(|x| x * x).sum();
            (sum, squared)
        })
        .collect();
    let (mut total, mut n) = (0f64, 0usize);
    for (g, m) in members.values().enumerate() {
        for &r in m {
            let along = |g: usize| rows[r].iter().map(|&(d, w)| sums[g].0[d as usize] * w).sum::<f32>();
            let here = along(g);
            // The group's centre once this file (a unit vector) is taken out.
            let own = (here - 1.0) / (sums[g].1 - 2.0 * here + 1.0).max(1e-9).sqrt();
            let other = (0..sums.len()).filter(|&o| o != g).map(|o| along(o) / sums[o].1.max(1e-9).sqrt()).fold(0f32, f32::max);
            total += (own - other) as f64;
            n += 1;
        }
    }
    if n == 0 { 0.0 } else { total / n as f64 }
}

fn closure(links: &[neighbours::Link], group: &[usize]) -> f64 {
    let all: f64 = links.iter().map(|l| l.2 as f64).sum();
    if all == 0.0 {
        return 0.0;
    }
    let mut inside = 0f64;
    let mut degree: BTreeMap<usize, f64> = BTreeMap::new();
    for &(a, b, w) in links {
        let (a, b) = (group[a as usize], group[b as usize]);
        if a == b {
            inside += w as f64;
        }
        *degree.entry(a).or_insert(0.0) += w as f64;
        *degree.entry(b).or_insert(0.0) += w as f64;
    }
    let expected: f64 = degree.values().map(|d| (d / (2.0 * all)).powi(2)).sum();
    if expected >= 1.0 { 0.0 } else { (inside / all - expected) / (1.0 - expected) }
}

/// Swaps tried per word occurrence; enough to lose the original arrangement.
const SWAPS: usize = 6;

/// Exchange words between files at random; a word takes its weight along.
fn deal_again(rows: &[Row], stream: &mut Stream) -> Vec<Row> {
    let mut cards: Vec<(u32, u32, f32)> = rows.iter().enumerate().flat_map(|(r, row)| row.iter().map(move |&(d, w)| (r as u32, d, w))).collect();
    let mut held: HashSet<(u32, u32)> = cards.iter().map(|c| (c.0, c.1)).collect();
    for _ in 0..cards.len() * SWAPS {
        let (i, j) = (stream.below(cards.len()), stream.below(cards.len()));
        let ((a, word_a, wa), (b, word_b, wb)) = (cards[i], cards[j]);
        if a == b || word_a == word_b || held.contains(&(a, word_b)) || held.contains(&(b, word_a)) {
            continue;
        }
        held.remove(&(a, word_a));
        held.remove(&(b, word_b));
        held.insert((a, word_b));
        held.insert((b, word_a));
        (cards[i], cards[j]) = ((a, word_b, wb), (b, word_a, wa));
    }
    let mut out: Vec<Row> = vec![vec![]; rows.len()];
    for (r, d, w) in cards {
        out[r as usize].push((d, w));
    }
    for row in &mut out {
        row.sort_by_key(|x| x.0);
        vector::normalize(row);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closure_does_not_depend_on_sizes() {
        let clique = |from: u32, n: u32| (from..from + n).flat_map(move |a| (a + 1..from + n).map(move |b| (a, b, 1.0)));
        let links: Vec<neighbours::Link> = clique(0, 9).chain(clique(9, 3)).collect();
        let group: Vec<usize> = (0..12).map(|r| usize::from(r >= 9)).collect();
        assert!((closure(&links, &group) - 1.0).abs() < 1e-9);
        assert_eq!(closure(&links, &[0; 12]), 0.0);
    }

    #[test]
    fn dealing_again_keeps_both_margins() {
        let rows: Vec<Row> = (0..12u32).map(|r| (0..4).map(|k| ((r / 6) * 6 + (r + k) % 6, 0.5)).collect::<Row>()).map(|mut r: Row| { r.sort_by_key(|x| x.0); r }).collect();
        let dealt = deal_again(&rows, &mut Stream::new(1));
        let spread = |rows: &[Row]| {
            let mut n = [0; 12];
            rows.iter().flatten().for_each(|x| n[x.0 as usize] += 1);
            n
        };
        assert_eq!(spread(&rows), spread(&dealt));
        assert!(rows.iter().zip(&dealt).all(|(a, b)| a.len() == b.len()));
        assert_ne!(rows, dealt);
    }
}
