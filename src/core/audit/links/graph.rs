//! Who uses whom. Where syntax trees have read both sides, they decide (see
//! `trust`); this is for the languages without. Links rest on names declared in exactly one document; a
//! name declared in several is kept as a possible link, which can speak
//! against a claim but never for one.

use super::fields::{self, PAIRS};
use crate::core::reading::naming::{is_distinctive, Kind, Mention, Naming};
use super::places::{called, directory, file_name, in_common, joined};
use super::ways::{leads_there, lies_at, plain, points_at, Ways};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Clone, Debug, PartialEq)]
pub struct Use {
    pub name: String,
    /// Where it is mentioned.
    pub line: u32,
    pub kind: Kind,
}

#[derive(Default)]
pub struct Links {
    /// (user, used) -> what for, in order of appearance.
    pub uses: BTreeMap<(usize, usize), Vec<Use>>,
    /// The same links from the other end: (used, user).
    used_by: BTreeSet<(usize, usize)>,
    /// Links an import speaks for, or that are in a language whose imports do
    /// not tell. A few wrong links among thousands do no harm, unless a claim
    /// rests on those few: then it should rest on these.
    pub sure: BTreeSet<(usize, usize)>,
    /// Links that may exist: (user, used).
    pub possible: BTreeSet<(usize, usize)>,
    /// What each document declares and mentions.
    pub namings: Vec<Naming>,
}

/// In a language where at least this share of links is brought in by a
/// statement, a mention without one is probably another thing of that name.
const BRINGS: f32 = 0.7;

/// Where at least this share of links comes from a document whose path is
/// partly written in an import, one that is not is probably no link.
const POINTS: f32 = 0.6;

/// Where at least this share of what is brought in lies on the way its import
/// names, a thing that does not is another thing of that name.
const LEADS: f32 = 0.9;

/// Where at least this share of links between directories is spoken for by an
/// import, one that is not is no ground for a claim.
const TOLD: f32 = 0.6;

/// A place spelled out has no more words than this; a statement with more
/// brings in many things.
const STEPS: usize = 24;

