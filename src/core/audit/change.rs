//! What a change does to the boundaries of a collection: only what is new, held
//! against how things were done before it.

use super::boundaries::side;
use super::links::graph::Links;
use super::links::places::{directory, shared};
use super::rarity::Rarity;
use super::renamed::held_as;
use super::{listed, shown};
use crate::core::corpus::Corpus;
use crate::core::reading::naming::{Declared, Kind, Naming};
use crate::core::vocabulary::dictionary::Dict;
use crate::core::vocabulary::words::parts;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

/// So many uses in one direction, and at most one in so many back, make it the
/// way things go.
const SETTLED: usize = 3;
const ODDS: usize = 5;
/// Two types say the same from this share on, with so many names in common.
const ALIKE: f32 = 0.35;
const NAMES: usize = 4;
/// Of these, so many must not be everybody's words.
const OWN: usize = 2;
/// Two files say the same from this share on, with so many names each.
const COPIED: f32 = 0.6;
const ENOUGH: usize = 6;

/// One version of a collection.
pub struct Version<'a> {
    pub corpus: &'a Corpus,
    pub links: &'a Links,
}

impl Version<'_> {
    fn path(&self, file: usize) -> &str {
        &self.corpus.files[file].path
    }

    fn find(&self, path: &str) -> Option<usize> {
        self.corpus.files.binary_search_by(|f| f.path.as_str().cmp(path)).ok()
    }

    /// (a, b) -> uses by files in `a` of files in `b`, side by side.
    fn directions(&self) -> BTreeMap<(&str, &str), usize> {
        let mut out = BTreeMap::new();
        for &(user, used) in self.links.uses.keys() {
            if let Some(pair) = sides(self.path(user), self.path(used)) {
                *out.entry(pair).or_insert(0) += 1;
            }
        }
        out
    }
}

fn sides<'a>(user: &'a str, used: &'a str) -> Option<(&'a str, &'a str)> {
    let above = shared(user, used);
    Some((side(user, above)?, side(used, above)?))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Matter {
    /// Uses against the way two directories depend on each other.
    Direction,
    /// Deals with a database, cache or service.
    Machine,
    /// A type much like one there is.
    Type,
    /// Files much like others there are.
    Copy,
}

/// Something new, and what there was.
#[derive(Clone, Debug)]
pub struct Finding {
    pub matter: Matter,
    pub path: String,
    pub line: u32,
    pub says: String,
    /// The clearest first.
    pub weight: f32,
}

pub struct Review {
    /// Files that are new or not as they were, among those lexis reads.
    pub changed: BTreeSet<String>,
    /// Files that went elsewhere: the path they had, and the one they have.
    pub moved: Vec<(String, String)>,
    pub findings: Vec<Finding>,
}

/// Which file was which, across a change.
struct Since<'a> {
    /// For each file after it, the one it was before, unless it is new.
    was: Vec<Option<usize>>,
    /// The path a file that moved has now, by the one it had.
    now: BTreeMap<&'a str, &'a str>,
}

impl<'a> Since<'a> {
    fn of(before: &Version, after: &Version, moved: &'a BTreeMap<String, String>) -> Self {
        let was = after.corpus.files.iter().map(|f| before.find(moved.get(&f.path).unwrap_or(&f.path))).collect();
        Since { was, now: moved.iter().map(|(to, from)| (from.as_str(), to.as_str())).collect() }
    }

    fn now<'p>(&self, then: &'p str) -> &'p str
    where
        'a: 'p,
    {
        self.now.get(then).copied().unwrap_or(then)
    }
}

/// `changed` are the paths, after the change, of what is new or not as it was;
/// `moved` says of a path there which one it had.
pub fn introduced(before: &Version, after: &Version, changed: &BTreeSet<String>, moved: &BTreeMap<String, String>, dict: &Dict) -> Vec<Finding> {
    let files: Vec<usize> = changed.iter().filter_map(|p| after.find(p)).collect();
    let since = Since::of(before, after, moved);
    let mut out = directions(before, after, &since, &files);
    let rarity = Rarity::among(&after.links.namings);
    let (copied, rewritten) = copies(before, after, &since, &files, &rarity);
    let told: BTreeSet<String> = copied.iter().map(|c| c.path.clone()).collect();
    let new: Vec<usize> = files.iter().copied().filter(|f| !rewritten.contains(f)).collect();
    out.extend(types(before, after, &since, &new, &rarity).into_iter().filter(|t| !told.iter().any(|d| t.path.starts_with(d.as_str()))));
    // What a copy deals with, its original did.
    out.extend(machines(before, after, &since, &new, dict).into_iter().filter(|m| !told.iter().any(|d| m.path.starts_with(d.as_str()))));
    out.extend(copied);
    out.sort_by(|a, b| a.matter.cmp(&b.matter).then(b.weight.total_cmp(&a.weight)).then_with(|| (&a.path, a.line).cmp(&(&b.path, b.line))));
    out
}

