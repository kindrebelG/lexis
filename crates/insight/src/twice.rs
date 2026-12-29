//! The same function written more than once, whatever its values are called.

use crate::settled::is_settled;
use crate::{Modules, Note, Quality};
use lexis_model::{Model, Place};
use lexis_tree::{Kind, Unit};
use rayon::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};

/// Shorter functions are alike by chance.
pub(crate) const LONG: u32 = 40;
/// Calls that make a function without any decision more than a list.
const CALLS: usize = 6;

/// Functions two directories have in common before they are copies.
const COPIED: usize = 3;

pub fn notes(model: &Model, modules: &Modules) -> Vec<Note> {
    let shapes: Vec<(u64, Place)> = (0..model.units.len() as u32).into_par_iter().flat_map_iter(|file| {
        let unit = &model.units[file as usize];
        let long = |n: &lexis_tree::Node| n.kind == Kind::Function && n.inside >= LONG;
        unit.nodes.iter().enumerate().filter(move |(i, n)| long(n) && does_something(unit, *i as u32) && !is_settled(model, Place { file, node: *i as u32 })).map(move |(i, _)| (shape(unit, i as u32), Place { file, node: i as u32 }))
    }).collect();
    let mut same: BTreeMap<u64, Vec<Place>> = BTreeMap::new();
    shapes.into_iter().for_each(|(s, p)| same.entry(s).or_default().push(p));
    let groups: Vec<Vec<Place>> = same.into_values().filter(|at| at.iter().map(|p| p.file).collect::<BTreeSet<_>>().len() > 1).collect();
    // Two directories with much the same in them are one story.
    let mut pairs: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    for (g, at) in groups.iter().enumerate() {
        let of: BTreeSet<u32> = at.iter().map(|p| modules.of[p.file as usize]).collect();
        let of: Vec<u32> = of.into_iter().collect();
        if let [a, b] = of[..] {
            pairs.entry((a, b)).or_default().push(g);
        }
    }
    pairs.retain(|_, g| g.len() >= COPIED);
    let told: BTreeSet<usize> = pairs.values().flatten().copied().collect();
    let copies = pairs.into_iter().map(|((a, b), g)| {
        let at: Vec<Place> = g.iter().flat_map(|g| groups[*g].iter().copied()).collect();
        let lines: u32 = g.iter().map(|g| lines(model, groups[*g][0])).sum();
        let (one, other) = (&modules.names[a as usize], &modules.names[b as usize]);
        let page = crate::Page {
            name: one.clone(),
            says: format!("{one} and {other} share {} near-identical functions.", g.len()),
            why: format!("{lines} lines; only values differ. A fix in one can miss the other."),
            hint: "See how they differ. Keep one, or share the common part.".into(),
        };
        Note {
            page,
            kind: "one directory kept twice",
            quality: Quality::Cohesion,
            says: format!("`{}` and `{}` share {} functions, {lines} lines, but for the values written into them", modules.names[a as usize], modules.names[b as usize], g.len()),
            why: "Two copies of one thing drift apart, and a fix to one leaves the other wrong.",
            hint: "See which is used and how they differ by now. Keep one, or say once what they share.".into(),
            weight: g.len() as f32 * (lines as f32).sqrt(),
            at,
        }
    }).collect::<Vec<_>>();
    let single = groups.into_iter().enumerate().filter(|(g, _)| !told.contains(g)).map(|(_, at)| {
        let lines = lines(model, at[0]);
        let names: BTreeSet<&str> = at.iter().map(|p| model.name(*p)).collect();
        let called = names.iter().map(|n| format!("`{n}`")).collect::<Vec<_>>().join(" and ");
        let page = crate::Page {
            name: names.iter().next().map(|n| n.to_string()).unwrap_or_default(),
            says: format!("{}: {} copies, {lines} lines, differing only in values.", names.iter().copied().collect::<Vec<_>>().join(" and "), at.len()),
            why: "They agree today, but nothing keeps them so.".into(),
            hint: "Keep one and let the others use it.".into(),
        };
        Note {
            page,
            kind: "written more than once",
            quality: Quality::Cohesion,
            says: format!("{called}: the same {lines} lines in {} places, but for the values written into them", at.len()),
            why: "One rule with several copies: they agree today, and nothing keeps them so.",
            hint: "Keep the one nearest to what it is about and let the others use it.".into(),
            weight: (at.len() - 1) as f32 * (lines as f32).sqrt() / 2.0,
            at,
        }
    });
    copies.into_iter().chain(single).collect()
}

fn lines(model: &Model, p: Place) -> u32 {
    let (first, last) = model.units[p.file as usize].nodes[p.node as usize].lines;
    last - first + 1
}

/// Storing what it was given is no logic, however long the list.
pub(crate) fn does_something(unit: &Unit, function: u32) -> bool {
    let kinds = || unit.within(function).map(|i| unit.nodes[i as usize].kind);
    let decides = kinds().any(|k| matches!(k, Kind::Branch | Kind::Match | Kind::Loop | Kind::Guard | Kind::Weigh));
    decides || kinds().filter(|k| *k == Kind::Call).count() >= CALLS
}

/// What a function does. Names it gives itself do not count.
pub(crate) fn shape(unit: &Unit, function: u32) -> u64 {
    let mut hash = DefaultHasher::new();
    let own: BTreeSet<&str> = unit.within(function).filter(|i| matches!(unit.nodes[*i as usize].kind, Kind::Param | Kind::Local)).map(|i| unit.name(i)).collect();
    for i in unit.within(function) {
        let node = &unit.nodes[i as usize];
        let name = unit.name(i);
        (node.kind, node.inside).hash(&mut hash);
        if !own.contains(name) && node.kind != Kind::Value {
            name.hash(&mut hash);
        }
    }
    hash.finish()
}
