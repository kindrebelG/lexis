//! Functions that are written in more than one file: to the letter, but for
//! the values in them, or under the same name and by now a little different.

use crate::settled::is_settled;
use crate::twice::{does_something, shape, LONG};
use lexis_model::{Model, Place};
use lexis_tree::{Kind, Unit};
use rayon::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{Hash, Hasher};

/// Of the steps in two functions of one name, this share is in both.
const ALIKE: f32 = 0.7;
/// Names that more functions bear say nothing of where one came from.
const BEARERS: usize = 40;
/// Steps read as one, so that order counts.
const RUN: usize = 3;

pub struct Copy {
    /// Where it is written, in the order of the files.
    pub at: Vec<Place>,
    /// Whether all of them still do the same, but for values.
    pub same: bool,
}

struct Function<'a> {
    place: Place,
    name: &'a str,
    shape: u64,
    steps: BTreeMap<u64, u32>,
}

pub fn copies(model: &Model) -> Vec<Copy> {
    let functions: Vec<Function> = (0..model.units.len() as u32).into_par_iter().flat_map_iter(|file| {
        let unit = &model.units[file as usize];
        (0..unit.nodes.len() as u32).filter(move |n| {
            let node = &unit.nodes[*n as usize];
            node.kind == Kind::Function && node.inside >= LONG && does_something(unit, *n) && !is_settled(model, Place { file, node: *n })
        }).map(move |n| Function { place: Place { file, node: n }, name: unit.name(n), shape: shape(unit, n), steps: steps(unit, n) })
    }).collect();
    let mut of: Vec<usize> = (0..functions.len()).collect();
    let mut shapes: HashMap<u64, usize> = HashMap::new();
    let mut named: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, f) in functions.iter().enumerate() {
        let first = *shapes.entry(f.shape).or_insert(i);
        join(&mut of, first, i);
        if !f.name.is_empty() {
            named.entry(f.name).or_default().push(i);
        }
    }
    let near: Vec<(usize, usize)> = named.into_values().filter(|b| b.len() <= BEARERS).collect::<Vec<_>>().into_par_iter().flat_map_iter(|bearers| {
        let mut out = vec![];
        for (k, &a) in bearers.iter().enumerate() {
            for &b in &bearers[k + 1..] {
                let (x, y) = (&functions[a], &functions[b]);
                if x.place.file != y.place.file && x.shape != y.shape && alike(&x.steps, &y.steps) >= ALIKE {
                    out.push((a, b));
                }
            }
        }
        out
    }).collect();
    near.into_iter().for_each(|(a, b)| join(&mut of, a, b));
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..functions.len() {
        groups.entry(root(&of, i)).or_default().push(i);
    }
    let found: Vec<Copy> = groups.into_values().filter(|g| g.iter().map(|i| functions[*i].place.file).collect::<BTreeSet<_>>().len() > 1).map(|g| Copy {
        same: g.iter().all(|i| functions[*i].shape == functions[g[0]].shape),
        at: g.iter().map(|i| functions[*i].place).collect(),
    }).collect();
    // What lies in a copy was copied with it.
    let whose: HashMap<Place, usize> = found.iter().enumerate().flat_map(|(g, c)| c.at.iter().map(move |p| (*p, g))).collect();
    let within = |p: &Place| model.around(*p).filter_map(|a| whose.get(&a)).copied().collect::<BTreeSet<_>>();
    let inner: Vec<bool> = found.iter().map(|c| {
        let mut around = c.at.iter().map(within);
        let first = around.next().unwrap_or_default();
        !around.fold(first, |a, b| a.intersection(&b).copied().collect()).is_empty()
    }).collect();
    found.into_iter().zip(inner).filter(|(_, inner)| !inner).map(|(c, _)| c).collect()
}

fn root(of: &[usize], mut i: usize) -> usize {
    while of[i] != i {
        i = of[i];
    }
    i
}

fn join(of: &mut [usize], a: usize, b: usize) {
    let (a, b) = (root(of, a), root(of, b));
    of[a.max(b)] = a.min(b);
}

/// What a function does, a few steps at a time, and how often.
fn steps(unit: &Unit, function: u32) -> BTreeMap<u64, u32> {
    let own: BTreeSet<&str> = unit.within(function).filter(|i| matches!(unit.nodes[*i as usize].kind, Kind::Param | Kind::Local)).map(|i| unit.name(i)).collect();
    let each: Vec<u64> = unit.within(function).map(|i| {
        let (kind, name) = (unit.nodes[i as usize].kind, unit.name(i));
        let mut hash = DefaultHasher::new();
        kind.hash(&mut hash);
        if !own.contains(name) && kind != Kind::Value {
            name.hash(&mut hash);
        }
        hash.finish()
    }).collect();
    let mut out = BTreeMap::new();
    for run in each.windows(RUN) {
        let mut hash = DefaultHasher::new();
        run.hash(&mut hash);
        *out.entry(hash.finish()).or_default() += 1;
    }
    out
}

fn alike(a: &BTreeMap<u64, u32>, b: &BTreeMap<u64, u32>) -> f32 {
    let both: u32 = a.iter().filter_map(|(s, n)| Some(*n.min(b.get(s)?))).sum();
    let all = a.values().sum::<u32>() + b.values().sum::<u32>() - both;
    both as f32 / all.max(1) as f32
}
