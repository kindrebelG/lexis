//! Scoring a found partition against the truth, or two found partitions
//! against each other, with agreement corrected for chance. A score that is
//! undefined is `None`, never zero: a truth with one class says nothing about
//! agreement, and is judged by how much the found partition splits it.

use std::collections::HashMap;

/// `None` for an item left out of every group.
pub type Groups = [Option<usize>];

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Score {
    pub items: usize,
    pub classes: usize,
    pub groups: usize,
    /// Share of items placed in some group.
    pub coverage: f64,
    /// Adjusted Rand index over the placed items.
    pub ari: Option<f64>,
    /// The same with every unplaced item as a group of its own.
    pub ari_all: Option<f64>,
    /// Of the placed pairs that belong together, the share pulled apart.
    pub false_splits: Option<f64>,
    /// Of the placed pairs that belong apart, the share put together.
    pub false_merges: Option<f64>,
    /// Share of all items in the largest group.
    pub largest: f64,
    /// Share of all items that are alone in their group or in none.
    pub singletons: f64,
}

impl Score {
    /// Groups found minus classes present.
    pub fn count_error(&self) -> i64 {
        self.groups as i64 - self.classes as i64
    }

    /// Nothing was really partitioned: fewer than two groups, or everything
    /// on its own. Agreement of such a result is not evidence of anything.
    pub fn degenerate(&self) -> bool {
        self.groups < 2 || self.singletons >= 1.0
    }
}

pub fn score(found: &Groups, truth: &[usize]) -> Score {
    let n = truth.len();
    let placed: Vec<(usize, usize)> = found.iter().zip(truth).filter_map(|(f, t)| f.map(|f| (f, *t))).collect();
    let loners = found.len();
    let everyone: Vec<(usize, usize)> =
        found.iter().zip(truth).enumerate().map(|(i, (f, t))| (f.map_or(loners + i, |f| f), *t)).collect();
    let sizes = tally(placed.iter().map(|p| p.0));
    let alone = n - placed.len() + sizes.values().filter(|&&s| s == 1).count();
    let share = |x: usize| if n == 0 { 0.0 } else { x as f64 / n as f64 };
    let pairs = Pairs::of(&placed);
    Score {
        items: n,
        classes: tally(truth.iter().copied()).len(),
        groups: sizes.len(),
        coverage: share(placed.len()),
        ari: pairs.ari(),
        ari_all: Pairs::of(&everyone).ari(),
        false_splits: ratio(pairs.second - pairs.both, pairs.second),
        false_merges: ratio(pairs.first - pairs.both, pairs.all - pairs.second),
        largest: share(sizes.values().copied().max().unwrap_or(0)),
        singletons: share(alone),
    }
}

/// How alike two found partitions are over the items both of them place:
/// their adjusted Rand index, where identical trivial partitions count as 1.
/// `None` when they have no two items in common.
pub fn alike(a: &Groups, b: &Groups) -> Option<f64> {
    let both: Vec<(usize, usize)> = a.iter().zip(b).filter_map(|(a, b)| Some(((*a)?, (*b)?))).collect();
    let pairs = Pairs::of(&both);
    (both.len() > 1).then(|| pairs.adjusted().unwrap_or(1.0))
}

fn tally(items: impl Iterator<Item = usize>) -> HashMap<usize, usize> {
    let mut m = HashMap::new();
    for i in items {
        *m.entry(i).or_insert(0) += 1;
    }
    m
}

fn ratio(part: f64, whole: f64) -> Option<f64> {
    (whole > 0.0).then(|| part / whole)
}

/// Pairs of items put together: by the first partition, the second, both.
struct Pairs {
    first: f64,
    second: f64,
    both: f64,
    all: f64,
}

impl Pairs {
    fn of(items: &[(usize, usize)]) -> Pairs {
        let choose = |n: usize| (n * n.saturating_sub(1)) as f64 / 2.0;
        let mut joint: HashMap<(usize, usize), usize> = HashMap::new();
        for &pair in items {
            *joint.entry(pair).or_insert(0) += 1;
        }
        Pairs {
            first: tally(items.iter().map(|p| p.0)).into_values().map(choose).sum(),
            second: tally(items.iter().map(|p| p.1)).into_values().map(choose).sum(),
            both: joint.into_values().map(choose).sum(),
            all: choose(items.len()),
        }
    }

    /// Undefined when the second partition (the truth) does not divide the
    /// items at all, or divides them into nothing but singletons.
    fn ari(&self) -> Option<f64> {
        if self.all == 0.0 || self.second == self.all || self.second == 0.0 { None } else { self.adjusted() }
    }

    fn adjusted(&self) -> Option<f64> {
        let expected = self.first * self.second / self.all;
        let best = (self.first + self.second) / 2.0;
        (best != expected).then(|| (self.both - expected) / (best - expected))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRUTH: [usize; 6] = [0, 0, 0, 1, 1, 1];

    #[test]
    fn agreement_is_corrected_for_chance() {
        let right = score(&[7, 7, 7, 3, 3, 3].map(Some), &TRUTH);
        assert_eq!((right.ari, right.false_splits, right.false_merges, right.count_error()), (Some(1.0), Some(0.0), Some(0.0), 0));
        // Known value: scikit-learn adjusted_rand_score([0,0,1,2],[0,0,1,1]).
        let known = score(&[0, 0, 1, 2].map(Some), &[0, 0, 1, 1]);
        assert!((known.ari.unwrap() - 0.5714285714).abs() < 1e-9);
    }

    #[test]
    fn trivial_controls_score_nothing_and_are_marked() {
        let alone = score(&[0, 1, 2, 3, 4, 5].map(Some), &TRUTH);
        assert_eq!((alone.ari, alone.false_splits, alone.singletons, alone.degenerate()), (Some(0.0), Some(1.0), 1.0, true));
        let heap = score(&[0; 6].map(Some), &TRUTH);
        assert_eq!((heap.ari, heap.false_merges, heap.largest, heap.degenerate()), (Some(0.0), Some(1.0), 1.0, true));
    }

    #[test]
    fn one_class_has_no_agreement_to_measure() {
        let s = score(&[0, 0, 1, 1].map(Some), &[5; 4]);
        assert_eq!((s.ari, s.false_merges, s.count_error()), (None, None, 1));
        assert!(s.false_splits.unwrap() > 0.6);
    }

    #[test]
    fn unplaced_items_cost_coverage_and_ari_all() {
        let s = score(&[Some(0), Some(0), None, Some(1), Some(1), None], &TRUTH);
        assert_eq!(s.ari, Some(1.0));
        assert!(s.ari_all.unwrap() < 0.6 && (s.coverage - 2.0 / 3.0).abs() < 1e-9);
    }

    #[test]
    fn identical_heaps_are_alike() {
        assert_eq!(alike(&[Some(0); 3], &[Some(4); 3]), Some(1.0));
        assert_eq!(alike(&[0, 1, 1].map(Some), &[Some(4); 3]), Some(0.0), "a split is not like a heap, either way round");
        assert_eq!(alike(&[Some(4); 3], &[0, 1, 1].map(Some)), Some(0.0));
        assert_eq!(alike(&[None; 3], &[Some(4); 3]), None);
    }
}
