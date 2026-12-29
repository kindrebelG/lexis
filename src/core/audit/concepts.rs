//! Concepts that are written down in several places. The same name with the
//! same names inside is one concept with two owners; the same name with
//! others inside is two concepts, and a sign of two contexts.

use super::boundaries::side;
use super::copies::Copies;
use super::rarity::Rarity;
use super::{differences, families, listed, shown, Claim, Exhibit, Kind, Scene};
use crate::core::reading::naming::{self, Declared};
use crate::core::audit::links::places::{directory, shared};
use crate::core::vocabulary::words::parts;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

/// Names a declaration must have inside to be compared.
const ENOUGH: usize = 5;
const PLENTY: usize = 8;
const SAME: f32 = 0.6;

/// Names a type may have before its body begins: what it extends.
const HEADER: usize = 3;
/// Lines further down the next type may begin: `module Rules` in between.
const NESTED: u32 = 2;

/// Two places that declare this many of the same concepts do so throughout.
const THROUGHOUT: usize = 3;

/// Only one language at a time: what crosses from one to another has to be
/// written down in both.
pub fn claims(s: &Scene, copies: &Copies) -> Vec<Claim> {
    let mut homes: BTreeMap<(&str, &str), Vec<(usize, &Declared)>> = BTreeMap::new();
    // What a migration declares is a record of how things were.
    let past = |f: usize| parts(directory(s.path(f))).iter().any(|p| p == "migration");
    for (f, naming) in s.links.namings.iter().enumerate().filter(|x| !past(x.0)) {
        let types: Vec<&Declared> = naming.declared.iter().filter(|d| matches!(d.kind, naming::Kind::Type | naming::Kind::Class)).collect();
        for (i, d) in types.iter().enumerate().filter(|x| x.1.inside.len() >= ENOUGH) {
            // `class Order` around `class Line` alone only says where it is.
            let around = types.get(i + 1).is_some_and(|n| n.line <= d.line + NESTED && d.inside.iter().filter(|w| **w != n.name && !n.inside.contains(*w)).count() <= HEADER);
            if !around {
                homes.entry((&d.name, naming.language)).or_default().push((f, d));
            }
        }
    }
    for homes in homes.values_mut() {
        // A copied file is a claim of its own.
        let mut seen = BTreeSet::new();
        homes.retain(|h| seen.insert(copies.original[h.0]));
    }
    let rarity = Rarity::among(&s.links.namings);
    let found: Vec<(Claim, Vec<usize>)> = homes.into_par_iter().filter_map(|((name, _), homes)| written_again(s, name, &homes, &rarity)).collect();
    together(s, found, copies)
}

/// Concepts that the same places write down again are one story.
fn together(s: &Scene, found: Vec<(Claim, Vec<usize>)>, copies: &Copies) -> Vec<Claim> {
    // Where the paths of two files part.
    let sides = |a: usize, b: usize| {
        let (a, b) = (s.path(a), s.path(b));
        let above = shared(a, b);
        let (a, b) = (side(a, above)?, side(b, above)?);
        Some((a.min(b), a.max(b)))
    };
    let pairs = |files: &[usize]| files[1..].iter().filter_map(|&f| sides(files[0], f)).collect::<BTreeSet<_>>();
    let mut shares: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    for (i, (_, files)) in found.iter().enumerate() {
        pairs(files).into_iter().for_each(|p| shares.entry(p).or_default().push(i));
    }
    // Copied directories are known to go together.
    let kin = |a: &str, b: &str| copies.families.iter().any(|f| f.0.contains(a) && f.0.contains(b));
    shares.retain(|p, c| c.len() >= THROUGHOUT || kin(p.0, p.1));
    let families = families::joined(shares.iter().map(|((a, b), concepts)| (BTreeSet::from([*a, *b]), concepts.iter().copied().collect::<BTreeSet<usize>>())));
    let covered: BTreeSet<usize> = found.iter().enumerate().filter(|(_, (c, files))| c.kind == Kind::WrittenTwice && pairs(files).iter().all(|p| shares.contains_key(p)) && !pairs(files).is_empty()).map(|x| x.0).collect();
    let mut out: Vec<Claim> = families.into_iter().map(|(places, concepts)| throughout(&places, concepts.into_iter().map(|i| &found[i].0).collect())).collect();
    out.extend(found.into_iter().enumerate().filter(|(i, _)| !covered.contains(i)).map(|(_, (c, _))| c));
    out
}