fn directions(before: &Version, after: &Version, since: &Since, files: &[usize]) -> Vec<Finding> {
    let was = before.directions();
    let mut out = vec![];
    for &user in files {
        // What it used before, under the paths those have now. A use that a
        // move has taken into other directories counts as new.
        let old: BTreeSet<&str> = since.was[user]
            .into_iter()
            .flat_map(|u| before.links.taken(u).map(move |f| (before.path(u), before.path(f))))
            .filter(|&(by, then)| sides(by, then) == sides(after.path(user), since.now(then)))
            .map(|(_, then)| since.now(then))
            .collect();
        // One line for each directory it reaches.
        let mut reached: BTreeMap<(&str, &str), Vec<usize>> = BTreeMap::new();
        for used in after.links.taken(user).filter(|u| !old.contains(after.path(*u))) {
            if let Some(pair) = sides(after.path(user), after.path(used)) {
                reached.entry(pair).or_default().push(used);
            }
        }
        for ((from, to), used) in reached {
            let count = |a, b| was.get(&(a, b)).copied().unwrap_or(0);
            let (same, other) = (count(from, to), count(to, from));
            if other < SETTLED || same * ODDS > other {
                continue;
            }
            let sure = used.iter().find(|u| after.links.sure.contains(&(user, **u)));
            let shown_use = *sure.unwrap_or(&used[0]);
            let link = (user, shown_use);
            out.push(Finding {
                matter: Matter::Direction,
                path: after.path(user).to_string(),
                line: after.links.uses[&link][0].line,
                says: format!(
                    "now uses {} of {}. Until now {} used {} {other} times, and the other way {}{}",
                    listed(after.links.names(&[link]).into_iter(), 3),
                    after.path(shown_use),
                    shown(to),
                    shown(from),
                    if same == 0 { "never".to_string() } else { format!("{same} times") },
                    if sure.is_none() { " (no import says so: perhaps another thing of that name)" } else { "" }
                ),
                weight: other as f32 / (same + 1) as f32 * if sure.is_some() { 1.0 } else { 0.1 },
            });
        }
    }
    out
}

/// The libraries and stores a file takes in.
fn taken(naming: &Naming, dict: &Dict) -> BTreeSet<&'static str> {
    let libraries = dict.matters.iter().flat_map(|m| naming.libraries(m));
    let stores = naming.mentions.iter().filter(|(_, m)| m.brought && m.used).flat_map(|(n, m)| m.from.iter().chain([n])).filter_map(|w| dict.handle(w));
    libraries.chain(stores).collect()
}

fn machines(before: &Version, after: &Version, since: &Since, files: &[usize], dict: &Dict) -> Vec<Finding> {
    let mut out = vec![];
    for &file in files {
        let naming = &after.links.namings[file];
        let path = after.path(file);
        let old = since.was[file].map(|f| &before.links.namings[f]);
        let had = old.map(|n| taken(n, dict)).unwrap_or_default();
        let place = directory(path);
        let beside: Vec<usize> = (0..before.corpus.files.len()).filter(|&f| directory(before.path(f)) == place && before.path(f) != path && since.was[file] != Some(f)).collect();
        let theirs: Vec<BTreeSet<&str>> = beside.iter().map(|&f| taken(&before.links.namings[f], dict)).collect();
        // What half of its neighbours take in is how it is done there.
        let usual = |w: &str| theirs.iter().filter(|t| t.contains(w)).count() * 2 > theirs.len();
        let new: BTreeSet<&str> = taken(naming, dict).difference(&had).copied().filter(|w| !usual(w)).collect();
        // Names of storage or cloud that neither it nor its neighbours had:
        // `cache` in `Rails.cache`, `find_by_sql`.
        // The whole name: a `persistError` keeps no database.
        let speaks = |n: &str| dict.handle(n).is_some() || dict.matters.iter().any(|m| m.acts && m.libraries && m.proofs.contains(&n.to_lowercase().as_str()));
        let known = |n: &str| old.is_some_and(|o| o.mentions.contains_key(n) || o.declared_at(n).is_some()) || beside.iter().any(|&f| before.links.namings[f].mentions.contains_key(n));
        let words: BTreeSet<&str> = naming.mentions.iter().filter(|(n, m)| m.used && speaks(n) && !known(n) && naming.declared_at(n).is_none()).map(|(n, _)| n.as_str()).collect();
        if new.is_empty() && words.is_empty() || dict.houses_drivers(path.rsplit_once('.').map_or(path, |p| p.0)) {
            continue;
        }
        if new.is_empty() && beside.is_empty() {
            continue;
        }
        let do_too = theirs.iter().filter(|t| new.iter().any(|w| t.contains(w))).count();
        let line = naming.mentions.iter().filter(|(n, m)| words.contains(n.as_str()) || new.iter().any(|w| n.to_lowercase().contains(w) || m.from.iter().any(|f| f.eq_ignore_ascii_case(w)))).map(|x| x.1.line).min().unwrap_or(1);
        let what = match new.is_empty() {
            false => format!("now takes in {}; {do_too} of the {} files beside it do", listed(new.iter().copied(), 4), beside.len()),
            true => format!("now speaks of {}, as no file beside it does ({} there)", listed(words.iter().copied(), 4), beside.len()),
        };
        out.push(Finding { matter: Matter::Machine, path: path.to_string(), line, says: what, weight: if new.is_empty() { words.len() as f32 * 0.1 } else { 2.0 - do_too as f32 / beside.len().max(1) as f32 } });
    }
    out
}

