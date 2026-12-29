//! Which names a document gives to fields of its own, learnt from the side of
//! a name its type stands on.

use crate::core::reading::naming::{Beside, Kind, Naming};
use std::collections::{HashMap, HashSet};

/// Pairs it takes to learn on which side of a name its type stands.
pub(super) const PAIRS: usize = 20;
const SLOTS: usize = 3;

/// Per document, the names it gives to fields of its own: `OrderId` in
/// `Guid OrderId`. Whether the type comes first is learnt per language from
/// the types that are declared in the collection, and not from what begins a
/// line: a field is often named like a type, `Status string`.
pub(super) fn given<'a>(namings: &'a [Naming], home: &HashMap<&str, Vec<(usize, Kind)>>) -> Vec<HashSet<&'a str>> {
    let is_type = |w: &str| home.get(w).is_some_and(|h| h.iter().all(|h| matches!(h.1, Kind::Type | Kind::Class)));
    let mut order: HashMap<&str, [usize; 2]> = HashMap::new();
    // Words of the language that stand where types do: `string`, not `new`.
    let mut slots: HashMap<(&str, &str), usize> = HashMap::new();
    for n in namings {
        for p in n.beside.iter().filter(|p| !p.is_keyword && !p.begins_line && is_type(&p.first) != is_type(&p.second)) {
            order.entry(n.language).or_default()[usize::from(is_type(&p.second))] += 1;
        }
        for p in n.beside.iter().filter(|p| p.is_keyword && p.is_slot) {
            *slots.entry((n.language, &p.first)).or_insert(0) += 1;
        }
    }
    let of = |n: &'a Naming| {
        let [before, after] = order.get(n.language).copied().unwrap_or_default();
        let (names, types): (HashSet<&str>, HashSet<&str>) = if before >= PAIRS && before > 2 * after {
            let says_type = |p: &&Beside| !p.is_keyword || slots.get(&(n.language, p.first.as_str())).is_some_and(|c| *c >= SLOTS);
            n.beside.iter().filter(says_type).map(|p| (p.second.as_str(), p.first.as_str())).unzip()
        } else if after >= PAIRS && after > 2 * before {
            n.beside.iter().filter(|p| p.begins_line && !p.is_keyword).map(|p| (p.first.as_str(), p.second.as_str())).unzip()
        } else {
            return HashSet::new();
        };
        names.into_iter().filter(|w| !types.contains(w)).collect()
    };
    namings.iter().map(of).collect()
}
