//! The same step taken in many places: a rule that is no function of its own,
//! only a line or two that everybody has to remember. `engine.empty =
//! Default.get()` in twelve files is one, and so is `isMany(c) ? MANY : c.type`.
//! Two steps are the same when they do the same with the same definitions,
//! whatever the values in between are called.

use crate::settled::is_settled;
use crate::{listed, Modules, Note, Quality};
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use rayon::prelude::*;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::hash::{Hash, Hasher};

/// Functions, in as many files, that take the step.
const TAKEN: usize = 3;
/// Different definitions of the repository a step works with. One alone is
/// only a use of it.
const WITH: usize = 2;
/// What these notes are called. Of 34, readers found 27 true as stated and 18
/// worth a thought: fewer than of the other kinds (`eval/repeated`).
pub const KIND: &str = "one step taken by hand everywhere";
/// Nodes in a step: less is no step, more is a function written twice.
const SIZE: std::ops::RangeInclusive<u32> = 3..=60;

struct Step {
    at: Place,
    size: u32,
}

pub fn notes(model: &Model, modules: &Modules) -> Vec<Note> {
    let found: Vec<(u64, Step)> = (0..model.units.len() as u32).into_par_iter().flat_map_iter(|f| steps(model, f)).collect();
    let mut same: HashMap<u64, Vec<Step>> = HashMap::new();
    found.into_iter().for_each(|(h, s)| same.entry(h).or_default().push(s));
    let mut worth: Vec<(u32, Vec<Place>, BTreeSet<Place>)> = same.into_values().filter_map(|steps| {
        let by: BTreeSet<Place> = steps.iter().map(|s| model.owner(s.at)).collect();
        let files = by.iter().map(|p| p.file).collect::<BTreeSet<_>>().len();
        let mut at: Vec<Place> = steps.iter().map(|s| s.at).collect();
        at.sort();
        (files >= TAKEN).then_some((steps[0].size, at, by))
    }).collect();
    // The whole step, not each part of it as well.
    worth.sort_by(|a, b| b.0.cmp(&a.0).then(b.1.len().cmp(&a.1.len())).then(a.1.cmp(&b.1)));
    let mut told: BTreeMap<Place, Vec<(u32, u32)>> = BTreeMap::new();
    worth.into_iter().filter_map(|(size, at, by)| {
        let is_part = |p: &&Place| told.get(&p.beside(0)).is_some_and(|t| t.iter().any(|(a, b)| (*a..=*b).contains(&p.node)));
        if at.iter().filter(is_part).count() * 2 > at.len() {
            return None;
        }
        at.iter().for_each(|p| told.entry(p.beside(0)).or_default().push((p.node, p.node + size)));
        let with: BTreeSet<String> = parts(model, at[0]).into_iter().map(|p| model.name(p).to_string()).collect();
        let places = by.iter().map(|p| modules.of[p.file as usize]).collect::<BTreeSet<_>>().len();
        let with: Vec<String> = with.into_iter().collect();
        let page = crate::Page {
            name: with.first().cloned().unwrap_or_default(),
            says: format!("The same step with {} repeats in {} functions.", listed(&with, 2), by.len()),
            why: format!("Across {}. Every copy must be found to change it.", crate::folders(places)),
            hint: "If it is a rule, name it and call that. This kind is the least sure: readers agreed with 27 of 34.".into(),
        };
        Some(Note {
            page,
            kind: KIND,
            quality: Quality::Cohesion,
            says: format!("the same step with {} is written out in {} functions, in {}", listed(&with, 4), by.len(), crate::modules(places)),
            why: "Whoever adds the next place has to know that this belongs there, and whoever changes it has to find them all.",
            hint: "See what rule it is. Give it a name where these definitions live, and call that.".into(),
            weight: by.len() as f32 * (places as f32).sqrt() * (size as f32).ln() / 2.0,
            at,
        })
    }).collect()
}

/// Every step in a file with a sign of what it does.
fn steps(model: &Model, file: u32) -> Vec<(u64, Step)> {
    let unit = &model.units[file as usize];
    let mut out = vec![];
    if unit.generated {
        return out;
    }
    for (i, node) in unit.nodes.iter().enumerate().skip(1) {
        let at = Place { file, node: i as u32 };
        let rules = matches!(node.kind, Kind::Change | Kind::Branch | Kind::Make);
        if !rules || !SIZE.contains(&node.inside) || is_settled(model, at) || model.kind(model.owner(at)) != Kind::Function {
            continue;
        }
        if parts(model, at).len() < WITH || only_asks(model, at) || only_fills(model, at) {
            continue;
        }
        let mut hash = DefaultHasher::new();
        for n in at.node..=at.node + node.inside {
            let (here, n) = (Place { file, node: n }, &unit.nodes[n as usize]);
            (n.kind, n.inside).hash(&mut hash);
            match model.meaning(here) {
                Some(to) => to.hash(&mut hash),
                // What is not ours goes by its name; a value of the function
                // itself could be called anything.
                None if matches!(n.kind, Kind::Name | Kind::Param | Kind::Local) => 0.hash(&mut hash),
                None => unit.name(here.node).hash(&mut hash),
            }
        }
        out.push((hash.finish(), Step { at, size: node.inside }));
    }
    out
}

/// `if (!source.isStub()) return` and `if (!order) throw new Missing('order')`:
/// one question, and out. What is asked has a name already, or is only
/// whether something is there.
fn only_asks(model: &Model, at: Place) -> bool {
    let unit = &model.units[at.file as usize];
    let inside = |node: u32| (node..=node + unit.nodes[node as usize].inside).map(|n| (n, unit.nodes[n as usize].kind));
    let decides = |(n, k): (u32, Kind)| match k {
        // To ask whether not is still to ask.
        Kind::Weigh => unit.name(n) != "!",
        k => matches!(k, Kind::Change | Kind::Loop | Kind::Match) || k == Kind::Branch && n != at.node,
    };
    let last = unit.children(at.node).last();
    let ends = last.is_some_and(|n| matches!(unit.nodes[n as usize].kind, Kind::Return | Kind::Raise));
    unit.nodes[at.node as usize].kind == Kind::Branch && ends && unit.children(at.node).count() <= 3 && !inside(at.node).any(decides)
}

/// `Failure { text, help: None }`: nothing but the fields of what is made.
fn only_fills(model: &Model, at: Place) -> bool {
    if model.kind(at) != Kind::Make {
        return false;
    }
    let inside = model.units[at.file as usize].nodes[at.node as usize].inside;
    let whole = |p: Place| if model.kind(p).is_definition() && matches!(model.kind(p), Kind::Type | Kind::Contract | Kind::Choice) { p } else { model.owner(p) };
    let made = (at.node..=at.node + inside).find_map(|n| model.meaning(at.beside(n))).map(whole);
    parts(model, at).into_iter().all(|p| Some(whole(p)) == made)
}

/// The definitions of this repository a step works with.
fn parts(model: &Model, at: Place) -> BTreeSet<Place> {
    let inside = model.units[at.file as usize].nodes[at.node as usize].inside;
    let used = (at.node..=at.node + inside).filter_map(|node| model.meaning(at.beside(node)));
    // A type and its own members are one thing.
    let whole = |p: Place| {
        let owner = model.owner(p);
        let is_member = owner.node != 0 && matches!(model.kind(p), Kind::Variant | Kind::Function | Kind::Constant) && matches!(model.kind(owner), Kind::Type | Kind::Contract | Kind::Choice);
        if is_member { owner } else { p }
    };
    used.map(whole).collect()
}