/// Steps of a migration look alike on purpose, and are never changed again.
fn is_past(path: &str) -> bool {
    parts(directory(path)).iter().any(|p| p == "migration" || p == "migrate")
}

fn is_type(d: &Declared) -> bool {
    matches!(d.kind, Kind::Type | Kind::Class)
}

/// What a type holds: the name without accessors, and one way it is written.
fn held(d: &Declared) -> BTreeMap<String, &str> {
    d.inside.iter().filter(|n| **n != d.name).map(|n| (held_as(n), n.as_str())).collect()
}

/// Types that are no longer where they were declared.
fn left<'a>(before: &'a Version, after: &Version, since: &Since) -> Vec<&'a Declared> {
    (0..before.corpus.files.len())
        .flat_map(|b| {
            let still = after.find(since.now(before.path(b))).map(|a| &after.links.namings[a]);
            before.links.namings[b].declared.iter().filter(move |d| is_type(d) && still.is_none_or(|n| n.declared.iter().all(|x| x.name != d.name)))
        })
        .collect()
}

/// The same type, by its name and nearly all it holds.
fn is_the(a: &Declared, b: &Declared) -> bool {
    let (x, y) = (held(a), held(b));
    a.name == b.name && 2 * x.keys().filter(|k| y.contains_key(*k)).count() * 5 >= (x.len() + y.len()) * 4
}

fn types(before: &Version, after: &Version, since: &Since, files: &[usize], rarity: &Rarity) -> Vec<Finding> {
    let gone = left(before, after, since);
    let new: Vec<(usize, &Declared)> = files
        .iter()
        .filter(|&&f| !is_past(after.path(f)))
        .flat_map(|&f| {
            let old = since.was[f].map(|b| &before.links.namings[b]);
            let gone = &gone;
            after.links.namings[f].declared.iter().filter(move |d| is_type(d) && old.is_none_or(|o| o.declared.iter().all(|x| x.name != d.name)) && !gone.iter().any(|g| is_the(g, d))).map(move |d| (f, d))
        })
        .collect();
    new.into_par_iter()
        .filter_map(|(file, d)| {
            let own = held(d);
            if own.len() < NAMES {
                return None;
            }
            let weight = |names: &BTreeMap<String, &str>| names.values().map(|n| rarity.of(n)).sum::<f32>();
            let all = weight(&own);
            let language = after.links.namings[file].language;
            let mut best: Option<(f32, usize, &Declared, Vec<&str>)> = None;
            for (f, n) in after.links.namings.iter().enumerate().filter(|x| x.1.language == language && directory(after.path(x.0)) != directory(after.path(file)) && since.was[x.0].is_some()) {
                for other in n.declared.iter().filter(|o| is_type(o)) {
                    let theirs = held(other);
                    let both: Vec<&str> = own.iter().filter(|(k, _)| theirs.contains_key(*k)).map(|x| *x.1).collect();
                    if both.len() < NAMES || both.iter().filter(|n| !rarity.is_everybodys(n)).count() < OWN {
                        continue;
                    }
                    let common: f32 = both.iter().map(|n| rarity.of(n)).sum();
                    // Of all the two say; of a long one, what the short one says counts more.
                    let share = common / (all + weight(&theirs) - common);
                    let most = 0.75 * common / all;
                    let share = if theirs.len() > 2 * own.len() { share.max(most * (own.len() as f32 / theirs.len() as f32).sqrt()) } else { share };
                    if best.as_ref().is_none_or(|b| share > b.0) {
                        best = Some((share, f, other, both));
                    }
                }
            }
            let (share, f, other, both) = best.filter(|b| b.0 >= ALIKE)?;
            Some(Finding {
                matter: Matter::Type,
                path: after.path(file).to_string(),
                line: d.line,
                says: format!("the new type `{}` is much like `{}` at {}:{}: {} of its {} names are there too ({})", d.name, other.name, after.path(f), other.line, both.len(), own.len(), listed(both.iter().copied(), 6)),
                weight: share,
            })
        })
        .collect()
}

