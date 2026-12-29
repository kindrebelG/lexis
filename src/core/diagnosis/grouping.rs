//! Candidate contexts with a test for every boundary, or a refusal to name
//! any. Works on a blind corpus (`application::blind`), so nothing here can
//! have seen where a file lives.

use super::support::{Support, Trial};
use crate::core::contexts::{communities, groups, neighbours, place, summarize, Contexts, Params, Placement};
use crate::core::corpus::Corpus;
use crate::core::diagnosis::sampling::Stream;
use crate::core::contexts::space::vector::Row;
use crate::core::vocabulary::dictionary::Layer;
use crate::ports::SimilarityEngine;
use std::collections::HashMap;

/// Chosen on the dev split of the study (see eval/study).
#[derive(Clone, Debug)]
pub struct Rules {
    pub params: Params,
    /// Below this share of placed files, or this many, nothing is said.
    pub min_coverage: f64,
    pub min_placed: usize,
    /// What a boundary must be worth beyond chance.
    pub min_excess: f64,
    /// Random deals per tested boundary.
    pub draws: usize,
    /// Files taking part in the test of the whole, and of one boundary.
    pub sample: (usize, usize),
    /// Regroupings with some files left out, and one in how many.
    pub redraws: usize,
    pub left_out: usize,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            params: Params::default(),
            min_coverage: 0.5,
            min_placed: 6,
            min_excess: 0.05,
            draws: 10,
            sample: (1200, 400),
            redraws: 16,
            left_out: 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    /// Several groups, each boundary better than chance.
    Candidates,
    /// Words are shared too evenly to draw a line. One context, or several
    /// that speak alike: words cannot tell.
    OneVocabulary,
    /// Too few files say enough.
    TooLittle,
}

/// The weakest boundary of a context: against its closest neighbour.
#[derive(Clone, Copy, Debug)]
pub struct Boundary {
    pub neighbour: usize,
    pub support: Support,
}

/// Two groups the clustering kept apart that chance could have, too.
pub struct Refused {
    /// The context they were merged into.
    pub context: usize,
    /// The words of either half.
    pub halves: [Vec<u32>; 2],
    pub support: Support,
}

pub struct Grouping {
    pub answer: Answer,
    /// Share of files that said enough to be placed.
    pub coverage: f64,
    /// Business words in too many files to tell them apart, most used first.
    /// A context that has most of the files loses its own words this way.
    pub too_common: Vec<u32>,
    /// All groups against chance; `None` when it did not come to that.
    pub support: Option<Support>,
    /// Empty unless the answer is `Candidates`.
    pub contexts: Contexts,
    /// Per context.
    pub boundaries: Vec<Boundary>,
    /// Per context: does it speak about the business, or only machine?
    pub business: Vec<bool>,
    pub refused: Vec<Refused>,
    /// Without an answer: the groups that were found but not supported.
    pub leads: Contexts,
    /// Per file: how often it stayed with its context when others were left
    /// out, 0 to 1.
    pub settled: Vec<Option<f32>>,
}

