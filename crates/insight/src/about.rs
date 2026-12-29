//! Everything a repository has on one subject: what is named after it, who
//! uses that, and which mentions could not be placed. It judges nothing.

use crate::Vocabulary;
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub struct About {
    /// Types, constants, functions and fields named after it.
    pub named: Vec<Named>,
    /// Definitions that are not named after it and use something that is,
    /// with the lines where they do.
    pub users: BTreeMap<Place, BTreeSet<u32>>,
    /// Mentions by name whose definition is not known, by file.
    pub unplaced: BTreeMap<u32, BTreeSet<u32>>,
}

pub struct Named {
    pub at: Place,
    /// Definitions that use it.
    pub users: usize,
}

/// `subject` as one would write it: `trash`, `join column`, `StagedFile`.
pub fn about(model: &Model, subject: &str, vocabulary: &dyn Vocabulary) -> About {
    let asked: Vec<String> = subject.split_whitespace().flat_map(|w| vocabulary.words(w)).collect();
    let mut known: HashMap<&str, bool> = HashMap::new();
    let (mut named, mut mentions) = (BTreeSet::new(), vec![]);
    for (file, unit) in model.units.iter().enumerate() {
        for (node, n) in unit.nodes.iter().enumerate().filter(|(_, n)| !n.name.is_none()) {
            let name = unit.name(node as u32);
            let is_asked = *known.entry(name).or_insert_with(|| {
                let words = vocabulary.words(name);
                !asked.is_empty() && asked.iter().all(|a| words.contains(a))
            });
            let at = Place::at(file, node);
            match is_asked {
                true if is_shown(n.kind) => { named.insert(at); }
                true if !n.kind.is_definition() => mentions.push(at),
                _ => {}
            }
        }
    }
    let mut users: BTreeMap<Place, BTreeSet<u32>> = BTreeMap::new();
    let mut used: HashMap<Place, BTreeSet<Place>> = HashMap::new();
    for l in model.links.iter().filter(|l| named.contains(&l.to)) {
        let by = model.owner(l.from);
        if by == l.to {
            continue;
        }
        used.entry(l.to).or_default().insert(by);
        if !named.contains(&by) {
            users.entry(by).or_default().insert(model.line(l.from));
        }
    }
    let mut unplaced: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for m in mentions.into_iter().filter(|m| model.meaning(*m).is_none()) {
        unplaced.entry(m.file).or_default().insert(model.line(m));
    }
    let named = named.into_iter().map(|at| Named { at, users: used.get(&at).map_or(0, BTreeSet::len) }).collect();
    About { named, users, unplaced }
}

fn is_shown(kind: Kind) -> bool {
    matches!(kind, Kind::Type | Kind::Contract | Kind::Choice | Kind::Alias | Kind::Function | Kind::Field | Kind::Variant | Kind::Constant)
}