fn throughout(places: &BTreeSet<&str>, mut concepts: Vec<&Claim>) -> Claim {
    let differs = |c: &Claim| c.exhibits[1..].iter().any(|e| e.text != SAME_NAMES);
    concepts.sort_by_key(|c| (!differs(c), c.subject.clone()));
    let apart = concepts.iter().filter(|c| differs(c)).count();
    let exhibit = |c: &&Claim| {
        let e = c.exhibits[1..].iter().find(|e| e.text != SAME_NAMES).unwrap_or(&c.exhibits[1]);
        Exhibit { text: format!("`{}`: {}", c.subject, e.text), at: e.at.clone() }
    };
    Claim {
        kind: Kind::WrittenTwice,
        subject: super::places(places.iter().map(|p| shown(p)).collect::<Vec<_>>().iter().map(String::as_str), 5),
        says: format!("declare {} of the same concepts, each for itself; {}", concepts.len(), if apart == 0 { "all have the same names inside".to_string() } else { format!("{apart} have begun to differ") }),
        exhibits: concepts.iter().map(exhibit).collect(),
        action: "If one replaces the other, finish that. If they are released apart, have something check the differences above. Else give these concepts one home.".into(),
        weight: concepts.iter().map(|c| c.weight).sum(),
        thin: false,
    }
}

const SAME_NAMES: &str = "the same names";

fn written_again(s: &Scene, name: &str, homes: &[(usize, &Declared)], rarity: &Rarity) -> Option<(Claim, Vec<usize>)> {
    let alike = |a: &Declared, b: &Declared| rarity.alike(&a.inside, &b.inside);
    let places: BTreeSet<&str> = homes.iter().map(|h| directory(s.path(h.0))).collect();
    if places.len() < 2 || !is_business(s, name) && !telling(name, homes) {
        return None;
    }
    let pairs = (0..homes.len()).flat_map(|a| (a + 1..homes.len()).map(move |b| (a, b)));
    let share = pairs.map(|(a, b)| alike(homes[a].1, homes[b].1)).fold(0f32, f32::max);
    let exhibit = |h: &(usize, &Declared), text: String| Exhibit { text, at: Some((s.path(h.0).to_string(), h.1.line)) };
    if share >= SAME {
        // The one most like the others is what the others are compared with.
        // Whole numbers: a tie is a tie, whatever the last digits say.
        let likeness = |i: usize| (0..homes.len()).filter(|j| *j != i).map(|j| (alike(homes[i].1, homes[j].1) * 1e3).round() as u32).sum::<u32>();
        let first = (0..homes.len()).max_by_key(|&i| (likeness(i), std::cmp::Reverse(i)))?;
        let copies: Vec<usize> = (0..homes.len()).filter(|&i| i != first && alike(homes[first].1, homes[i].1) >= SAME).collect();
        // The two that are alike need not be like the one most are like.
        if copies.is_empty() {
            return None;
        }
        let mut drifted = false;
        let mut exhibits = vec![exhibit(&homes[first], listed(homes[first].1.inside.iter().map(String::as_str), 6))];
        for &i in &copies {
            let text = differences(&homes[i].1.inside, &homes[first].1.inside);
            drifted |= text.is_some();
            exhibits.push(exhibit(&homes[i], text.unwrap_or_else(|| SAME_NAMES.into())));
        }
        let files = std::iter::once(first).chain(copies.iter().copied()).map(|i| homes[i].0).collect();
        let claim = Claim {
            kind: Kind::WrittenTwice,
            subject: name.to_string(),
            says: format!("is written down in {} places, {}", copies.len() + 1, if drifted { "and they have begun to differ" } else { "with the same names inside" }),
            exhibits,
            action: if drifted {
                "Decide which is right. Keep one, or rename what is meant to be different.".into()
            } else {
                "Only names were compared: look whether their types agree too. Then keep one, or, if they are released apart, check that they stay the same.".to_string()
            },
            weight: homes[first].1.inside.len() as f32 * copies.len() as f32,
            thin: false,
        };
        return Some((claim, files));
    }
    None
}

/// `UserResponse` says too little to be the business's own, but nobody writes
/// it with this much in it twice by chance.
fn telling(name: &str, homes: &[(usize, &Declared)]) -> bool {
    naming::is_distinctive(name) && homes.iter().filter(|h| h.1.inside.len() >= PLENTY).count() >= 2
}

/// `Order` and `OrderLine` are; `Props` and `Options` are not.
fn is_business(s: &Scene, name: &str) -> bool {
    parts(name).iter().any(|p| s.corpus.vocab.is_business(p))
}
