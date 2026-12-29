//! Directories as boundaries, at every depth: which way do uses go between
//! two that stand side by side, and does anything go back?

use super::{listed, shown, Claim, Crossing, Doubt, Exhibit, Kind, Lead, Scene, Trust};
use crate::core::audit::links::places::{directory, file_name, holds, shared};
use std::collections::{BTreeMap, BTreeSet};

/// A direction is settled by this many uses...
const SETTLED: usize = 5;
/// ...when at most one in this many goes back.
const ODDS: usize = 5;
/// This many uses each way are no accident.
const MUTUAL: usize = 4;
/// Fewer do not make a claim, but from this many somebody should look.
const SOME: usize = 2;
const SHAPES: usize = 2;

/// The part of `path` just below `above`, when that is a directory.
pub fn side<'a>(path: &'a str, above: &str) -> Option<&'a str> {
    let from = if above.is_empty() { 0 } else { above.len() + 1 };
    path[from..].find('/').map(|n| &path[..from + n])
}

pub type Pairs = Vec<(usize, usize)>;

/// (a, b) -> links from files in `a` to files in `b`, two directories with
/// the same parent. Every link counts once, where its ends part.
pub fn between<'a>(s: &'a Scene) -> BTreeMap<(&'a str, &'a str), Pairs> {
    let mut out: BTreeMap<(&str, &str), Pairs> = BTreeMap::new();
    for &(user, used) in s.links.uses.keys() {
        let (a, b) = (s.path(user), s.path(used));
        let above = shared(a, b);
        if let (Some(from), Some(to)) = (side(a, above), side(b, above)) {
            out.entry((from, to)).or_default().push((user, used));
        }
    }
    out
}

pub fn claims(s: &Scene) -> Vec<Claim> {
    let between = between(s);
    let hubs = hubs(&between);
    let mut out: Vec<Claim> = hubs.iter().map(|(h, around)| hub(s, h, around, &between)).collect();
    // A file that puts things together has to reach everywhere.
    let mut between = between;
    for links in between.values_mut() {
        links.retain(|l| !assembles(s, l.0));
    }
    between.retain(|_, l| !l.is_empty());
    for (&(a, b), there) in &between {
        // What a hub does with each of its neighbours is one story.
        if hubs.contains_key(a) || hubs.contains_key(b) {
            continue;
        }
        let Some(back) = between.get(&(b, a)) else { continue };
        // The weaker direction carries the claim.
        let spoken_for: Pairs = back.iter().filter(|l| s.links.sure.contains(l)).copied().collect();
        let back = if back.len() < there.len() { &spoken_for } else { back };
        if back.is_empty() {
            continue;
        }
        // A shape or two borrowed from above is no dependency to act on.
        if back.len() <= SHAPES && s.links.only_types(back) {
            continue;
        }
        if there.len() >= SETTLED && back.len() * ODDS <= there.len() {
            out.push(against_the_grain(s, a, b, there, back));
        } else if a < b && there.len().min(back.len()) >= MUTUAL && there.len() * ODDS > back.len() && !s.links.only_types(if back.len() <= there.len() { back } else { there }) {
            out.push(entangled(s, a, b, there, back));
        }
    }
    out
}

