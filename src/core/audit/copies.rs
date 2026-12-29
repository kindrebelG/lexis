//! Directories that are copies of each other. Said once, instead of once for
//! every type in them. And single files that are.

use super::boundaries::side;
use super::rarity::Rarity;
use super::{differences, families, listed, shown, Claim, Exhibit, Kind, Scene};
use crate::core::reading::naming;
use crate::core::audit::links::places::{file_name, holds, shared};
use std::collections::{BTreeMap, BTreeSet};

/// Of all names in two files, this share is in both.
const TWINS: f32 = 0.8;
/// Files with fewer names are alike by chance, and one that declares nothing
/// is a build's configuration.
const NAMES: usize = 10;
/// Of the names in both, this many are not in everybody's mouth: two icons
/// or two forms are alike in all that such files have in common.
const OWN: usize = 3;
/// One file by itself has to be more alike, and in more names.
const ALONE: (usize, f32) = (15, 0.9);
/// Files two directories must share to be copies.
const FILES: usize = 3;
/// ...and the share they make of the smaller one.
const MOST: f32 = 0.5;

pub struct Copies {
    /// file -> the first of its twins in copied directories, itself when
    /// there is none.
    pub original: Vec<usize>,
    /// Directories that hold the same files, with the names of those files.
    pub families: Vec<(BTreeSet<String>, BTreeSet<String>)>,
    /// Files that are twins in no such directories.
    pub twins: Vec<Vec<usize>>,
}

pub fn find(s: &Scene) -> Copies {
    let count = s.corpus.files.len();
    let names: Vec<BTreeSet<&str>> = s.links.namings.iter().map(|n| n.names().collect()).collect();
    let mut called: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
    for f in (0..count).filter(|&f| names[f].len() >= NAMES && !s.links.namings[f].declared.is_empty()) {
        called.entry((file_name(s.path(f)), s.corpus.files[f].lang)).or_default().push(f);
    }
    let rarity = Rarity::among(&s.links.namings);
    let own = |n: &&&str| !rarity.is_everybodys(n);
    let mut original: Vec<usize> = (0..count).collect();
    let mut shared: BTreeMap<(&str, &str), Vec<&str>> = BTreeMap::new();
    for files in called.values() {
        for (i, &a) in files.iter().enumerate() {
            for &b in &files[i + 1..] {
                let both = names[a].intersection(&names[b]).count() as f32;
                if both < TWINS * (names[a].len() + names[b].len()) as f32 / (1.0 + TWINS) || names[a].intersection(&names[b]).filter(own).take(OWN).count() < OWN {
                    continue;
                }
                let (x, y) = (root(&original, a), root(&original, b));
                original[x.max(y)] = x.min(y);
                let (above_a, above_b, below) = part(s.path(a), s.path(b));
                shared.entry((above_a, above_b)).or_default().push(below);
            }
        }
    }
    let mut families = families::joined(shared.into_iter().filter(|x| x.1.len() >= FILES).map(|((a, b), files)| {
        (BTreeSet::from([a.to_string(), b.to_string()]), files.into_iter().map(String::from).collect::<BTreeSet<_>>())
    }));
    let size = |place: &str| s.corpus.files.iter().filter(|f| holds(place, &f.path)).count();
    families.retain(|(places, files)| files.len() as f32 >= MOST * places.iter().map(|p| size(p)).min().unwrap_or(0) as f32);
    let covered = |f: usize| families.iter().any(|(places, files)| files.iter().any(|b| s.path(f).strip_suffix(b.as_str()).is_some_and(|p| places.contains(p.strip_suffix('/').unwrap_or(p)))));
    let mut twins: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for f in (0..count).filter(|&f| !covered(f)) {
        twins.entry(root(&original, f)).or_default().push(f);
    }
    // `route.ts` and `Icon.tsx` are named for a part they play, and those who
    // play one part are alike. A copy is the only other file of its name.
    let only = |t: &Vec<usize>| called.get(&(file_name(s.path(t[0])), s.corpus.files[t[0]].lang)).is_some_and(|c| c.len() == t.len());
    let close = |a: usize, b: usize| {
        let (both, all) = (names[a].intersection(&names[b]).count(), names[a].union(&names[b]).count());
        both >= ALONE.0 && both as f32 >= ALONE.1 * all as f32
    };
    let twins = twins.into_values().filter(|t| t.len() > 1 && only(t) && t[1..].iter().all(|&f| close(t[0], f))).collect();
    let original = (0..count).map(|f| if covered(f) { root(&original, f) } else { f }).collect();
    Copies { original, families, twins }
}

fn root(original: &[usize], mut f: usize) -> usize {
    while original[f] != f {
        f = original[f];
    }
    f
}