pub fn group(c: &Corpus, engine: &dyn SimilarityEngine, rules: &Rules) -> Grouping {
    let p = &rules.params;
    let placed = place(c, p);
    let coverage = placed.rows.len() as f64 / c.files.len().max(1) as f64;
    let mut too_common: Vec<u32> = (0..c.vocab.len() as u32)
        .filter(|&t| c.vocab.layer[t as usize] == Layer::Domain && c.vocab.df[t as usize] as f32 > p.max_share * c.files.len() as f32)
        .collect();
    too_common.sort_by_key(|&t| std::cmp::Reverse(c.vocab.df[t as usize]));
    let silent = |answer, support, leads: &[Vec<usize>]| Grouping {
        answer,
        coverage,
        too_common: too_common.clone(),
        support,
        contexts: summarize(c, &placed, &[]),
        boundaries: vec![],
        business: vec![],
        refused: vec![],
        leads: summarize(c, &placed, leads),
        settled: vec![None; c.files.len()],
    };
    if coverage < rules.min_coverage || placed.rows.len() < rules.min_placed {
        return silent(Answer::TooLittle, None, &[]);
    }
    let links = neighbours::link(&placed.rows, placed.space.dims(), None, engine, p);
    let mut found = groups(&communities::louvain(placed.rows.len(), &links, p.resolution), p.min_size);
    if found.len() < 2 {
        return silent(Answer::OneVocabulary, None, &[]);
    }
    let judge = Judge { placed: &placed, engine, rules };
    let whole = judge.support(&found.iter().collect::<Vec<_>>(), rules.sample.0);
    if whole.excess() < rules.min_excess {
        return silent(Answer::OneVocabulary, Some(whole), &found);
    }
    let (boundaries, merged) = judge.settle_boundaries(&mut found);
    if found.len() < 2 {
        return silent(Answer::OneVocabulary, merged.last().map(|m| m.support), &merged.last().map_or(vec![], |m| m.halves.to_vec()));
    }
    let contexts = summarize(c, &placed, &found);
    let business: Vec<bool> = contexts.contexts.iter().map(|k| speaks_business(c, &k.label)).collect();
    if !business.iter().any(|b| *b) {
        return silent(Answer::TooLittle, Some(whole), &[]);
    }
    let refused = merged
        .into_iter()
        .map(|m| Refused {
            context: found.iter().position(|g| g.contains(&m.halves[0][0])).expect("merged into some group"),
            halves: summarize(c, &placed, &m.halves).contexts.into_iter().map(|k| k.label.iter().map(|l| l.0).take(3).collect()).collect::<Vec<_>>().try_into().expect("two halves"),
            support: m.support,
        })
        .collect();
    let settled = settled(&placed, &links, &found, c.files.len(), rules);
    let leads = summarize(c, &placed, &[]);
    Grouping { answer: Answer::Candidates, coverage, too_common, support: Some(whole), contexts, boundaries, business, refused, leads, settled }
}

/// Does most of what sets a group apart come from the business?
fn speaks_business(c: &Corpus, label: &[(u32, f32)]) -> bool {
    let domain: f32 = label.iter().filter(|(t, _)| c.vocab.layer[*t as usize] == Layer::Domain).map(|x| x.1).sum();
    2.0 * domain >= label.iter().map(|x| x.1).sum()
}

struct Merge {
    halves: [Vec<usize>; 2],
    support: Support,
}

struct Judge<'a> {
    placed: &'a Placement,
    engine: &'a dyn SimilarityEngine,
    rules: &'a Rules,
}