/// Every pair of directories of which one reaches back into the other, claimed
/// or not, with all the files that do. The clearest first.
pub fn crossings(s: &Scene, claims: &[Claim]) -> Vec<Crossing> {
    let between = between(s);
    let mut out = vec![];
    for (&(a, b), there) in &between {
        let Some(back) = between.get(&(b, a)) else { continue };
        let settled = there.len() >= SETTLED && back.len() * ODDS <= there.len();
        let mutual = there.len().min(back.len()) >= SOME && (back.len() < there.len() || back.len() == there.len() && a < b);
        if !settled && !mutual {
            continue;
        }
        let claim = claims.iter().find(|c| match c.kind {
            Kind::AgainstTheGrain => c.subject == shown(b) && c.says.starts_with(&format!("is used by {} (", shown(a))),
            Kind::Entangled => c.subject == format!("{} and {}", shown(a), shown(b)) || c.subject == format!("{} and {}", shown(b), shown(a)),
            _ => false,
        });
        let files: BTreeSet<usize> = back.iter().map(|l| l.0).collect();
        out.push(Crossing {
            from: shown(b),
            to: shown(a),
            back: back.len(),
            there: there.len(),
            files: files.iter().map(|&f| s.exhibit(f, shown_link(s, back, f))).collect(),
            doubt: if claim.is_some() {
                None
            } else if back.iter().all(|l| !s.links.sure.contains(l)) {
                Some(Doubt::SameName)
            } else if back.iter().all(|l| assembles(s, l.0)) {
                Some(Doubt::Assembles)
            } else if s.links.only_types(back) {
                Some(Doubt::OnlyTypes)
            } else if !settled && there.len().min(back.len()) < MUTUAL {
                Some(Doubt::Few)
            } else {
                Some(Doubt::Hub)
            },
            trust: match claim {
                Some(c) if c.is_hunch() => Trust::Likely,
                Some(_) => Trust::Sure,
                None => Trust::Unjudged,
            },
        });
    }
    let coincidence = |c: &Crossing| c.doubt == Some(Doubt::SameName);
    out.sort_by(|x, y| coincidence(x).cmp(&coincidence(y)).then((y.there * x.back).cmp(&(x.there * y.back))).then_with(|| (&x.from, &x.to).cmp(&(&y.from, &y.to))));
    out
}

/// What `file` uses over there: one an import speaks for, if there is any.
fn shown_link(s: &Scene, links: &Pairs, file: usize) -> usize {
    let mut own = links.iter().filter(|l| l.0 == file);
    own.clone().find(|l| s.links.sure.contains(l)).or_else(|| own.next()).expect("it has a link").1
}

/// Uses against a direction that a claim passes over, because they are only
/// types, or belong to a hub or to a file that puts things together. The links
/// are there; whether they matter is for somebody to see.
pub fn leads(s: &Scene, claims: &[Claim]) -> Vec<Lead> {
    let between = between(s);
    let told: BTreeSet<&str> = claims.iter().filter(|c| c.kind != Kind::Hub).flat_map(|c| &c.exhibits).filter_map(|e| e.at.as_ref()).map(|at| at.0.as_str()).collect();
    let subjects: BTreeSet<&str> = claims.iter().map(|c| c.subject.as_str()).collect();
    let mut out = vec![];
    for (&(a, b), there) in &between {
        let Some(back) = between.get(&(b, a)) else { continue };
        let settled = there.len() >= SETTLED && back.len() * ODDS <= there.len();
        let mutual = there.len().min(back.len()) >= MUTUAL && (back.len() < there.len() || back.len() == there.len() && a < b);
        if !settled && !mutual || subjects.contains(format!("{} and {}", shown(a), shown(b)).as_str()) || subjects.contains(format!("{} and {}", shown(b), shown(a)).as_str()) {
            continue;
        }
        let fresh: Pairs = back.iter().filter(|l| !told.contains(s.path(l.0))).copied().collect();
        if fresh.is_empty() {
            continue;
        }
        let sure = fresh.iter().filter(|l| s.links.sure.contains(l)).count() as f32;
        let files: BTreeSet<usize> = fresh.iter().map(|l| l.0).collect();
        out.push(Lead {
            says: format!("{} -> {}: {} against {}", shown(b), shown(a), back.len(), there.len()),
            exhibits: files.iter().take(if settled { 3 } else { 6 }).map(|&f| s.exhibit(f, fresh.iter().find(|l| l.0 == f).expect("it has a link").1)).collect(),
            more: files.len().saturating_sub(if settled { 3 } else { 6 }),
            settled,
            weight: if settled { there.len() as f32 / back.len() as f32 } else { back.len() as f32 } * if sure > 0.0 { 1.0 } else { 0.5 },
        });
    }
    out.sort_by(|x, y| y.settled.cmp(&x.settled).then(y.weight.total_cmp(&x.weight)).then_with(|| x.says.cmp(&y.says)));
    out
}

