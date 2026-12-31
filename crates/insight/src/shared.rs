//! State that one part of the code changes and another reads. The two depend
//! on each other's timing, and no import between them says so.

use crate::{is_beside, Modules, Note, Page, Quality};
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use std::collections::BTreeMap;

/// A value at the top of a file that is changed from another directory.
pub struct Shared {
    pub state: Place,
    /// Changes made outside its own directory.
    pub writes: Vec<Place>,
    /// Reads in a directory other than that of some such change.
    pub reads: Vec<Place>,
}

pub fn shared(model: &Model, modules: &Modules) -> Vec<Shared> {
    let mut changed: BTreeMap<Place, Vec<(Place, Place)>> = BTreeMap::new();
    for (file, unit) in model.units.iter().enumerate() {
        for (node, _) in unit.nodes.iter().enumerate().filter(|(_, n)| n.kind == Kind::Change) {
            let change = Place::at(file, node);
            if let Some((mention, state)) = target(model, change) {
                changed.entry(state).or_default().push((change, mention));
            }
        }
    }
    let of = |p: Place| modules.of[p.file as usize];
    let mut uses: BTreeMap<Place, Vec<Place>> = BTreeMap::new();
    for l in model.links.iter().filter(|l| changed.contains_key(&l.to)) {
        uses.entry(l.to).or_default().push(l.from);
    }
    changed.into_iter().filter_map(|(state, all)| {
        let writes: Vec<Place> = all.iter().map(|w| w.0).filter(|w| of(*w) != of(state) && !is_trial(&model.paths[w.file as usize]) && !is_below(model, *w, state)).collect();
        let reads: Vec<Place> = uses.get(&state).into_iter().flatten().copied()
            .filter(|u| !is_import(model, *u) && !all.iter().any(|w| w.1 == *u) && !is_trial(&model.paths[u.file as usize]) && writes.iter().any(|w| of(*w) != of(*u))).collect();
        (!writes.is_empty() && !reads.is_empty()).then_some(Shared { state, writes, reads })
    }).collect()
}

/// Tests set things up from outside; that is their job.
fn is_trial(path: &str) -> bool {
    const WORDS: &[&str] = &["test", "tests", "testing", "testutils", "fixture", "fixtures", "mock", "mocks"];
    is_beside(path) || path.split(|c: char| !c.is_alphanumeric()).any(|w| WORDS.contains(&w.to_lowercase().as_str()))
}

/// Does it lie in the directory that goes with the state's own file, as
/// `shop/till.rs` with `shop.rs`?
fn is_below(model: &Model, p: Place, state: Place) -> bool {
    let home = &model.paths[state.file as usize];
    let stem = home.rsplit_once('.').map_or(home.as_str(), |h| h.0);
    model.paths[p.file as usize].strip_prefix(stem).is_some_and(|rest| rest.starts_with('/'))
}

fn is_import(model: &Model, p: Place) -> bool {
    p.node == 0 || model.kind(p) < Kind::Closure
}

/// The top-level value a change is made to, and where it is named.
fn target(model: &Model, change: Place) -> Option<(Place, Place)> {
    let unit = &model.units[change.file as usize];
    let mut at = change.node;
    loop {
        at = unit.children(at).next()?;
        let here = change.beside(at);
        if let Some(to) = model.meaning(here) {
            // What a function gave back is not the function.
            return (model.kind(to) == Kind::Constant && model.kind(here) != Kind::Call).then_some((here, to));
        }
        if !matches!(unit.nodes[at as usize].kind, Kind::Access | Kind::Call) {
            return None;
        }
    }
}

pub const KIND: &str = "state changed from elsewhere";

/// Whether it is meant so, the code does not say: this asks.
pub(crate) fn notes(model: &Model, modules: &Modules) -> Vec<Note> {
    let folder = |p: &Place| modules.name(p.file);
    // One place for each directory, in order.
    let each = |all: &[Place]| {
        let mut seen: Vec<&str> = vec![];
        all.iter().filter(|p| !seen.contains(&folder(p)) && { seen.push(folder(p)); true }).copied().collect::<Vec<Place>>()
    };
    let called = |of: &[Place]| crate::listed(&of.iter().map(|p| folder(p).to_string()).collect::<Vec<_>>(), 2);
    shared(model, modules).into_iter().map(|s| {
        let (writers, readers) = (each(&s.writes), each(&s.reads));
        let (name, home) = (model.name(s.state), folder(&s.state));
        let says = format!("{} changes `{name}`, which is kept in `{home}` and read in {}", called(&writers), called(&readers));
        let mut at = vec![s.state];
        at.extend(writers.iter().take(2).chain(readers.iter().take(3)));
        Note {
            page: Page {
                name: name.into(),
                says: format!("{} changes it, {} reads it.", called(&writers), called(&readers)).replace('`', ""),
                why: "One steers the other, and no import between them shows it.".into(),
                hint: "Meant so? Then let its owner offer a way to change it. If not, pass the value on.".into(),
            },
            kind: KIND,
            quality: Quality::Coupling,
            says,
            why: "What reads it depends on when and by whom it was changed, and no import between the two says so.",
            hint: "Is this meant to be a channel between them? Settings made once at the start may be fine. Otherwise let the owner offer a way to change it, or hand the value over where the two are connected.".into(),
            weight: 6.0 + ((s.writes.len() + s.reads.len()) as f32).sqrt(),
            at,
        }
    }).collect()
}