impl Judge<'_> {
    fn support(&self, groups: &[&Vec<usize>], sample: usize) -> Support {
        let mut members: Vec<(usize, usize)> = groups.iter().enumerate().flat_map(|(g, m)| m.iter().map(move |&r| (r, g))).collect();
        members.sort();
        let rows: Vec<&Row> = members.iter().map(|m| &self.placed.rows[m.0]).collect();
        let group: Vec<usize> = members.iter().map(|m| m.1).collect();
        let trial = Trial { engine: self.engine, params: &self.rules.params, dims: self.placed.space.dims().max(1), draws: self.rules.draws, sample };
        trial.support(&rows, &group)
    }

    /// Test each group against its closest neighbour and merge the weakest
    /// pair that chance explains, until every boundary left is supported.
    fn settle_boundaries(&self, found: &mut Vec<Vec<usize>>) -> (Vec<Boundary>, Vec<Merge>) {
        let mut merges = vec![];
        // Tests are remembered by their two groups (first member and size).
        let mut tested: HashMap<[(usize, usize); 2], Support> = HashMap::new();
        loop {
            let closest = self.closest(found);
            let mut boundaries = vec![];
            for (g, &neighbour) in closest.iter().enumerate() {
                let (a, b) = (g.min(neighbour), g.max(neighbour));
                let key = [(found[a][0], found[a].len()), (found[b][0], found[b].len())];
                let support = *tested.entry(key).or_insert_with(|| self.support(&[&found[a], &found[b]], self.rules.sample.1));
                boundaries.push(Boundary { neighbour, support });
            }
            let weakest = (0..boundaries.len()).min_by(|&a, &b| boundaries[a].support.excess().total_cmp(&boundaries[b].support.excess()));
            let Some(g) = weakest.filter(|&g| boundaries[g].support.excess() < self.rules.min_excess) else {
                return (boundaries, merges);
            };
            let Boundary { neighbour, support } = boundaries[g];
            let gone = found.remove(g.max(neighbour));
            let kept = &mut found[g.min(neighbour)];
            merges.push(Merge { halves: [kept.clone(), gone.clone()], support });
            kept.extend(gone);
            kept.sort();
            found.sort_by(|a, b| b.len().cmp(&a.len()).then(a[0].cmp(&b[0])));
            if found.len() < 2 {
                return (vec![], merges);
            }
        }
    }

    /// The most similar other group, for every group.
    fn closest(&self, found: &[Vec<usize>]) -> Vec<usize> {
        let dims = self.placed.space.dims();
        let centres: Vec<Vec<f32>> = found
            .iter()
            .map(|g| {
                let mut sum = vec![0f32; dims];
                g.iter().flat_map(|&r| &self.placed.rows[r]).for_each(|&(d, w)| sum[d as usize] += w);
                let norm = sum.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
                sum.iter_mut().for_each(|x| *x /= norm);
                sum
            })
            .collect();
        let alike = |a: usize, b: usize| centres[a].iter().zip(&centres[b]).map(|(x, y)| x * y).sum::<f32>();
        (0..found.len())
            .map(|g| {
                let others = (0..found.len()).filter(|&o| o != g).map(|o| (o, alike(g, o)));
                others.max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0))).map_or(g, |o| o.0)
            })
            .collect()
    }
}

/// Group again and again without some of the files, visiting the rest in
/// another order. A file is settled as often as it lands where most of its
/// context does.
fn settled(placed: &Placement, links: &[neighbours::Link], found: &[Vec<usize>], files: usize, rules: &Rules) -> Vec<Option<f32>> {
    let n = placed.rows.len();
    let mut stream = Stream::new(n as u64);
    let (mut stayed, mut asked) = (vec![0u32; n], vec![0u32; n]);
    for _ in 0..rules.redraws {
        let mut order: Vec<usize> = (0..n).collect();
        stream.shuffle(&mut order);
        order.truncate(n - n / rules.left_out);
        let mut seat = vec![None; n];
        order.iter().enumerate().for_each(|(i, &r)| seat[r] = Some(i as u32));
        let mut kept: Vec<neighbours::Link> =
            links.iter().filter_map(|&(a, b, w)| Some((seat[a as usize]?, seat[b as usize]?, w))).map(|(a, b, w)| (a.min(b), a.max(b), w)).collect();
        kept.sort_by_key(|l| (l.0, l.1));
        let community = communities::louvain(order.len(), &kept, rules.params.resolution);
        for g in found {
            let here: Vec<(usize, u32)> = g.iter().filter_map(|&r| Some((r, community[seat[r]? as usize]))).collect();
            let mut votes: HashMap<u32, usize> = HashMap::new();
            here.iter().for_each(|h| *votes.entry(h.1).or_insert(0) += 1);
            let Some(home) = votes.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map(|v| v.0) else { continue };
            for (r, k) in here {
                asked[r] += 1;
                stayed[r] += u32::from(k == home);
            }
        }
    }
    let mut out = vec![None; files];
    for g in found {
        for &r in g {
            out[placed.files[r]] = Some(if asked[r] == 0 { 0.0 } else { stayed[r] as f32 / asked[r] as f32 });
        }
    }
    out
}