/// Directories a file takes from that only puts things together.
const ASSEMBLED: usize = 4;

/// `main`, a table of routes: it takes from many places, and next to nobody
/// takes anything from it.
pub fn assembles(s: &Scene, file: usize) -> bool {
    let own = directory(s.path(file));
    let from: BTreeSet<&str> = s.links.taken(file).map(|f| directory(s.path(f))).filter(|d| *d != own).collect();
    from.len() >= ASSEMBLED && s.links.users(file).take(2).count() < 2
}

/// Directories that use and are used by this many of those beside them...
const AROUND: usize = 4;
/// ...which are at least this share of all they deal with.
const HUB: f32 = 0.5;

/// hub -> the directories beside it that go both ways with it.
fn hubs<'a>(between: &BTreeMap<(&'a str, &'a str), Pairs>) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut around: BTreeMap<&str, (Vec<&str>, usize)> = BTreeMap::new();
    let pairs: BTreeSet<(&str, &str)> = between.keys().map(|&(a, b)| (a.min(b), a.max(b))).collect();
    for (a, b) in pairs {
        let mutual = between.contains_key(&(a, b)) && between.contains_key(&(b, a));
        for (one, other) in [(a, b), (b, a)] {
            let entry = around.entry(one).or_default();
            entry.1 += 1;
            if mutual {
                entry.0.push(other);
            }
        }
    }
    let mut left: BTreeMap<&str, Vec<&str>> = around.into_iter().filter(|(_, (m, all))| m.len() >= AROUND && m.len() as f32 >= HUB * *all as f32).map(|(h, (m, _))| (h, m)).collect();
    // Beside a bigger hub, count only what is not explained by it.
    let mut found: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    while let Some(h) = left.iter().filter(|x| x.1.len() >= AROUND).max_by_key(|x| (x.1.len(), std::cmp::Reverse(*x.0))).map(|x| *x.0) {
        found.insert(h, left.remove(h).unwrap_or_default());
        left.values_mut().for_each(|m| m.retain(|x| *x != h));
    }
    found
}

fn hub(s: &Scene, h: &str, around: &[&str], between: &BTreeMap<(&str, &str), Pairs>) -> Claim {
    // What the others take from it, by how many of them take it.
    let mut taken: BTreeMap<(&str, usize), BTreeMap<&str, (usize, usize)>> = BTreeMap::new();
    for &o in around {
        for l in &between[&(o, h)] {
            for u in &s.links.uses[l] {
                taken.entry((&u.name, l.1)).or_default().entry(o).or_insert(*l);
            }
        }
    }
    let mut taken: Vec<_> = taken.into_iter().collect();
    taken.sort_by_key(|t| (std::cmp::Reverse(t.1.len()), t.0));
    let mut exhibits = vec![];
    for ((name, file), by) in taken.iter().take(3) {
        let line = s.links.namings[*file].declared_at(name).unwrap_or(1);
        exhibits.push(Exhibit { text: format!("`{name}` is taken by {} of them", by.len()), at: Some((s.path(*file).to_string(), line)) });
    }
    let main = taken.first().map(|t| t.0 .0).unwrap_or("");
    // What they reach through it, where the text says so: `world.strings`.
    let reached = |o: &str| between[&(o, h)].iter().flat_map(|l| reached_through(s, l.0, main)).collect::<BTreeSet<&str>>();
    let mut least: Vec<(&str, BTreeSet<&str>)> = around.iter().map(|&o| (o, reached(o))).filter(|x| !x.1.is_empty()).collect();
    least.sort_by_key(|x| (x.1.len(), x.0));
    for (o, reached) in least {
        if exhibits.len() < 8 {
            exhibits.push(Exhibit { text: format!("{} reaches at least {} through `{}`", shown(o), listed(reached.iter().copied(), 5), main.to_lowercase()), at: None });
        }
    }
    let links = |a: &str, b: &str| between.get(&(a, b)).map_or(0, Vec::len);
    let (into, from): (usize, usize) = around.iter().fold((0, 0), |n, o| (n.0 + links(o, h), n.1 + links(h, o)));
    Claim {
        kind: Kind::Hub,
        subject: shown(h),
        says: format!("goes both ways with {} directories beside it: {into} links in, {from} out", around.len()),
        exhibits,
        action: match taken.first() {
            Some(t) if t.1.len() * 2 >= around.len() => format!("Let each of them name the few things it needs of `{main}`, and have {} hand them in. Start with the one that needs least.", shown(h)),
            _ => format!("Nothing in it is taken by most of them. See whether what they take and what puts them together are two things that share {}.", shown(h)),
        },
        weight: around.len() as f32,
        thin: false,
    }
}