impl Links {
    pub fn between(paths: &[String], namings: Vec<Naming>) -> Links {
        let mut home: HashMap<&str, Vec<(usize, Kind)>> = HashMap::new();
        for (f, n) in namings.iter().enumerate() {
            for d in &n.declared {
                let homes = home.entry(&d.name).or_default();
                if homes.iter().all(|h| h.0 != f) {
                    homes.push((f, d.kind));
                }
            }
        }
        // How many documents go by a name: `types` says little about which.
        let mut names: HashMap<&str, usize> = HashMap::new();
        paths.iter().for_each(|p| *names.entry(called(p)).or_insert(0) += 1);
        let ways = Ways::learn(paths, &namings, &home);
        let given = fields::given(&namings, &home);
        // Where a name is given to a field, so that it means that field nearby.
        let mut givers: HashMap<(&str, &str), Vec<usize>> = HashMap::new();
        for (f, names) in given.iter().enumerate() {
            names.iter().filter(|w| home.contains_key(**w)).for_each(|w| givers.entry((namings[f].language, w)).or_default().push(f));
        }
        // Documents by where they stand, without their endings.
        let standing_at: HashMap<&str, usize> = paths.iter().enumerate().map(|(d, p)| (p.rfind('.').filter(|dot| !p[*dot..].contains('/')).map_or(&p[..], |dot| &p[..dot]), d)).collect();
        let mut by_name: HashMap<&str, Vec<usize>> = HashMap::new();
        paths.iter().enumerate().for_each(|(i, p)| by_name.entry(called(p)).or_default().push(i));
        type Found<'n> = Vec<((usize, usize), Use, &'n Mention)>;
        let read: Vec<(Found, Vec<(usize, usize)>)> = namings.par_iter().enumerate().map(|(f, n)| {
            let mut found: Found = vec![];
            let mut possible = vec![];
            for (name, mention) in &n.mentions {
                let Some(homes) = home.get(name.as_str()).filter(|_| mention.brought || !n.bound.contains(name) && !given[f].contains(name.as_str())) else { continue };
                if n.is_alias(name) {
                    continue;
                }
                let same_place = |d: usize| directory(&paths[d]) == directory(&paths[f]);
                // `idb.openStore` is a use of `idb.ts`, `model.Feed` one of a
                // document in `model/`; `order.openStore` may be anything's.
                let through = mention.through.as_deref().map(plain);
                let reached = |d: usize| match &through {
                    None => true,
                    Some(t) => {
                        let from = n.mentions.get(mention.through.as_deref().unwrap_or("")).map_or(&[][..], |m| &m.from);
                        // `setting` is the one its import spells out.
                        match n.spelled.get(mention.through.as_deref().unwrap_or("")).filter(|p| ways.spelled_here(p)) {
                            Some(p) => lies_at(p, directory(&paths[d])),
                            None if !n.spelled.is_empty() && from.is_empty() && !same_place(d) && ways.spells(n.language) => false,
                            None => !t.is_empty() && ways.is_called(d, t) && ways.on_the_way(from, d),
                        }
                    }
                };
                // A plain name counts when its document is named with it:
                // `communities::louvain`, `import Button from './Button'`,
                // or for it: `Order` of `order.rb`.
                let told_apart = |d: usize| names[called(&paths[d])] == 1 || same_place(d) || n.sources.contains(file_name(directory(&paths[d])));
                let named = |d: usize| {
                    let its_own = ways.own_name(d) == plain(name) && name.starts_with(|c: char| c.is_uppercase());
                    name.len() >= 2 && (through.is_some() || told_apart(d) && (mention.brought && n.sources.contains(called(&paths[d])) || its_own && (same_place(d) || mention.brought)))
                };
                let language = |d: usize| namings[d].language == n.language;
                let fits = |d: usize| d != f && reached(d) && (is_distinctive(name) || named(d) && (!mention.brought || ways.on_the_way(&mention.from, d) && ways.from_here(&mention.from, d)));
                let use_of = |kind: Kind| Use { name: name.clone(), line: mention.line, kind };
                // `total = 3` in a script is nobody else's `total`, unless it is
                // asked for.
                let loose = |h: &(usize, Kind)| h.1 == Kind::Value && name.starts_with(|c: char| c.is_lowercase()) && !mention.brought && through.is_none() && !same_place(h.0);
                // A type inside another is reached through that one.
                let hidden = |h: &(usize, Kind)| {
                    let around = namings[h.0].declared.iter().filter(|x| x.name == *name).map(|x| x.under.as_ref());
                    around.flatten().next().is_some_and(|outer| h.0 != f && !mention.brought && !n.mentions.contains_key(outer))
                };
                let homes: Vec<(usize, Kind)> = homes.iter().filter(|h| !loose(h) && !hidden(h)).copied().collect();
                // `from models.seat import Seat` speaks of the document
                // `models/seat`, not of a `seat` declared somewhere else.
                let words_met = |d: usize| ways.words_met(&mention.from, d);
                if mention.brought && !mention.from.is_empty() {
                    let here = homes.iter().map(|h| words_met(h.0)).max().unwrap_or(0);
                    if by_name.get(name.as_str()).is_some_and(|docs| docs.iter().any(|&d| namings[d].language == n.language && words_met(d) > here)) {
                        continue;
                    }
                }
                // `use seat::Seat` beside `seat.rs`.
                if mention.brought && by_name.get(name.as_str()).is_some_and(|docs| docs.iter().any(|&d| d != f && same_place(d) && namings[d].language == n.language)) && !homes.iter().any(|h| same_place(h.0)) {
                    continue;
                }
                // `./captain/inboxes` is that document. Unless it passes names
                // on, what it brings is declared there.
                let pointed = n.near.iter().find(|x| mention.brought && x.2.contains(name)).and_then(|x| {
                    let place = joined(directory(&paths[f]), &x.0);
                    let bare = place.rfind('.').filter(|dot| !place[*dot..].contains('/')).map_or(&place[..], |dot| &place[..dot]);
                    standing_at.get(&place[..]).or_else(|| standing_at.get(bare)).copied()
                });
                let passes_on = |d: usize| file_name(&paths[d]).starts_with("index.") || namings[d].mentions.contains_key(name);
                if pointed.is_some_and(|d| homes.iter().all(|h| h.0 != d) && !passes_on(d)) {
                    continue;
                }
                // `ProviderManager` is a field of the class next door.
                // So is `Amount` in `price.Amount`.
                let by_import = mention.through.as_ref().is_some_and(|t| n.mentions.get(t).is_some_and(|m| m.brought));
                if !mention.brought && !by_import {
                    let nearest = homes.iter().map(|h| in_common(&paths[h.0], &paths[f])).max().unwrap_or(0);
                    if givers.get(&(n.language, name.as_str())).is_some_and(|g| g.iter().any(|&g| g != f && in_common(&paths[g], &paths[f]) > nearest)) {
                        possible.extend(homes.iter().map(|h| (f, h.0)));
                        continue;
                    }
                }
                let own: Vec<&(usize, Kind)> = homes.iter().filter(|h| language(h.0)).collect();
                let fitting: Vec<&&(usize, Kind)> = own.iter().filter(|h| fits(h.0)).collect();
                // Of several homes, the import, the qualifier or the place may
                // say which.
                let nearest = own.iter().map(|h| in_common(&paths[h.0], &paths[f])).max();
                let told: Vec<&&&(usize, Kind)> = fitting
                    .iter()
                    .filter(|h| match (&through, mention.brought) {
                        (Some(_), _) => true,
                        (None, true) => Some(in_common(&paths[h.0], &paths[f])) == nearest && n.sources.contains(called(&paths[h.0])) && told_apart(h.0) || ways.names_the_directory_of(&mention.from, h.0),
                        (None, false) => same_place(h.0) && own.iter().all(|o| o.0 != f),
                    })
                    .collect();
                match (homes.as_slice(), fitting.as_slice(), told.as_slice()) {
                    ([(d, kind)], [_], _) => found.push(((f, *d), use_of(*kind), mention)),
                    // The only home, in another language: see below.
                    ([(d, kind)], [], _) if !language(*d) && reached(*d) && is_distinctive(name) => found.push(((f, *d), use_of(*kind), mention)),
                    (_, _, [(d, kind)]) => found.push(((f, *d), use_of(*kind), mention)),
                    _ => possible.extend(homes.iter().map(|h| (f, h.0))),
                }
            }
            (found, possible)
        }).collect();
        let mut found: Found = vec![];
        let mut possible = BTreeSet::new();
        for (some, maybe) in read {
            found.extend(some);
            possible.extend(maybe);
        }
        // `import ledger` takes a document by its name.
        for (f, n) in namings.iter().enumerate() {
            for (name, mention) in n.mentions.iter().filter(|m| m.1.brought && m.0.len() >= 3 && !n.is_alias(m.0)) {
                let Some(documents) = by_name.get(name.as_str()) else { continue };
                let near: Vec<usize> = documents.iter().copied().filter(|&d| d != f && directory(&paths[d]) == directory(&paths[f])).collect();
                // The line has to say where it is, when it is not here.
                let said = |d: usize| ways.names_the_directory_of(&mention.from, d) && !ways.any_abroad(&mention.from, d);
                let one = match (near.as_slice(), documents.as_slice()) {
                    ([d], _) => *d,
                    ([], [d]) if *d != f && is_distinctive(name) && said(*d) => *d,
                    _ => continue,
                };
                // `storage` of `storage/storage.go` is the directory.
                if namings[f].language == namings[one].language && !ways.is_named_for_its_directory(one) {
                    found.push(((f, one), Use { name: name.clone(), line: mention.line, kind: Kind::Value }, mention));
                }
            }
        }
        // Learnt from the collection, not from the language: how many of the
        // links in its documents are brought in by name, and how many come
        // from a document that is at least pointed at?
        let through = |f: usize, m: &Mention| m.through.as_ref().is_some_and(|t| namings[f].mentions.get(t).is_none_or(|m| m.brought));
        let named = |f: usize, m: &Mention| m.brought || through(f, m);
        // Within a directory many languages need no import.
        let near = |link: (usize, usize)| directory(&paths[link.0]) == directory(&paths[link.1]);
        let mut habit: HashMap<(&str, bool), [usize; 6]> = HashMap::new();
        for (link, _, mention) in &found {
            let h = habit.entry((namings[link.0].language, near(*link))).or_default();
            h[0] += 1;
            h[1] += usize::from(named(link.0, mention));
            h[2] += usize::from(points_at(&namings[link.0], &paths[link.1]));
            h[3] += usize::from(mention.brought);
            h[4] += usize::from(mention.brought && ways.on_the_way(&mention.from, link.1));
            h[5] += usize::from(mention.brought && ways.spelled_out(&mention.from, link.1));
        }
        let strict = |link: (usize, usize)| habit.get(&(namings[link.0].language, near(link))).is_some_and(|h| h[4] as f32 >= LEADS * h[3] as f32);
        let to_the_letter = |link: (usize, usize)| habit.get(&(namings[link.0].language, near(link))).is_some_and(|h| h[3] >= PAIRS && h[5] as f32 >= LEADS * h[3] as f32);
        // A name that the code beside it gives to something, unasked for.
        let mut beside: HashMap<(&str, &str), HashSet<&str>> = HashMap::new();
        for (n, p) in namings.iter().zip(paths) {
            beside.entry((n.language, directory(p))).or_default().extend(n.bound.iter().map(String::as_str));
        }
        let taken_here = |f: usize, name: &str| beside.get(&(namings[f].language, directory(&paths[f]))).is_some_and(|b| b.contains(name));
        let does = |link: (usize, usize), what: usize, share: f32| habit.get(&(namings[link.0].language, near(link))).is_some_and(|h| h[what] as f32 >= share * h[0] as f32);
        let mut uses: BTreeMap<(usize, usize), Vec<Use>> = BTreeMap::new();
        let mut sure = BTreeSet::new();
        for (link, what, mention) in found {
            // Across languages the same name is seldom the same thing.
            let alike = namings[link.0].language == namings[link.1].language;
            let by_name = named(link.0, mention) || alike && !does(link, 1, BRINGS);
            let by_place = points_at(&namings[link.0], &paths[link.1]) || near(link) || !does(link, 2, POINTS);
            let by_way = !mention.brought || (ways.on_the_way(&mention.from, link.1) || !strict(link)) && (ways.spelled_out(&mention.from, link.1) || !to_the_letter(link));
            if by_name && by_place && by_way {
                // Brought in and left lying, or somebody else's nearby.
                let doubtful = if mention.brought { !mention.used } else { mention.through.is_none() && !near(link) && taken_here(link.0, &what.name) };
                if !doubtful && (named(link.0, mention) || near(link) || leads_there(&namings[link.0], &paths[link.0], &paths[link.1])) {
                    sure.insert(link);
                }
                uses.entry(link).or_default().push(what);
            } else {
                possible.insert(link);
            }
        }
        // `import * as store from './store'`: no name was followed, but the
        // document is named by where it is.
        let mut standing: HashMap<&str, Vec<usize>> = HashMap::new();
        for (d, p) in paths.iter().enumerate() {
            let own = file_name(p);
            let stem = &p[..p.len() - own.len() + own.rfind('.').unwrap_or(own.len())];
            standing.entry(stem).or_default().push(d);
            if ["index", "mod", "__init__"].contains(&file_name(stem)) {
                standing.entry(directory(p)).or_default().push(d);
            }
        }
        for (f, n) in namings.iter().enumerate() {
            for (path, line, names) in &n.near {
                let place = joined(directory(&paths[f]), path);
                let bare = place.rfind('.').filter(|dot| place[*dot..].find('/').is_none()).map_or(&place[..], |dot| &place[..dot]);
                let Some(&[d]) = standing.get(&place[..]).or_else(|| standing.get(bare)).map(|d| &d[..]) else { continue };
                let followed = uses.range((f, 0)..(f + 1, 0)).any(|(_, u)| u.iter().any(|u| names.contains(&u.name)));
                if d != f && !followed {
                    sure.insert((f, d));
                    let kind = if names.iter().any(|w| w == "type") { Kind::Type } else { Kind::Value };
                    uses.entry((f, d)).or_default().push(Use { name: called(&paths[d]).to_string(), line: *line, kind });
                }
            }
        }
        // `~/lib/formula/formulas` spells out one document, and only one:
        // whatever is taken from it, and however plain its name, is there.
        let mut tails: HashMap<String, Vec<usize>> = HashMap::new();
        for (d, p) in paths.iter().enumerate() {
            let own = file_name(p);
            let stem = &p[..p.len() - own.len() + own.rfind('.').unwrap_or(own.len())];
            let stem = if ["index", "mod", "__init__"].contains(&file_name(stem)) { directory(p) } else { stem };
            let steps: Vec<String> = stem.split('/').map(plain).collect();
            (2..=steps.len()).for_each(|n| tails.entry(steps[steps.len() - n..].concat()).or_default().push(d));
        }
        for (f, n) in namings.iter().enumerate() {
            for (name, mention) in n.mentions.iter().filter(|m| m.1.brought && m.1.used && (2..=STEPS).contains(&m.1.from.len())) {
                let words: Vec<String> = mention.from.iter().map(|w| plain(w)).collect();
                let spelled = (0..words.len() - 1).find_map(|skip| tails.get(&words[skip..].concat()));
                let Some(&[d]) = spelled.map(|d| &d[..]) else { continue };
                let followed = uses.range((f, 0)..(f + 1, 0)).any(|(_, u)| u.iter().any(|u| u.name == *name));
                if d != f && !followed && namings[d].language == n.language {
                    let kind = namings[d].declared.iter().find(|x| x.name == *name).map_or(Kind::Value, |x| x.kind);
                    sure.insert((f, d));
                    uses.entry((f, d)).or_default().push(Use { name: name.clone(), line: mention.line, kind });
                }
            }
        }
        uses.values_mut().for_each(|u| {
            u.sort_by(|a, b| (a.line, &a.name).cmp(&(b.line, &b.name)));
            u.dedup_by(|a, b| a.name == b.name);
        });
        possible.retain(|l| !uses.contains_key(l));
        // Learnt as well: where most links have no import to speak for them,
        // that one has none says nothing.
        let mut told: HashMap<&str, [usize; 2]> = HashMap::new();
        for link in uses.keys().filter(|l| !near(**l)) {
            let t = told.entry(namings[link.0].language).or_default();
            t[0] += 1;
            t[1] += usize::from(sure.contains(link));
        }
        sure.extend(uses.keys().filter(|l| told.get(namings[l.0].language).is_none_or(|t| (t[1] as f32) < TOLD * t[0] as f32)));
        let used_by = uses.keys().map(|l| (l.1, l.0)).collect();
        Links { uses, used_by, sure, possible, namings }
    }

    /// Links somebody else is sure of (a compiler, a build tool), with the
    /// line they were found in.
    pub fn add(&mut self, known: impl IntoIterator<Item = (usize, usize, u32, Vec<String>, bool)>) {
        for (user, used, line, names, only_types) in known.into_iter().filter(|k| k.0 != k.1) {
            let uses = self.uses.entry((user, used)).or_default();
            if uses.is_empty() {
                uses.extend(names.into_iter().map(|name| Use { name, line, kind: if only_types { Kind::Type } else { Kind::Value } }));
            }
            self.used_by.insert((used, user));
            self.sure.insert((user, used));
            self.possible.remove(&(user, used));
        }
    }

    /// Between two of these documents every link is known: a guess that is not
    /// among the known ones only may be there.
    pub fn trust(&mut self, read: &BTreeSet<usize>, known: &BTreeSet<(usize, usize)>) {
        let guessed: Vec<(usize, usize)> = self.uses.keys().filter(|l| read.contains(&l.0) && read.contains(&l.1) && !known.contains(l)).copied().collect();
        for link in guessed {
            self.uses.remove(&link);
            self.used_by.remove(&(link.1, link.0));
            self.sure.remove(&link);
            self.possible.insert(link);
        }
    }

    pub fn users(&self, used: usize) -> impl Iterator<Item = usize> + '_ {
        self.used_by.range((used, 0)..(used + 1, 0)).map(|l| l.1)
    }

    /// The documents this one uses.
    pub fn taken(&self, user: usize) -> impl Iterator<Item = usize> + '_ {
        self.uses.range((user, 0)..(user + 1, 0)).map(|l| l.0 .1)
    }

    /// Is there a link to or from it?
    pub fn is_linked(&self, document: usize) -> bool {
        self.taken(document).next().is_some() || self.users(document).next().is_some()
    }

    /// Does it use one of these, or may it?
    pub fn may_take(&self, user: usize, wanted: impl Fn(usize) -> bool) -> bool {
        self.taken(user).any(&wanted) || self.possible.range((user, 0)..(user + 1, 0)).any(|l| wanted(l.1))
    }

    /// The names taken over these links, each of which there is.
    pub fn names(&self, links: &[(usize, usize)]) -> BTreeSet<&str> {
        links.iter().flat_map(|l| &self.uses[l]).map(|u| u.name.as_str()).collect()
    }

    /// Is nothing but types taken over these links?
    pub fn only_types<'a>(&self, links: impl IntoIterator<Item = &'a (usize, usize)>) -> bool {
        links.into_iter().all(|l| self.uses[l].iter().all(|u| u.kind == Kind::Type))
    }
}