/// Two paths up to where they part, seen from their ends, and what is below.
fn part<'a>(a: &'a str, b: &'a str) -> (&'a str, &'a str, &'a str) {
    let mut same = 0;
    for (x, y) in a.rsplit('/').zip(b.rsplit('/')) {
        if x != y {
            break;
        }
        same += x.len() + 1;
    }
    let above = |p: &'a str| &p[..p.len().saturating_sub(same)];
    (above(a), above(b), &a[(a.len() + 1).saturating_sub(same)..])
}

pub fn claims(s: &Scene, copies: &Copies) -> Vec<Claim> {
    let claim = |(places, files): &(BTreeSet<String>, BTreeSet<String>)| {
        let at = |place: &String| (0..s.corpus.files.len()).map(|f| s.path(f)).find(|p| files.iter().any(|b| join(place, b) == **p)).map(|p| (p.to_string(), 1));
        let holds = |place: &String| files.iter().filter(|b| s.corpus.files.iter().any(|f| f.path == join(place, b))).count();
        let mut exhibits: Vec<Exhibit> = places.iter().take(4).map(|p| Exhibit { text: format!("{} has {} of them", shown(p), holds(p)), at: at(p) }).collect();
        if places.len() > 4 {
            exhibits.push(Exhibit { text: format!("{} more directories", places.len() - 4), at: None });
        }
        Claim {
            kind: Kind::CopiedDirectory,
            subject: super::places(places.iter().map(String::as_str), 2),
            says: format!("{} directories hold nearly the same files: {}", places.len(), listed(files.iter().map(String::as_str), 4)),
            exhibits,
            action: "If they are kept as snapshots, leave them out with an `.ignore` file: every number here counts them too. If all are in use, make them one.".into(),
            weight: (files.len() * (places.len() - 1)) as f32,
            thin: false,
        }
    };
    copies.families.iter().map(claim).collect()
}

/// A file that is there twice, where no type in it says so already.
pub fn files(s: &Scene, copies: &Copies, told: &[Claim]) -> Vec<Claim> {
    let told: BTreeSet<&str> = told.iter().flat_map(|c| &c.exhibits).filter_map(|e| e.at.as_ref()).map(|at| at.0.as_str()).collect();
    let names = |f: usize| -> BTreeSet<&str> { s.links.namings[f].names().collect() };
    let claim = |twins: &Vec<usize>| {
        let first = twins[0];
        let mut differ = false;
        let exhibit = |&f: &usize| {
            let text = differences(&names(f), &names(first));
            differ |= text.is_some();
            Exhibit { text: text.unwrap_or_else(|| "the same names".into()), at: Some((s.path(f).to_string(), 1)) }
        };
        let others: Vec<Exhibit> = twins[1..].iter().take(4).map(exhibit).collect();
        let declared: BTreeSet<(bool, &str)> = s.links.namings[first].declared.iter().map(|d| (!matches!(d.kind, naming::Kind::Type | naming::Kind::Class), d.name.as_str())).collect();
        let mut exhibits = vec![Exhibit { text: format!("declares {}", listed(declared.iter().map(|d| d.1), 6)), at: Some((s.path(first).to_string(), 1)) }];
        exhibits.extend(others);
        Claim {
            kind: Kind::WrittenTwice,
            subject: file_name(s.path(first)).to_string(),
            says: format!("is nearly the same file in {} places{}", twins.len(), if differ { ", and they have begun to differ" } else { "" }),
            exhibits,
            action: "Keep one and let the others use it. If they are meant to go their own ways, name them for what sets them apart.".into(),
            weight: names(first).len() as f32 / 4.0 * (twins.len() - 1) as f32,
            thin: false,
        }
    };
    // Files that part at the same two places are one story: the one that says
    // most stands for the others.
    let mut stories: BTreeMap<(&str, &str), Vec<&Vec<usize>>> = BTreeMap::new();
    for t in copies.twins.iter().filter(|t| !t.iter().any(|&f| told.contains(s.path(f)))) {
        let (a, b) = (s.path(t[0]), s.path(t[1]));
        let above = shared(a, b);
        stories.entry((side(a, above).unwrap_or(above), side(b, above).unwrap_or(above))).or_default().push(t);
    }
    let tell = |mut files: Vec<&Vec<usize>>| {
        files.sort_by_key(|t| (std::cmp::Reverse(names(t[0]).len()), t[0]));
        let mut told = claim(files[0]);
        if files.len() > 1 {
            told.exhibits.push(Exhibit { text: format!("so are {}", listed(files[1..].iter().map(|t| file_name(s.path(t[0]))), 5)), at: None });
            told.weight += files[1..].iter().map(|t| names(t[0]).len() as f32 / 4.0).sum::<f32>();
        }
        told
    };
    stories.into_values().map(tell).collect()
}

fn join(place: &str, below: &str) -> String {
    if place.is_empty() { below.to_string() } else { format!("{place}/{below}") }
}