/// A list of settings declares nothing: such files are alike by their form.
fn says_something(n: &Naming) -> bool {
    n.declared.iter().any(|d| d.kind != Kind::Value)
}

/// A file is a copy of one that is still there, where it is now. One more like
/// a file that is gone is that file written again: the second result, of which
/// there is nothing to tell that was not there before.
fn copies(before: &Version, after: &Version, since: &Since, files: &[usize], rarity: &Rarity) -> (Vec<Finding>, BTreeSet<usize>) {
    let names = |n: &Naming| -> BTreeSet<String> { n.names().map(String::from).collect() };
    let new: Vec<(usize, BTreeSet<String>)> = files.iter().filter(|&&f| since.was[f].is_none() && !is_past(after.path(f)) && says_something(&after.links.namings[f])).map(|&f| (f, names(&after.links.namings[f]))).filter(|x| x.1.len() >= ENOUGH).collect();
    if new.is_empty() {
        return (vec![], BTreeSet::new());
    }
    let old: Vec<(usize, BTreeSet<String>)> = (0..after.corpus.files.len()).into_par_iter().filter(|&f| since.was[f].is_some()).map(|f| (f, names(&after.links.namings[f]))).filter(|x| x.1.len() >= ENOUGH).collect();
    let gone: Vec<(&Naming, BTreeSet<String>)> = (0..before.corpus.files.len()).filter(|&f| after.find(since.now(before.path(f))).is_none()).map(|f| (&before.links.namings[f], names(&before.links.namings[f]))).filter(|x| x.1.len() >= ENOUGH).collect();
    let found: Vec<(Option<(usize, usize, f32)>, Option<usize>)> = new
        .par_iter()
        .map(|(f, own)| {
            let near = |n: usize| n * 2 >= own.len() && n <= own.len() * 2;
            let language = after.links.namings[*f].language;
            let best = old.iter().filter(|(o, n)| near(n.len()) && after.links.namings[*o].language == language).map(|(o, n)| (*f, *o, rarity.alike(own, n))).max_by(|a, b| a.2.total_cmp(&b.2).then(b.1.cmp(&a.1))).filter(|best| best.2 >= COPIED);
            let had = gone.iter().filter(|(g, n)| near(n.len()) && g.language == language).map(|(_, n)| rarity.alike(own, n)).fold(0.0, f32::max);
            match best {
                Some(copy) if copy.2 >= had => (Some(copy), None),
                _ => (None, (had >= COPIED).then_some(*f)),
            }
        })
        .collect();
    let pairs: Vec<(usize, usize, f32)> = found.iter().filter_map(|f| f.0).collect();
    let rewritten = found.iter().filter_map(|f| f.1).collect();
    let mut places: BTreeMap<(&str, &str), Vec<&(usize, usize, f32)>> = BTreeMap::new();
    pairs.iter().for_each(|p| places.entry((directory(after.path(p.0)), directory(after.path(p.1)))).or_default().push(p));
    let findings = places
        .into_iter()
        .map(|((here, there), found)| {
            let like = found.iter().map(|p| p.2).sum::<f32>() / found.len() as f32;
            let one = found[0];
            let says = match found.len() {
                1 => format!("a new file, {:.0}% the same as {}", like * 100.0, after.path(one.1)),
                n => format!("{n} new files in {} are {:.0}% the same as files in {} ({} and {})", shown(here), like * 100.0, shown(there), after.path(one.0), after.path(one.1)),
            };
            Finding { matter: Matter::Copy, path: if found.len() == 1 { after.path(one.0).to_string() } else { shown(here) }, line: 1, says, weight: like * found.len() as f32 }
        })
        .collect();
    (findings, rewritten)
}