#[cfg(test)]
mod tests {
    use crate::core::reading::naming::Declared;
    use super::*;

    #[test]
    fn a_name_with_two_homes_is_only_a_possible_link() {
        let naming = |declares: &[&str], mentions: &[&str]| Naming {
            declared: declares.iter().map(|n| Declared { name: n.to_string(), line: 1, kind: Kind::Function, under: None, inside: Default::default(), speaks: Default::default() }).collect(),
            bound: declares.iter().map(|n| n.to_string()).collect(),
            language: "any",
            sources: Default::default(),
            near: vec![],
            spelled: Default::default(),
            beside: vec![],
            mentions: mentions.iter().map(|n| (n.to_string(), Mention { line: 2, through: None, brought: false, used: true, from: vec![] })).collect(),
        };
        let paths: Vec<String> = ["a", "b", "c"].map(String::from).to_vec();
        let l = Links::between(&paths, vec![naming(&["payInvoice", "sharedName"], &[]), naming(&["sharedName", "run"], &["payInvoice"]), naming(&[], &["payInvoice", "sharedName", "run"])]);
        assert_eq!(l.uses.keys().copied().collect::<Vec<_>>(), [(1, 0), (2, 0)]);
        assert_eq!(l.possible.iter().copied().collect::<Vec<_>>(), [(2, 1)]);
    }
}