/// Names a document reaches through a value called like this type.
fn reached_through<'a>(s: &'a Scene, file: usize, kind: &str) -> impl Iterator<Item = &'a str> {
    let kind = kind.to_lowercase();
    let is_it = move |t: &String| t.trim_start_matches(['_', '#']).to_lowercase() == kind;
    s.links.namings[file].mentions.iter().filter(move |m| m.1.through.as_ref().is_some_and(&is_it)).map(|m| m.0.as_str())
}

fn against_the_grain(s: &Scene, a: &str, b: &str, there: &Pairs, back: &Pairs) -> Claim {
    let only_types = s.links.only_types(back);
    let taken: BTreeSet<usize> = back.iter().map(|l| l.1).collect();
    // Does what is taken need the rest of its directory?
    let free: Vec<usize> = taken.iter().copied().filter(|&f| !s.links.may_take(f, |other| other != f && holds(a, s.path(other)))).collect();
    let mut exhibits: Vec<Exhibit> = back.iter().take(5).map(|l| s.exhibit(l.0, l.1)).collect();
    if back.len() > 5 {
        exhibits.push(Exhibit { text: format!("{} more", back.len() - 5), at: None });
    }
    if only_types {
        exhibits.push(Exhibit { text: "only types are taken: nothing breaks when it runs, but neither side can be read or moved alone".into(), at: None });
    }
    // A file its own directory lives by stays; what is taken of it may go.
    let at_home = |f: usize| s.links.users(f).filter(|&u| directory(s.path(u)) == directory(s.path(f))).count();
    let names = s.links.names(back);
    let action = if free.len() == taken.len() && names.len() <= FEW && free.iter().any(|&f| at_home(f) >= CUSTOM) {
        format!("Move only {} below both: the rest of {} is used where it is.", listed(names.iter().copied(), FEW), super::places(free.iter().map(|&f| s.path(f)), 3))
    } else if free.len() == taken.len() {
        let files = super::places(free.iter().map(|&f| s.path(f)), 3);
        format!("Move {files} out of {}: what is taken needs nothing else in there.", shown(a))
    } else {
        format!("Hand these to {} from outside, or move what it takes below both.", shown(b))
    };
    Claim {
        kind: Kind::AgainstTheGrain,
        subject: shown(b),
        says: format!("is used by {} ({} links), but reaches back into it in at least {}", shown(a), there.len(), count(back.len(), "place")),
        exhibits,
        action,
        // Many against one is the clearest, and cheapest to put right.
        weight: there.len() as f32 / back.len() as f32 * if only_types { 0.5 } else { 1.0 },
        thin: names.len() < 2,
    }
}

