//! Files that are two files in one.

use super::boundaries::count;
use super::{listed, shown, Claim, Exhibit, Kind, Scene};
use crate::core::reading::naming::{Declared, Kind as Named};
use crate::core::audit::links::places::{directory, holds};
use crate::core::vocabulary::words::parts as words;
use std::collections::{BTreeMap, BTreeSet};

/// Names a group of users must have to itself.
const SHARE: usize = 3;
/// Shorter files are not worth cutting.
const LONG: u32 = 150;

pub fn claims(s: &Scene) -> Vec<Claim> {
    let mut users: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); s.corpus.files.len()];
    for &(user, used) in s.links.uses.keys() {
        users[used].insert(user);
    }
    (0..users.len()).flat_map(|f| two_in_one(s, f, &users[f]).or_else(|| grab_bag(s, f, users[f].len()))).collect()
}

/// A file this long is one people complain about...
const HUGE: u32 = 500;
/// ...when others have to read it...
const WANTED: usize = 3;
/// ...and with this many functions and classes it has parts to compare.
const PARTS: usize = 12;
/// In a cohesive file most parts hang together by using each other.
const LARGEST: f32 = 0.34;
/// Or by a word most of them share.
const THEME: f32 = 0.4;

/// No part uses many of the others, and they speak of different things.
fn grab_bag(s: &Scene, file: usize, users: usize) -> Option<Claim> {
    if s.corpus.files[file].lines < HUGE || users < WANTED {
        return None;
    }
    let declared = &s.links.namings[file].declared;
    let parts: Vec<&Declared> = declared.iter().filter(|d| matches!(d.kind, Named::Function | Named::Class)).collect();
    if parts.len() < PARTS {
        return None;
    }
    let mut group: Vec<usize> = (0..parts.len()).collect();
    for a in 0..parts.len() {
        for b in 0..parts.len() {
            if a != b && parts[a].speaks.contains(&parts[b].name) {
                let (x, y) = (group[a], group[b]);
                group.iter_mut().filter(|g| **g == x.max(y)).for_each(|g| *g = x.min(y));
            }
        }
    }
    let mut sizes: BTreeMap<usize, usize> = BTreeMap::new();
    group.iter().for_each(|g| *sizes.entry(*g).or_insert(0) += 1);
    let largest = sizes.values().copied().max().unwrap_or(0);
    if largest as f32 > LARGEST * parts.len() as f32 {
        return None;
    }
    let mut themes: BTreeMap<String, Vec<&Declared>> = BTreeMap::new();
    for p in &parts {
        words(&p.name).into_iter().collect::<BTreeSet<String>>().into_iter().for_each(|w| themes.entry(w).or_default().push(p));
    }
    if themes.values().any(|t| t.len() as f32 > THEME * parts.len() as f32) {
        return None;
    }
    let mut themes: Vec<(String, Vec<&Declared>)> = themes.into_iter().filter(|(w, t)| t.len() >= 2 && s.corpus.vocab.is_telling(w)).collect();
    themes.sort_by_key(|(w, t)| (std::cmp::Reverse(t.len()), w.clone()));
    if themes.len() < 3 {
        return None;
    }
    let exhibit = |(w, t): &(String, Vec<&Declared>)| Exhibit { text: format!("{w}: {}", listed(t.iter().map(|d| d.name.as_str()), 4)), at: Some((s.path(file).to_string(), t[0].line)) };
    Some(Claim {
        kind: Kind::GrabBag,
        subject: s.path(file).to_string(),
        says: format!("{} lines, used by at least {}: {} functions and classes in {} groups that do not use each other", s.corpus.files[file].lines, count(users, "file"), parts.len(), sizes.len()),
        exhibits: themes.iter().take(5).map(exhibit).collect(),
        action: "Split it by what its parts are about; the lines above are a start.".into(),
        weight: sizes.len() as f32,
        thin: false,
    })
}

/// Separate groups of names, each used by its own directory.
fn two_in_one(s: &Scene, file: usize, users: &BTreeSet<usize>) -> Option<Claim> {
    if s.corpus.files[file].lines < LONG {
        return None;
    }
    let home = directory(s.path(file));
    let mut places: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for &u in users {
        for x in &s.links.uses[&(u, file)] {
            places.entry(&x.name).or_default().insert(directory(s.path(u)));
        }
    }
    let mut groups: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    let mut elsewhere = 0;
    for (name, users) in &places {
        match users.iter().collect::<Vec<_>>().as_slice() {
            [one] if **one != home => groups.entry(one).or_default().push(name),
            _ => elsewhere += 1,
        }
    }
    groups.retain(|_, names| names.len() >= SHARE);
    // A directory and one inside it are not separate places.
    let all: Vec<&str> = groups.keys().copied().collect();
    if all.iter().any(|a| all.iter().any(|b| a != b && holds(a, b))) {
        return None;
    }
    // Nor are they separate things when both speak of the same.
    let subjects = |names: &Vec<&str>| names.iter().flat_map(|n| s.subjects(n)).collect::<BTreeSet<u32>>();
    let spoken: Vec<BTreeSet<u32>> = groups.values().map(subjects).collect();
    let alike = |a: &BTreeSet<u32>, b: &BTreeSet<u32>| a.intersection(b).count() as f32 / a.len().min(b.len()).max(1) as f32;
    if (0..spoken.len()).any(|a| (a + 1..spoken.len()).any(|b| alike(&spoken[a], &spoken[b]) > 0.34)) {
        return None;
    }
    let own: usize = groups.values().map(Vec::len).sum();
    // Most of what it offers must fall into such groups.
    if groups.len() < 2 || own < 2 * elsewhere {
        return None;
    }
    let line = |name: &str| s.links.namings[file].declared_at(name).map(|n| (s.path(file).to_string(), n));
    Some(Claim {
        kind: Kind::TwoInOne,
        subject: s.path(file).to_string(),
        says: format!("holds {} sets of names, each used by one place only and about something else", groups.len()),
        exhibits: groups.iter().map(|(place, names)| Exhibit { text: format!("only {} uses {}", shown(place), listed(names.iter().copied(), 4)), at: line(names[0]) }).collect(),
        action: match elsewhere {
            0 => "Give each place its part: nothing would be left.".into(),
            n => format!("Give each place its part. {} are used in several places and can stay.", count(n, "other name")),
        },
        weight: own as f32,
        thin: false,
    })
}
