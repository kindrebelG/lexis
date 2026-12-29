//! How much it says that two documents share a name: `list_display`, which
//! everybody writes, says little.

use crate::core::reading::naming::Naming;
use std::collections::{BTreeMap, BTreeSet};

/// A name in more files than this, or this share of them, is everybody's.
const EVERYBODY: (usize, f32) = (6, 0.02);
/// With fewer names in common, at least one has to be theirs: three admin
/// pages are alike in what every admin page says.
const MUCH: usize = 10;

pub struct Rarity<'a> {
    /// name -> the documents that have it.
    files: BTreeMap<&'a str, usize>,
    all: usize,
}

impl<'a> Rarity<'a> {
    pub fn among(namings: &'a [Naming]) -> Self {
        let mut files: BTreeMap<&str, usize> = BTreeMap::new();
        for n in namings {
            let names: BTreeSet<&str> = n.names().collect();
            names.into_iter().for_each(|n| *files.entry(n).or_insert(0) += 1);
        }
        Rarity { files, all: namings.len() }
    }

    /// How many documents have it.
    pub fn files(&self, name: &str) -> usize {
        self.files.get(name).copied().unwrap_or(0)
    }

    pub fn is_everybodys(&self, name: &str) -> bool {
        let everybody = EVERYBODY.0.max((EVERYBODY.1 * self.all as f32) as usize);
        self.files.get(name).is_some_and(|f| *f > everybody)
    }

    /// Of all that the two say, the share that both say; rare names count more.
    pub fn alike(&self, a: &BTreeSet<String>, b: &BTreeSet<String>) -> f32 {
        if a.intersection(b).count() < MUCH && a.intersection(b).all(|n| self.is_everybodys(n)) {
            return 0.0;
        }
        self.weight(a.intersection(b)) / self.weight(a.union(b)).max(1e-6)
    }

    fn weight<'n>(&self, names: impl Iterator<Item = &'n String>) -> f32 {
        names.map(|n| self.of(n)).sum()
    }

    /// The fewer have it, the more it says.
    pub fn of(&self, name: &str) -> f32 {
        (self.all as f32 / self.files.get(name).copied().unwrap_or(1) as f32).ln_1p()
    }
}