fn entangled(s: &Scene, a: &str, b: &str, there: &Pairs, back: &Pairs) -> Claim {
    let (few, many, from, to) = if back.len() <= there.len() { (back, there, b, a) } else { (there, back, a, b) };
    // The files that carry most of the weaker direction.
    let mut carriers: BTreeMap<usize, usize> = BTreeMap::new();
    few.iter().for_each(|l| *carriers.entry(l.1).or_insert(0) += 1);
    let mut carriers: Vec<(usize, usize)> = carriers.into_iter().collect();
    carriers.sort_by_key(|c| (std::cmp::Reverse(c.1), c.0));
    let mut exhibits = vec![];
    for &(used, n) in carriers.iter().take(3) {
        let first = few.iter().find(|l| l.1 == used).expect("a carrier has a link");
        let Exhibit { text, at } = s.exhibit(first.0, used);
        exhibits.push(Exhibit { text: if n > 1 { format!("{text}, as {} of {}", if n == 2 { "does 1 other file".into() } else { format!("do {} other files", n - 1) }, shown(from)) } else { text }, at });
    }
    let types = |used: usize| s.links.only_types(few.iter().filter(|l| l.1 == used));
    let top: usize = carriers.iter().take(3).map(|c| c.1).sum();
    let names = s.links.names(few);
    let action = if top == few.len() && carriers.iter().all(|c| types(c.0)) {
        let files = super::places(carriers.iter().map(|c| s.path(c.0)), 3);
        format!("Only types are taken from {files}. Declare them in {}, where they are needed, and the direction is settled.", shown(from))
    } else if let Some(m) = settling_move(s, from, to, few.len()) {
        let files = super::places(m.files.iter().map(|&f| s.path(f)), 2);
        let rest = match m.left {
            0 => format!("nothing in {} would use {} any more", shown(m.free), shown(m.other)),
            n => format!("{} from {} to {} would be left", count(n, "link"), shown(m.free), shown(m.other)),
        };
        format!("Consider {files} for {}: {rest}. Tried on the links only.", shown(m.goes))
    } else if let Some((file, left)) = below_both(s, from, to, few.len()) {
        let rest = if left == 0 { "one direction is gone".into() } else { format!("{} would go against the other direction", count(left, "link")) };
        format!("Give {} a place below both: it uses nothing of either, and without it {rest}.", s.path(file))
    } else if names.len() <= FEW {
        format!("{} takes only {} from {}. Hand those in from outside, or give them a place below both.", shown(from), listed(names.iter().copied(), FEW), shown(to))
    } else {
        "No small change settles this. Treat them as one module, or give what both need a place of its own.".into()
    };
    Claim {
        kind: Kind::Entangled,
        subject: format!("{} and {}", shown(a), shown(b)),
        says: format!("use each other: {} links from {} to {}, at least {} back", many.len(), shown(to), shown(from), few.len()),
        exhibits,
        action,
        weight: few.len() as f32,
        thin: false,
    }
}

/// A move, tried on the links, after which one direction is all but gone.
struct Move<'a> {
    files: Vec<usize>,
    goes: &'a str,
    /// Links left from `free` to `other`.
    left: usize,
    free: &'a str,
    other: &'a str,
}

/// Names that still make a small interface.
const FEW: usize = 6;
/// Longer files are what their directory is about.
const SMALL: u32 = 300;
/// A file name in this many directories is how things are done here.
const CUSTOM: usize = 3;

/// Would somebody who knows the place consider it?
fn may_move(s: &Scene, file: usize, goes: &str) -> bool {
    let path = s.path(file);
    let named_alike = (0..s.corpus.files.len()).filter(|&f| file_name(s.path(f)) == file_name(path)).count();
    // Its neighbours use the same as it does over there: it is one of them.
    let uses = |f: usize| s.links.taken(f).filter(|&other| holds(goes, s.path(other))).collect::<BTreeSet<usize>>();
    let own = uses(file);
    let beside: Vec<usize> = (0..s.corpus.files.len()).filter(|&f| f != file && directory(s.path(f)) == directory(path)).collect();
    let kin = beside.iter().filter(|&&f| !own.is_disjoint(&uses(f))).count();
    s.corpus.files[file].lines <= SMALL && named_alike < CUSTOM && (own.is_empty() || kin * 2 < beside.len())
}

