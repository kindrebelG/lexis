//! Types that hold the same, whatever they are called: somebody copied one, and
//! named it for what it does over there.

use super::copies::Copies;
use super::rarity::Rarity;
use super::{differences, listed, Claim, Exhibit, Kind, Scene};
use crate::core::audit::links::places::{directory, holds};
use crate::core::reading::naming::{self, Declared};
use crate::core::vocabulary::words::parts;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Names a type must have inside to be compared...
const ENOUGH: usize = 5;
/// ...and that two must share: so many, and of those so many that are not
/// everybody's words.
const SHARED: (usize, usize) = (4, 2);
/// Of all that two say, the share that both say.
const ALIKE: f32 = 0.45;
/// A type like more than this many others follows a pattern.
const PATTERN: usize = 2;
/// A name in more types than this says nothing about any of them.
const COMMON: usize = 40;
/// With more inside, a type is a piece of behaviour: those are alike because
/// they do their work the same way, and count for less.
const SMALL: f32 = 15.0;
/// Two names that go together this often do so by custom.
const CUSTOM: usize = 3;
/// Claims worth somebody's time in one collection.
const MOST: usize = 120;
/// Words before the name of what is held.
const ACCESS: &[&str] = &["get", "set", "is", "has", "with"];

struct Held<'a> {
    file: usize,
    declared: &'a Declared,
    /// What is inside, without its own name: as it is held, and as written.
    names: BTreeMap<String, &'a str>,
}

/// `told` are the names already claimed to be written down twice.
pub fn claims(s: &Scene, copies: &Copies, told: &BTreeSet<String>) -> Vec<Claim> {
    let past = |f: usize| parts(directory(s.path(f))).iter().any(|p| p == "migration" || p == "migrate");
    let rarity = Rarity::among(&s.links.namings);
    let mut held: Vec<Held> = vec![];
    for (file, naming) in s.links.namings.iter().enumerate().filter(|x| copies.original[x.0] == x.0 && !past(x.0)) {
        for d in naming.declared.iter().filter(|d| matches!(d.kind, naming::Kind::Type | naming::Kind::Class)) {
            let mut names: BTreeMap<String, &str> = BTreeMap::new();
            for n in d.inside.iter().filter(|n| **n != d.name) {
                // Of `owner` and `getOwner`, what more documents have.
                let as_written = names.entry(held_as(n)).or_insert(n);
                if rarity.files(n) > rarity.files(as_written) {
                    *as_written = n;
                }
            }
            if names.len() >= ENOUGH {
                held.push(Held { file, declared: d, names });
            }
        }
    }
    // Names as numbers: there are millions of pairs to look at.
    let mut number: HashMap<&str, usize> = HashMap::new();
    let mut weight: Vec<f32> = vec![];
    let mut usual: Vec<bool> = vec![];
    let mut holders: Vec<Vec<usize>> = vec![];
    let mut says: Vec<Vec<usize>> = vec![];
    for (i, h) in held.iter().enumerate() {
        let mut own: Vec<usize> = h
            .names
            .iter()
            .map(|(n, written)| {
                *number.entry(n).or_insert_with(|| {
                    weight.push(rarity.of(written));
                    usual.push(rarity.is_everybodys(written));
                    holders.push(vec![]);
                    weight.len() - 1
                })
            })
            .collect();
        own.sort_unstable();
        own.iter().filter(|&&n| !usual[n]).for_each(|&n| holders[n].push(i));
        says.push(own);
    }
    let all: Vec<f32> = says.iter().map(|own| own.iter().map(|&n| weight[n]).sum()).collect();
    let both = |a: usize, b: usize| -> f32 {
        let (few, many) = if says[a].len() <= says[b].len() { (&says[a], &says[b]) } else { (&says[b], &says[a]) };
        few.iter().filter(|n| many.binary_search(n).is_ok()).map(|&n| weight[n]).sum()
    };
    let language = |i: usize| s.links.namings[held[i].file].language;
    let name = |i: usize| held[i].declared.name.as_str();
    // `artifact/dao/` keeps what `artifact/` has: two layers, on purpose.
    let layered = |a: &str, b: &str| holds(a, b) || holds(b, a);
    let apart = |a: usize, b: usize| !layered(directory(s.path(held[a].file)), directory(s.path(held[b].file))) && !(name(a) == name(b) && told.contains(name(a))) && !twins(name(a), name(b));
    let mut alike: Vec<(usize, usize, f32)> = vec![];
    let mut shared: Vec<usize> = vec![0; held.len()];
    for a in 0..held.len() {
        let mut met: Vec<usize> = vec![];
        for &b in says[a].iter().filter(|&&n| holders[n].len() <= COMMON).flat_map(|&n| &holders[n]).filter(|&&b| b > a) {
            if shared[b] == 0 {
                met.push(b);
            }
            shared[b] += 1;
        }
        met.sort_unstable();
        for b in met {
            // The lighter of the two bounds what both can say.
            let possible = all[a].min(all[b]) >= ALIKE * all[a].max(all[b]);
            if std::mem::take(&mut shared[b]) >= SHARED.1 && possible && language(a) == language(b) && in_common(&says[a], &says[b]) >= SHARED.0 {
                let both = both(a, b);
                let share = both / (all[a] + all[b] - both).max(1e-6);
                if share >= ALIKE {
                    alike.push((a, b, share));
                }
            }
        }
    }
    let mut partners: BTreeMap<usize, usize> = BTreeMap::new();
    alike.iter().flat_map(|x| [x.0, x.1]).for_each(|i| *partners.entry(i).or_insert(0) += 1);
    let mut found: Vec<(f32, usize, usize, f32)> = alike
        .iter()
        .filter(|x| partners[&x.0] <= PATTERN && partners[&x.1] <= PATTERN && apart(x.0, x.1))
        .map(|&(a, b, share)| (telling(&held[a], &held[b], share, &rarity), a, b, share))
        .collect();
    // A `Dao` beside a `Manager`, time and again, is how things are done here.
    let mut custom: BTreeMap<(&str, &str), usize> = BTreeMap::new();
    let called = |a: usize, b: usize| (name(a).min(name(b)), name(a).max(name(b)));
    found.iter().for_each(|x| *custom.entry(called(x.1, x.2)).or_insert(0) += 1);
    found.retain(|x| custom[&called(x.1, x.2)] < CUSTOM);
    found.sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));
    // Each type once, beside the one it is most like.
    let mut seen: BTreeSet<usize> = BTreeSet::new();
    found.retain(|x| !seen.contains(&x.1) && !seen.contains(&x.2) && seen.insert(x.1) && seen.insert(x.2));
    found.into_iter().take(MOST).map(|(weight, a, b, share)| claim(s, &held[a], &held[b], share, weight)).collect()
}

