//! What a repository is about, and where each of these things lives. A concept
//! is a word that definitions are named after. Its home is where the type
//! that bears its name is defined.

use crate::{Modules, Vocabulary};
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub struct Concept {
    pub name: String,
    /// The type that is this concept, if there is one.
    pub home: Option<Place>,
    /// Definitions named after it.
    pub named: Vec<Place>,
    /// Values are called by it in several modules, one and many of them:
    /// nobody passes a `retire` around.
    pub is_thing: bool,
    /// (module, how many of them), most first.
    pub places: Vec<(u32, u32)>,
}

/// Definitions a word needs to be a concept at all.
const NAMED: usize = 5;
/// Modules that use a type before its name is a concept, whatever the word
/// means elsewhere: a `job` or a `node` can be what a program is about.
const USED: usize = 4;
/// Modules in which values are called by it before a word is a thing.
const APART: usize = 4;

pub fn concepts(model: &Model, modules: &Modules, vocabulary: &dyn Vocabulary) -> Vec<Concept> {
    let proven = proven(model, modules, vocabulary);
    let is_subject = |w: &String| proven.contains(w) || vocabulary.is_subject(w);
    let named: Vec<(String, Place)> = (0..model.units.len() as u32).into_par_iter().flat_map_iter(|file| {
        let unit = &model.units[file as usize];
        let mut out = vec![];
        for (node, n) in unit.nodes.iter().enumerate() {
            if n.kind.is_definition() && !n.name.is_none() {
                let mut words = vocabulary.words(unit.name(node as u32));
                words.sort();
                words.dedup();
                out.extend(words.into_iter().filter(is_subject).map(|w| (w, Place { file, node: node as u32 })));
            }
        }
        out
    }).collect();
    let mut by: BTreeMap<String, Vec<Place>> = BTreeMap::new();
    named.into_iter().for_each(|(w, p)| by.entry(w).or_default().push(p));
    let mut used: HashMap<Place, u32> = HashMap::new();
    model.links.iter().for_each(|l| *used.entry(l.to).or_default() += 1);
    let values = values(model, modules);
    let mut out: Vec<Concept> = by.into_iter().filter(|(_, n)| n.len() >= NAMED).map(|(name, named)| {
        let is_home = |p: &&Place| is_type(model.kind(**p)) && vocabulary.words(model.name(**p)).as_slice() == [name.as_str()];
        // Of several that bear the name, the one people use.
        let home = named.iter().filter(is_home).max_by_key(|p| (used.get(p).copied().unwrap_or(0), std::cmp::Reverse(**p))).copied();
        let mut places: BTreeMap<u32, u32> = BTreeMap::new();
        named.iter().for_each(|p| *places.entry(modules.of[p.file as usize]).or_default() += 1);
        let mut places: Vec<(u32, u32)> = places.into_iter().collect();
        places.sort_by_key(|(m, n)| (std::cmp::Reverse(*n), *m));
        let forms = [name.clone(), format!("{name}s"), format!("{name}es"), format!("{}ies", name.trim_end_matches('y'))];
        let is_thing = forms[1..].iter().any(|f| values.contains_key(f)) && forms.iter().filter_map(|f| values.get(f)).flatten().collect::<BTreeSet<_>>().len() >= APART;
        Concept { is_thing, name, home, named, places }
    }).collect();
    out.sort_by(|a, b| b.named.len().cmp(&a.named.len()).then_with(|| a.name.cmp(&b.name)));
    out
}

/// Words that alone name a type which much of the code uses.
fn proven(model: &Model, modules: &Modules, vocabulary: &dyn Vocabulary) -> BTreeSet<String> {
    let mut users: BTreeMap<Place, BTreeSet<u32>> = BTreeMap::new();
    for l in model.links.iter().filter(|l| is_type(model.kind(l.to))) {
        users.entry(l.to).or_default().insert(modules.of[l.from.file as usize]);
    }
    users.into_iter().filter(|(_, u)| u.len() >= USED).filter_map(|(p, _)| {
        let mut words = vocabulary.words(model.name(p));
        words.pop().filter(|_| words.is_empty())
    }).collect()
}

/// The modules in which something is called exactly this.
fn values(model: &Model, modules: &Modules) -> HashMap<String, BTreeSet<u32>> {
    let mut out: HashMap<String, BTreeSet<u32>> = HashMap::new();
    for (file, unit) in model.units.iter().enumerate() {
        let value = |k| matches!(k, Kind::Field | Kind::Param | Kind::Local);
        for (node, _) in unit.nodes.iter().enumerate().filter(|(_, n)| value(n.kind) && !n.name.is_none()) {
            out.entry(unit.name(node as u32).to_lowercase()).or_default().insert(modules.of[file]);
        }
    }
    out
}

fn is_type(kind: Kind) -> bool {
    matches!(kind, Kind::Type | Kind::Contract | Kind::Choice | Kind::Alias)
}