/// A file that needs nothing of either side, and is behind most of one
/// direction: what is left when it is in neither.
fn below_both(s: &Scene, a: &str, b: &str, now: usize) -> Option<(usize, usize)> {
    let within = |f: usize| holds(a, s.path(f)) || holds(b, s.path(f));
    let links: Vec<(usize, usize)> = s.links.uses.keys().copied().filter(|l| within(l.0) && within(l.1)).collect();
    let used: BTreeSet<usize> = links.iter().map(|l| l.1).filter(|&f| links.iter().all(|l| l.0 != f)).collect();
    let left = |file: usize| {
        let rest = || links.iter().filter(|l| l.1 != file);
        let there = rest().filter(|l| holds(a, s.path(l.0)) && holds(b, s.path(l.1))).count();
        let back = rest().filter(|l| holds(b, s.path(l.0)) && holds(a, s.path(l.1))).count();
        there.min(back)
    };
    used.into_iter().map(|f| (f, left(f))).filter(|x| x.1 * 4 <= now).min_by_key(|x| (x.1, x.0))
}

/// More files than this are not tried in pairs.
const PAIRED: usize = 120;

fn settling_move<'a>(s: &Scene, a: &'a str, b: &'a str, now: usize) -> Option<Move<'a>> {
    let (of_a, of_b) = (s.below(a), s.below(b));
    let within = |f: usize| of_a.contains(&f) || of_b.contains(&f);
    let links: Vec<(usize, usize)> = s.links.uses.keys().copied().filter(|l| within(l.0) && within(l.1)).collect();
    // Only a file with a link across can change anything by moving.
    let in_a = |f: usize| of_a.contains(&f);
    let across: BTreeSet<usize> = links.iter().filter(|l| in_a(l.0) != in_a(l.1)).flat_map(|l| [l.0, l.1]).collect();
    // A move changes the links of what is moved, and no others.
    let mut touching: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
    links.iter().for_each(|l| [l.0, l.1].iter().for_each(|f| touching.entry(*f).or_default().push(*l)));
    let ways = |links: &mut dyn Iterator<Item = &(usize, usize)>, on_a: &dyn Fn(usize) -> bool| links.fold((0usize, 0usize), |n, l| match (on_a(l.0), on_a(l.1)) {
        (true, false) => (n.0 + 1, n.1),
        (false, true) => (n.0, n.1 + 1),
        _ => n,
    });
    let still = ways(&mut links.iter(), &in_a);
    let after = |moved: &[usize]| {
        let on_a = |f: usize| in_a(f) != moved.contains(&f);
        let own: BTreeSet<(usize, usize)> = moved.iter().flat_map(|f| &touching[f]).copied().collect();
        let (was, is) = (ways(&mut own.iter(), &in_a), ways(&mut own.iter(), &on_a));
        let (there, back) = (still.0 + is.0 - was.0, still.1 + is.1 - was.1);
        let goes = if in_a(moved[0]) { b } else { a };
        let (left, free, other) = if there <= back { (there, a, b) } else { (back, b, a) };
        Move { files: moved.to_vec(), goes, left, free, other }
    };
    let settles = |m: &Move| m.left * 4 <= now && m.files.iter().all(|&f| may_move(s, f, m.goes));
    let best = |tried: Vec<Move<'a>>| tried.into_iter().filter(settles).min_by_key(|m| (m.left, m.files.clone()));
    best(across.iter().map(|&f| after(&[f])).collect()).or_else(|| {
        let files: Vec<usize> = if across.len() <= PAIRED { across.iter().copied().collect() } else { vec![] };
        let pairs = files.iter().enumerate().flat_map(|(i, &x)| files[i + 1..].iter().map(move |&y| (x, y)));
        best(pairs.filter(|p| in_a(p.0) == in_a(p.1)).map(|p| after(&[p.0, p.1])).collect())
    })
}

pub fn count(n: usize, what: &str) -> String {
    if n == 1 { format!("1 {what}") } else { format!("{n} {what}s") }
}
