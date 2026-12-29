//! What is measured for one arm on one case.

use crate::arms::{Arm, Partition};
use crate::generate::{cosmetic, scrambled, transplanted, Case, Expect, Layout};
use crate::render::{render, Dress};
use lexis::core::grading::partition::{alike, score, Score};
use std::time::Instant;

pub struct Row {
    pub case: String,
    pub family: &'static str,
    pub scale: usize,
    pub expect: Expect,
    pub arm: &'static str,
    /// Against the truth, in the family's own layout and two others.
    pub native: Score,
    pub layered: Score,
    pub shuffled: Score,
    /// Same partition when only the documents' places changed.
    pub relayout: Option<f64>,
    /// Same partition of the rest when 10% of the documents are gone (mean
    /// and worst of the draws).
    pub drop_mean: Option<f64>,
    pub drop_worst: Option<f64>,
    /// Same partition after a change without meaning.
    pub cosmetic: Option<f64>,
    /// A rewritten document followed its new context (None: nothing to follow).
    pub followed: Option<bool>,
    /// Groups found where all contexts were scrambled away.
    pub scrambled_groups: usize,
    pub repeatable: bool,
    pub ms: f64,
}

const DROPS: usize = 3;

pub fn measure(case: &Case, arm: Arm) -> Row {
    let truth = case.truth();
    let texts = render(case, Layout::Native, Dress::Tidy);
    let start = Instant::now();
    let native = arm.partition(&texts);
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let layered = arm.partition(&render(case, Layout::Layered, Dress::Tidy));
    let shuffled = arm.partition(&render(case, Layout::Shuffled, Dress::Tidy));
    let mixed = scrambled(case);
    let drops: Vec<f64> = (0..DROPS).filter_map(|n| dropped(case, arm, &texts, &native, n)).collect();
    Row {
        case: case.id.clone(),
        family: case.family,
        scale: case.docs.len(),
        expect: case.expect,
        arm: arm.name(),
        relayout: alike(&native, &shuffled),
        drop_mean: mean(drops.iter().copied()),
        drop_worst: drops.iter().copied().reduce(f64::min),
        cosmetic: alike(&native, &arm.partition(&render(&cosmetic(case), Layout::Native, Dress::Loose))),
        followed: follows(case, arm, &native),
        scrambled_groups: score(&arm.partition(&render(&mixed, Layout::Shuffled, Dress::Tidy)), &truth).groups,
        repeatable: arm.partition(&texts) == native,
        native: score(&native, &truth),
        layered: score(&layered, &truth),
        shuffled: score(&shuffled, &truth),
        ms,
    }
}

pub fn mean(xs: impl Iterator<Item = f64>) -> Option<f64> {
    let (n, sum) = xs.fold((0, 0.0), |(n, sum), x| (n + 1, sum + x));
    (n > 0).then(|| sum / n as f64)
}

fn dropped(case: &Case, arm: Arm, texts: &[(String, String)], full: &Partition, draw: usize) -> Option<f64> {
    let mut order: Vec<usize> = (0..texts.len()).collect();
    case.rng(&format!("drop {draw}")).shuffle(&mut order);
    let mut kept = order.split_off((texts.len() / 10).max(1));
    kept.sort();
    let rest: Vec<(String, String)> = kept.iter().map(|&i| texts[i].clone()).collect();
    let before: Partition = kept.iter().map(|&i| full[i]).collect();
    alike(&before, &arm.partition(&rest))
}

/// Rewrite one document to another context's words: does it end up in the
/// group most of that context is in? Only asked when that group is not the
/// one it was in already.
fn follows(case: &Case, arm: Arm, before: &Partition) -> Option<bool> {
    let (changed, doc, context) = transplanted(case)?;
    let after = arm.partition(&render(&changed, Layout::Native, Dress::Tidy));
    let home = |p: &Partition| {
        let mut votes = std::collections::BTreeMap::new();
        for (i, d) in changed.docs.iter().enumerate().filter(|(i, d)| *i != doc && d.context == context) {
            if let Some(g) = p[i] {
                *votes.entry(g).or_insert(0) += 1;
            }
            let _ = d;
        }
        votes.into_iter().max_by_key(|v| v.1).map(|v| v.0)
    };
    (home(before).is_some() && home(before) != before[doc]).then(|| home(&after).is_some() && home(&after) == after[doc])
}
