//! The order directories stand in, worked out from who uses whom: the ones
//! at the top use others and are used by none. Not what the layout intends,
//! but what the code does.

use super::boundaries::{between, side};
use super::Scene;
use crate::core::audit::links::places::{directory, holds};
use crate::core::vocabulary::dictionary::Layer;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

pub struct Part {
    pub path: String,
    pub files: usize,
    /// Of the links its files have, the share that stay inside.
    pub inside: f32,
    /// What it speaks of and the parts beside it do not.
    pub about: Vec<String>,
    /// 0 is the machine, 100 the subject. `None` when it says too little.
    pub altitude: Option<u32>,
}

pub struct Layers {
    pub path: String,
    /// From the top down; parts in one row do not need each other's order.
    pub rows: Vec<Vec<Part>>,
    /// Parts no link leads to or from.
    pub apart: Vec<String>,
}

/// Directories with at least this many linked parts have an order to show.
const PARTS: usize = 3;
const FILES: usize = 2;

pub fn find(s: &Scene) -> Vec<Layers> {
    let mut beside: BTreeMap<&str, BTreeMap<(&str, &str), usize>> = BTreeMap::new();
    for ((a, b), links) in between(s) {
        beside.entry(directory(a)).or_default().insert((a, b), links.len());
    }
    let mut found: Vec<Layers> = beside.par_iter().filter_map(|(above, uses)| order(s, above, uses)).collect();
    found.sort_by_key(|l| (std::cmp::Reverse(l.rows.iter().flatten().map(|p| p.files).sum::<usize>()), l.path.clone()));
    found
}

fn order(s: &Scene, above: &str, uses: &BTreeMap<(&str, &str), usize>) -> Option<Layers> {
    let parts: BTreeSet<&str> = uses.keys().flat_map(|k| [k.0, k.1]).collect();
    if parts.len() < PARTS {
        return None;
    }
    // Only the prevailing direction counts; a tie has none.
    let net = |a: &str, b: &str| uses.get(&(a, b)).copied().unwrap_or(0) as i64 - uses.get(&(b, a)).copied().unwrap_or(0) as i64;
    let mut left = parts.clone();
    let mut rows = vec![];
    while !left.is_empty() {
        let pressed = |p: &str| left.iter().map(|o| net(o, p).max(0)).sum::<i64>();
        let least = left.iter().map(|p| pressed(p)).min().unwrap_or(0);
        // In a circle nobody is free: take the one least used.
        let row: Vec<&str> = left.iter().copied().filter(|p| pressed(p) == least).take(if least == 0 { usize::MAX } else { 1 }).collect();
        row.iter().for_each(|p| {
            left.remove(p);
        });
        rows.push(row.iter().map(|p| part(s, p, &parts)).collect());
    }
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    s.corpus.files.iter().filter(|f| holds(above, &f.path)).filter_map(|f| side(&f.path, above)).for_each(|p| *counts.entry(p).or_insert(0) += 1);
    let apart = counts.into_iter().filter(|(p, n)| *n >= FILES && !parts.contains(p)).map(|(p, _)| p.to_string()).collect();
    Some(Layers { path: above.to_string(), rows, apart })
}

fn part(s: &Scene, path: &str, beside: &BTreeSet<&str>) -> Part {
    let c = s.corpus;
    let within = s.below(path);
    let (mut inside, mut all) = (0usize, 0usize);
    for (user, used) in s.links.uses.keys() {
        let ends = (within.contains(user), within.contains(used));
        inside += usize::from(ends == (true, true));
        all += usize::from(ends.0 || ends.1);
    }
    let module = |p: &str| c.modules.iter().find(|m| m.path == p);
    let own = module(path);
    let others: Vec<_> = beside.iter().filter(|p| **p != path).filter_map(|p| module(p)).collect();
    // What it says more often than those beside it, for its size.
    let share = |m: &crate::core::corpus::Module, t: u32| m.terms.get(&t).copied().unwrap_or(0.0) / m.layers.iter().sum::<f32>().max(1.0);
    let mut words: Vec<(u32, f32)> = own.map_or(vec![], |m| {
        let spoken = m.terms.iter().filter(|(t, w)| c.vocab.layer[**t as usize] != Layer::Generic && **w >= 3.0);
        spoken.map(|(&t, _)| (t, share(m, t) - others.iter().map(|o| share(o, t)).fold(0f32, f32::max))).filter(|x| x.1 > 0.0).collect()
    });
    words.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    Part {
        path: path.to_string(),
        files: within.len(),
        inside: inside as f32 / all.max(1) as f32,
        about: c.names(&words, 3),
        altitude: s.abstraction.together(within).altitude.map(|a| (a * 100.0).round() as u32),
    }
}
