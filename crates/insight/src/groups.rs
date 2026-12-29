//! Values that keep travelling together: the same three or more parameters,
//! handed on from function to function, are one thing that has no name yet.
//! Functions that merely take the same things follow a convention.

use crate::settled::is_settled;
use crate::{listed, Note, Quality};
use lexis_model::{Model, Place};
use lexis_tree::{Kind, Unit};
use std::collections::{BTreeMap, BTreeSet};

const TOGETHER: usize = 3;
/// Functions with different names that take them all.
const FUNCTIONS: usize = 5;
const FILES: usize = 2;
/// With more parameters than this, the trouble is another one.
const MOST: usize = 10;

pub fn notes(model: &Model) -> Vec<Note> {
    let mut takes: BTreeMap<Place, Vec<(&str, String)>> = BTreeMap::new();
    for (file, unit) in model.units.iter().enumerate() {
        for (node, n) in unit.nodes.iter().enumerate().filter(|(_, n)| n.kind == Kind::Function) {
            let mut params: Vec<(&str, String)> = unit.children(node as u32)
                .filter(|c| unit.nodes[*c as usize].kind == Kind::Param)
                .filter(|c| unit.name(*c).len() > 2)
                .map(|c| (unit.name(c), of_type(unit, c)))
                .collect();
            params.sort_unstable();
            params.dedup();
            if !n.name.is_none() && !is_settled(model, Place::at(file, node)) && (TOGETHER..=MOST).contains(&params.len()) {
                takes.insert(Place::at(file, node), params);
            }
        }
    }
    let mut triples: BTreeMap<[&(&str, String); TOGETHER], Vec<Place>> = BTreeMap::new();
    for (place, p) in &takes {
        for a in 0..p.len() {
            for b in a + 1..p.len() {
                for c in b + 1..p.len() {
                    triples.entry([&p[a], &p[b], &p[c]]).or_default().push(*place);
                }
            }
        }
    }
    // Ways to do one thing have the same name, and have to take the same.
    let names = |by: &[Place]| by.iter().map(|p| model.name(*p)).collect::<BTreeSet<&str>>().len();
    let mut calls: BTreeSet<(Place, Place)> = BTreeSet::new();
    for l in model.links.iter().filter(|l| model.kind(l.from) == Kind::Call) {
        calls.insert((model.owner(l.from), l.to));
    }
    // How many of them pass these on to, or get them from, one of the others.
    let handed_on = |by: &[Place]| {
        let all: BTreeSet<Place> = by.iter().copied().collect();
        let mut part = BTreeSet::new();
        for p in by {
            for (_, to) in calls.range((*p, Place { file: 0, node: 0 })..).take_while(|(from, _)| from == p).filter(|(_, to)| to != p && all.contains(to)) {
                part.extend([*p, *to]);
            }
        }
        part.len()
    };
    let is_many = |by: &[Place]| {
        let files: BTreeSet<u32> = by.iter().map(|p| p.file).collect();
        names(by) >= FUNCTIONS && files.len() >= FILES && handed_on(by) * 2 >= by.len()
    };
    let mut found: Vec<([&(&str, String); TOGETHER], Vec<Place>)> = triples.into_iter().filter(|(_, by)| is_many(by)).collect();
    found.sort_by(|a, b| names(&b.1).cmp(&names(&a.1)).then(a.0.cmp(&b.0)));
    // Say each group once: what mostly happens in the same functions is one.
    let mut told: Vec<BTreeSet<Place>> = vec![];
    let mut out = vec![];
    for (_, by) in found {
        let set: BTreeSet<Place> = by.iter().copied().collect();
        if told.iter().any(|t| t.intersection(&set).count() * 2 > set.len()) {
            continue;
        }
        let mut common: BTreeSet<&(&str, String)> = takes[&by[0]].iter().collect();
        by.iter().for_each(|p| common.retain(|n| takes[p].contains(n)));
        let common: Vec<String> = common.into_iter().map(|(name, _)| name.to_string()).collect();
        let files = by.iter().map(|p| p.file).collect::<BTreeSet<_>>().len();
        let page = crate::Page {
            name: common[0].clone(),
            says: format!("{} are passed together through {} functions.", listed(&common, 3), names(&by)),
            why: format!("Across {files} files, under different function names. Callers must know the parts and their order."),
            hint: "Give them one type.".into(),
        };
        out.push(Note {
            page,
            kind: "values without a type",
            quality: Quality::Abstraction,
            says: format!("{} are handed on side by side through {} differently named functions in {files} files", listed(&common, 6), names(&by)),
            why: "They are one thing with no name: every caller has to know the parts, their order and what goes with what.",
            hint: "Give them one type, and see which of these functions then belong to it.".into(),
            weight: names(&by) as f32 * common.len() as f32 / 4.0,
            at: by,
        });
        told.push(set);
    }
    out
}

/// The types written for a parameter: `state` of two types is two things.
fn of_type(unit: &Unit, param: u32) -> String {
    unit.within(param).filter(|c| unit.nodes[*c as usize].kind == Kind::TypeUse).map(|c| unit.name(c)).collect::<Vec<_>>().join(" ")
}