/// How many numbers two sorted lists share.
fn in_common(a: &[usize], b: &[usize]) -> usize {
    a.iter().filter(|n| b.binary_search(n).is_ok()).count()
}

/// What a type holds, however one gets at it: `owner` for `$owner`, `_owner`,
/// `getOwner` and `is_owner`.
pub(super) fn held_as(name: &str) -> String {
    let words = parts(name);
    let of = if words.len() > 1 && ACCESS.contains(&words[0].as_str()) { &words[1..] } else { &words[..] };
    if of.is_empty() { name.to_string() } else { of.join("_") }
}

/// `RolesPage` and `TenantsPage`: named after a pattern, each for a thing of
/// its own. `OrderDetails` and `OrderRecord` are about the same thing.
fn twins(a: &str, b: &str) -> bool {
    let (x, y) = (parts(a), parts(b));
    a != b && x.first() != y.first() && x.len() == y.len() && x.len() > 1 && x.iter().zip(&y).filter(|(x, y)| x == y).count() * 2 >= x.len()
}

/// Rare names in common say the most, and more in a type that is small.
fn telling(a: &Held, b: &Held, share: f32, rarity: &Rarity) -> f32 {
    let both: Vec<f32> = a.names.iter().filter(|n| b.names.contains_key(n.0)).map(|n| 1.0 / (rarity.files(n.1).max(1) as f32).sqrt()).collect();
    // `Invoice` and `InvoiceRecord` are likelier the same than `Row` and `Fee`.
    let (x, y): (BTreeSet<String>, BTreeSet<String>) = (parts(&a.declared.name).into_iter().collect(), parts(&b.declared.name).into_iter().collect());
    let akin = x.intersection(&y).count() as f32 / x.union(&y).count().max(1) as f32;
    let size = a.names.len().max(b.names.len()) as f32;
    (1.0 + akin) * share * both.iter().sum::<f32>() / (both.len().max(1) as f32).sqrt() * (SMALL / size).min(1.0).sqrt()
}

fn claim(s: &Scene, a: &Held, b: &Held, share: f32, weight: f32) -> Claim {
    let at = |h: &Held| Some((s.path(h.file).to_string(), h.declared.line));
    let both: Vec<&str> = a.names.iter().filter(|n| b.names.contains_key(n.0)).map(|n| *n.1).collect();
    let only = |h: &Held| h.names.keys().cloned().collect::<BTreeSet<String>>();
    Claim {
        kind: Kind::WrittenTwice,
        subject: if a.declared.name == b.declared.name { a.declared.name.clone() } else { format!("{} and {}", a.declared.name, b.declared.name) },
        says: format!("hold much the same: {:.0}% of what the two say, both say", share * 100.0),
        exhibits: vec![
            Exhibit { text: format!("both have {}", listed(both.iter().copied(), 6)), at: at(a) },
            Exhibit { text: differences(&only(b), &only(a)).unwrap_or_else(|| "the same names".into()), at: at(b) },
        ],
        action: "If they mean the same, keep one. If not, what they share may be a concept of its own.".into(),
        weight,
        thin: true,
    }
}
