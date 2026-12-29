//! Who brings in a driver or client library itself. No judgement: the import
//! is there, and how many beside it have one says how usual that is.

use super::links::places::ancestors;
use super::Scene;
use crate::core::reading::naming::Naming;
use std::collections::{BTreeMap, BTreeSet, HashSet};

/// This many files beside it, of which at most one in `ODD` does the same,
/// make a file with a driver stand out.
const BESIDE: usize = 4;
const ODD: usize = 5;
/// More files than this are no neighbourhood.
const AROUND: usize = 400;

pub struct Reach {
    /// Path of the file, and the libraries it brings in.
    pub files: Vec<(String, Vec<&'static str>)>,
    pub place: String,
    /// All files in it, or below it.
    pub beside: usize,
    /// Nothing on the path says that a machine is dealt with here, and hardly
    /// a file beside it does.
    pub odd: bool,
}

/// Files that take in a cache or database of this collection or its framework
/// (`shop.utils.cache`, `~/db.server`), where next to none beside them does.
/// No library is named, but the way there says what it is.
pub fn handles(s: &Scene) -> Vec<Reach> {
    let dict = &s.corpus.dict;
    let taken = |naming: &Naming, _: &str| -> BTreeSet<&'static str> {
        // A type of the database's is data; `cache` and `getDatabase` are the
        // store itself.
        let is_value = |n: &str| !n.starts_with(|c: char| c.is_uppercase()) && n != "models";
        naming.mentions.iter().filter(|(n, m)| m.brought && m.used && (is_value(n) || dict.handle(n).is_some())).flat_map(|(n, m)| m.from.iter().chain([n])).filter_map(|w| dict.handle(w)).collect()
    };
    let mut out = by_place(s, &taken);
    out.retain(|r| r.odd && r.beside <= AROUND);
    out
}

/// By directory, those where it is the least usual first.
pub fn find(s: &Scene) -> Vec<Reach> {
    let dict = &s.corpus.dict;
    let ours = steps(s);
    by_place(s, &|naming, lower| {
        let mut libraries: BTreeSet<&'static str> = dict.matters.iter().flat_map(|m| naming.libraries(m)).collect();
        // `emitter/kafka/` is where that library lives.
        libraries.retain(|l| !lower.contains(l) && !is_ours(naming, l, &ours));
        libraries
    })
}

fn by_place(s: &Scene, taken: &dyn Fn(&Naming, &str) -> BTreeSet<&'static str>) -> Vec<Reach> {
    let dict = &s.corpus.dict;
    let mut beside: BTreeMap<&str, usize> = BTreeMap::new();
    (0..s.links.namings.len()).flat_map(|f| ancestors(s.path(f))).for_each(|d| *beside.entry(d).or_insert(0) += 1);
    // A file nearly alone in its directory keeps company with those around it.
    let around = |path: &'_ str| ancestors(path).find(|d| beside[d] > BESIDE).unwrap_or("").to_string();
    // By directory, and whether the path says that drivers are kept there.
    let mut found: BTreeMap<(String, bool), Vec<(String, Vec<&'static str>)>> = BTreeMap::new();
    for (f, naming) in s.links.namings.iter().enumerate() {
        let path = s.path(f);
        // What declares nothing and brings in nothing is a page or a list of
        // settings.
        if naming.declared.is_empty() && !naming.mentions.values().any(|m| m.brought && m.used) {
            continue;
        }
        let libraries = taken(naming, &path.to_lowercase());
        if !libraries.is_empty() {
            let said = dict.houses_drivers(path.rsplit_once('.').map_or(path, |p| p.0));
            found.entry((around(path), said)).or_default().push((path.to_string(), libraries.into_iter().collect()));
        }
    }
    let mut out: Vec<Reach> = found
        .into_iter()
        .map(|((place, said), files)| Reach { odd: !said && beside[place.as_str()] > BESIDE && files.len() * ODD <= beside[place.as_str()], beside: beside[place.as_str()], place, files })
        .collect();
    let share = |r: &Reach| r.files.len() as f32 / r.beside as f32;
    out.sort_by(|a, b| b.odd.cmp(&a.odd).then(share(a).total_cmp(&share(b))).then_with(|| a.place.cmp(&b.place)));
    out
}

/// Every step from a directory to what is in it: `features/` to `redis`.
fn steps(s: &Scene) -> HashSet<(String, String)> {
    let word = |part: &str| part.split('.').next().unwrap_or(part).to_lowercase();
    (0..s.corpus.files.len())
        .flat_map(|f| {
            let parts: Vec<String> = s.path(f).split('/').map(word).collect();
            parts.windows(2).map(|w| (w[0].clone(), w[1].clone())).collect::<Vec<_>>()
        })
        .collect()
}

/// `shop/features/redis` is this collection's own way to the library: who
/// takes that does as it should. So is `./redis`.
fn is_ours(naming: &Naming, library: &str, steps: &HashSet<(String, String)>) -> bool {
    let near = naming.near.iter().any(|(path, _, _)| path.to_lowercase().contains(library));
    let mut ways = naming.mentions.values().filter(|m| m.brought).map(|m| m.from.iter().map(|w| w.to_lowercase()).collect::<Vec<_>>()).filter(|from| from.iter().any(|w| w == library)).peekable();
    let ours = |from: Vec<String>| from.windows(2).any(|w| w[1] == library && steps.contains(&(w[0].clone(), w[1].clone())));
    if ways.peek().is_some() { ways.all(ours) } else { near }
}
