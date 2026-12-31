//! Which way a repository leans: its parts from the rim, where nothing else
//! uses them, to the middle, which everything rests on; what goes against that
//! direction; and how much of the code can do without the world outside.

use crate::chosen::{chosen, Chosen};
use crate::Vocabulary;
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use std::collections::{BTreeMap, BTreeSet};

pub struct Part {
    /// Its path.
    pub name: String,
    /// What to call it.
    pub label: String,
    pub files: Vec<u32>,
    pub lines: u32,
    /// The circle it is in, by number: parts that all use each other, directly
    /// or through others.
    pub circle: Option<u32>,
    /// How many of its files are in a circle of files, here or with others.
    pub circled: usize,
    /// Small files taken together only because they are small.
    loose: bool,
    /// Steps in from the rim: one more than whatever uses it.
    pub step: u32,
    /// What of the outside it deals with itself: files, networks, databases.
    pub outside: BTreeSet<String>,
}

pub struct Inner {
    /// The folder they lie in, and their names.
    pub within: String,
    pub folders: Vec<String>,
}

pub struct Use {
    pub from: usize,
    pub to: usize,
    pub count: u32,
    /// It points back in the order that leaves the fewest doing so: where there
    /// is a circle, the weaker way around it.
    pub against: bool,
    /// One of the two lies in the other: a directory and what is inside it may
    /// well use each other.
    pub within: bool,
    /// One mention, as an example.
    pub at: Place,
    pub of: Place,
}

/// Of two parts that use each other, the way that is cheaper to cut: the one
/// that rests on fewer imports, and then on fewer files.
pub struct Cut {
    pub from: usize,
    pub to: usize,
    pub imports: usize,
    /// Pairs of files where no import brings in what is used.
    pub bare: usize,
    /// Both of these, of the other way.
    pub back: usize,
    /// Nothing but types is taken this way.
    pub types: bool,
    /// The first mention, what it means, and the line that brings that in.
    pub at: Place,
    pub of: Place,
    pub line: u32,
}

/// What one part takes from another rests on.
#[derive(Default)]
struct Rests {
    /// (file, import), and the pairs of files these account for.
    imports: BTreeSet<(u32, usize)>,
    covered: BTreeSet<(u32, u32)>,
    /// Pairs of files with a mention no import brings in.
    bare: BTreeSet<(u32, u32)>,
    files: BTreeSet<u32>,
    values: bool,
    /// A mention to show, and the line: that of its import if there is one.
    first: Option<(Place, Place, u32)>,
    shown: bool,
}

impl Rests {
    fn bare(&self) -> usize {
        self.bare.difference(&self.covered).count()
    }

    fn count(&self) -> usize {
        self.imports.len() + self.bare()
    }
}

pub struct Rings {
    pub parts: Vec<Part>,
    /// What each file deals with itself of the outside.
    pub outside: Vec<BTreeSet<String>>,
    /// In order of from and to.
    pub uses: Vec<Use>,
    pub lines: u32,
    /// The circles of files, each with its files, the largest first. This does
    /// not depend on how files are taken together into parts.
    pub circles: Vec<Vec<u32>>,
    /// Circles of folders that lie side by side in what is shown as one part,
    /// where no count between parts can see them.
    pub inner: Vec<Inner>,
    /// Lines in files that neither deal with the outside nor use one that does.
    pub free: u32,
}

impl Rings {
    pub fn of(model: &Model, vocabulary: &dyn Vocabulary) -> Rings {
        let outside = outsides(model, vocabulary);
        let lines: Vec<u32> = model.units.iter().map(|u| u.nodes[0].lines.1).collect();
        let files: Vec<(usize, usize)> = model.links.iter().map(|l| (l.from.file as usize, l.to.file as usize)).collect();
        let circles = rounds(model.units.len(), &files);
        let mut in_circle = vec![None; model.units.len()];
        for (number, circle) in circles.iter().enumerate() {
            circle.iter().for_each(|f| in_circle[*f as usize] = Some(number));
        }
        let mut of = vec![0; model.units.len()];
        let mut parts: Vec<Part> = chosen(&model.paths, &lines).into_iter().enumerate().map(|(at, Chosen { path, label, files, loose })| {
            files.iter().for_each(|f| of[*f as usize] = at);
            let all = || files.iter().map(|f| *f as usize);
            Part { name: path, label, lines: all().map(|f| lines[f]).sum(), step: 0, circle: None, loose, circled: all().filter(|f| in_circle[*f].is_some()).count(), outside: all().flat_map(|f| outside[f].iter().cloned()).collect(), files }
        }).collect();
        let mut between: BTreeMap<(usize, usize), (u32, Place, Place)> = BTreeMap::new();
        let mut tight: BTreeSet<(usize, usize)> = BTreeSet::new();
        for l in &model.links {
            let pair = (of[l.from.file as usize], of[l.to.file as usize]);
            if pair.0 != pair.1 {
                between.entry(pair).or_insert((0, l.from, l.to)).0 += 1;
                let round = in_circle[l.from.file as usize];
                if round.is_some() && round == in_circle[l.to.file as usize] {
                    tight.insert(pair);
                }
            }
        }
        let mut uses: Vec<Use> = between.into_iter().map(|((from, to), (count, at, of))| {
            let inside = |a: usize, b: usize| parts[a].name.strip_prefix(&parts[b].name).is_some_and(|rest| rest.starts_with('/'));
            Use { from, to, count, against: false, within: inside(from, to) || inside(to, from), at, of }
        }).collect();
        turn(parts.len(), &mut uses);
        // Files that only share a part because they are small make no circle
        // unless one of files is behind it.
        let counts = |u: &Use| !u.within && (tight.contains(&(u.from, u.to)) || !(parts[u.from].loose || parts[u.to].loose));
        let apart: Vec<(usize, usize)> = uses.iter().filter(|u| counts(u)).map(|u| (u.from, u.to)).collect();
        for (number, circle) in rounds(parts.len(), &apart).into_iter().enumerate() {
            circle.into_iter().for_each(|p| parts[p as usize].circle = Some(number as u32));
        }
        steps(&mut parts, &uses);
        let tied = tied(model, &outside);
        Rings {
            inner: parts.iter().filter(|p| !p.loose).flat_map(|p| inner(model, p)).collect(),
            circles,
            lines: lines.iter().sum(),
            free: (0..model.units.len()).filter(|f| !tied[*f]).map(|f| lines[f]).sum(),
            parts,
            uses,
            outside,
        }
    }

    pub fn circular(&self, u: &Use) -> bool {
        !u.within && self.parts[u.from].circle.is_some() && self.parts[u.from].circle == self.parts[u.to].circle
    }

    /// For every two parts in a circle that use each other, the cheaper cut;
    /// those with the most uses between them first.
    pub fn cuts(&self, model: &Model) -> Vec<Cut> {
        let mut of = vec![0; model.units.len()];
        self.parts.iter().enumerate().for_each(|(at, p)| p.files.iter().for_each(|f| of[*f as usize] = at));
        let sides: BTreeMap<(usize, usize), u32> = self.uses.iter().filter(|u| !u.within).map(|u| ((u.from, u.to), u.count)).collect();
        let mut pairs: Vec<(u32, usize, usize)> = self.uses.iter().filter(|u| u.against && self.circular(u))
            .filter_map(|u| Some((u.count + sides.get(&(u.to, u.from))?, u.from, u.to))).collect();
        pairs.sort_by_key(|p| (std::cmp::Reverse(p.0), p.1, p.2));
        let mut rests: BTreeMap<(usize, usize), Rests> = pairs.iter().flat_map(|(_, a, b)| [(*a, *b), (*b, *a)]).map(|side| (side, Rests::default())).collect();
        for l in &model.links {
            let Some(r) = rests.get_mut(&(of[l.from.file as usize], of[l.to.file as usize])) else { continue };
            let files = (l.from.file, l.to.file);
            let import = brought(model, l.from);
            let line = match import {
                Some((import, line)) => {
                    r.imports.insert((l.from.file, import));
                    r.covered.insert(files);
                    line
                }
                None => {
                    r.bare.insert(files);
                    model.line(l.from)
                }
            };
            r.files.insert(l.from.file);
            r.values |= !names_a_type(model, l.from, l.to);
            if r.first.is_none() || import.is_some() && !r.shown {
                (r.first, r.shown) = (Some((l.from, l.to, line)), import.is_some());
            }
        }
        pairs.into_iter().filter_map(|(_, a, b)| {
            let cost = |from, to| rests.get(&(from, to)).map(|r| (r.count(), r.files.len(), sides[&(from, to)]));
            // The way against the rest, unless the other costs less.
            let (from, to) = if cost(b, a) < cost(a, b) { (b, a) } else { (a, b) };
            let r = &rests[&(from, to)];
            let (at, of, line) = r.first?;
            Some(Cut { from, to, imports: r.imports.len(), bare: r.bare(), back: rests[&(to, from)].count(), types: !r.values, at, of, line })
        }).collect()
    }

    /// Uses between parts that are in no circle or go its main way, and those
    /// that close one.
    pub fn ways(&self) -> (u32, u32) {
        let closes = |u: &&Use| u.against && self.circular(u);
        let sum = |closing: bool| self.uses.iter().filter(|u| closes(u) == closing).map(|u| u.count).sum();
        (sum(false), sum(true))
    }
}

/// The folders side by side anywhere below a part that use each other.
fn inner(model: &Model, part: &Part) -> Vec<Inner> {
    let held: BTreeSet<u32> = part.files.iter().copied().collect();
    let mut between: BTreeMap<&str, BTreeSet<(&str, &str)>> = BTreeMap::new();
    for l in model.links.iter().filter(|l| held.contains(&l.from.file) && held.contains(&l.to.file)) {
        let (a, b) = (model.paths[l.from.file as usize].as_str(), model.paths[l.to.file as usize].as_str());
        // Where the two paths part, both must still go through a folder.
        let shared = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
        let at = a[..a.floor_char_boundary(shared)].rfind('/').map_or(0, |i| i + 1);
        if let (Some((x, _)), Some((y, _))) = (a[at..].split_once('/'), b[at..].split_once('/')) {
            between.entry(a[..at].trim_end_matches('/')).or_default().insert((x, y));
        }
    }
    between.into_iter().flat_map(|(within, pairs)| {
        let names: Vec<&str> = pairs.iter().flat_map(|(x, y)| [*x, *y]).collect::<BTreeSet<_>>().into_iter().collect();
        let place = |name: &str| names.binary_search(&name).unwrap_or_default();
        let pairs: Vec<(usize, usize)> = pairs.iter().map(|(x, y)| (place(x), place(y))).collect();
        rounds(names.len(), &pairs).into_iter().map(|c| Inner { within: within.into(), folders: c.iter().map(|f| names[*f as usize].into()).collect() }).collect::<Vec<_>>()
    }).collect()
}

/// The import that brings in what a mention starts with, and its line.
fn brought(model: &Model, at: Place) -> Option<(usize, u32)> {
    let unit = &model.units[at.file as usize];
    let node = &unit.nodes[at.node as usize];
    let head = if node.via.is_none() { unit.word(node.name) } else { unit.word(node.via) };
    // `a.b.c` may be reached through what was imported as `a.b`.
    let starts = |here: &str| !here.is_empty() && head.strip_prefix(here).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'));
    let has = |i: &lexis_tree::Import| !i.module.is_none() && i.names.iter().any(|n| starts(unit.word(n.here)));
    unit.imports.iter().enumerate().find(|(_, i)| has(i)).map(|(at, i)| (at, i.line))
}

/// Is only a type taken: one that is named, or a member of one that is read?
fn names_a_type(model: &Model, from: Place, to: Place) -> bool {
    let shape = |p: Place| matches!(model.kind(p), Kind::Contract | Kind::Alias | Kind::Type | Kind::Choice);
    let declared = model.around(to).skip(1).take_while(|a| a.node != 0).any(|a| matches!(model.kind(a), Kind::Contract | Kind::Alias));
    match model.kind(from) {
        Kind::TypeUse => shape(to) || declared,
        Kind::Parent => model.kind(to) == Kind::Contract,
        _ => model.kind(to) == Kind::Field || declared,
    }
}

/// Everything that can reach itself through others, as groups that can all
/// reach each other, the largest first.
fn rounds(count: usize, uses: &[(usize, usize)]) -> Vec<Vec<u32>> {
    let mut to = vec![BTreeSet::new(); count];
    uses.iter().filter(|(a, b)| a != b).for_each(|(a, b)| { to[*a].insert(*b); });
    let to: Vec<Vec<usize>> = to.into_iter().map(|t| t.into_iter().collect()).collect();
    // Tarjan's way, with a stack of its own: a repository can be deep.
    const NEW: usize = usize::MAX;
    let (mut met, mut low, mut open) = (vec![NEW; count], vec![0; count], vec![false; count]);
    let (mut held, mut found, mut time) = (vec![], vec![], 0);
    for start in 0..count {
        let mut path = if met[start] == NEW { vec![(start, 0)] } else { vec![] };
        while let Some((at, next)) = path.last_mut() {
            let at = *at;
            if met[at] == NEW {
                (met[at], low[at], open[at]) = (time, time, true);
                time += 1;
                held.push(at);
            }
            if let Some(&n) = to[at].get(*next) {
                *next += 1;
                if met[n] == NEW { path.push((n, 0)) } else if open[n] { low[at] = low[at].min(met[n]) }
                continue;
            }
            path.pop();
            if let Some((above, _)) = path.last() {
                low[*above] = low[*above].min(low[at]);
            }
            if low[at] == met[at] {
                let from = held.iter().rposition(|h| *h == at).unwrap_or(0);
                let mut group: Vec<u32> = held.split_off(from).into_iter().map(|h| { open[h] = false; h as u32 }).collect();
                if group.len() > 1 {
                    group.sort();
                    found.push(group);
                }
            }
        }
    }
    found.sort_by_key(|g| (std::cmp::Reverse(g.len()), g[0]));
    found
}

/// Mark the uses that go against the rest: within every circle, parts are put
/// in the order that leaves the fewest uses pointing back.
fn turn(parts: usize, all: &mut [Use]) {
    let mut uses: Vec<&mut Use> = all.iter_mut().filter(|u| !u.within).collect();
    let uses = &mut uses[..];
    let circle = circles(parts, uses);
    for c in 0..parts {
        let mut left: BTreeSet<usize> = (0..parts).filter(|p| circle[*p] == c).collect();
        if left.len() < 2 {
            continue;
        }
        let (mut place, mut front, mut back) = (vec![0; parts], 0, parts);
        while !left.is_empty() {
            let sum = |p: usize, out: bool| -> i64 {
                uses.iter().filter(|u| if out { u.from == p && left.contains(&u.to) } else { u.to == p && left.contains(&u.from) }).map(|u| u.count as i64).sum()
            };
            // Whoever uses none of the rest goes to the end, whoever none uses
            // to the front, and else the one that uses most for what it is used.
            let (p, last) = left.iter().find(|p| sum(**p, true) == 0).map(|p| (*p, true))
                .or_else(|| left.iter().find(|p| sum(**p, false) == 0).map(|p| (*p, false)))
                .unwrap_or_else(|| (left.iter().copied().max_by_key(|p| (sum(*p, true) - sum(*p, false), std::cmp::Reverse(*p))).unwrap_or(0), false));
            left.remove(&p);
            if last { back -= 1; place[p] = back } else { place[p] = front; front += 1 }
        }
        settle(&mut place, uses.iter().filter(|u| circle[u.from] == c && circle[u.to] == c).map(|u| (u.from, u.to, u.count as i64)).collect());
        uses.iter_mut().filter(|u| circle[u.from] == c && circle[u.to] == c).for_each(|u| u.against = place[u.from] > place[u.to]);
    }
}

/// Move one part at a time to where the fewest uses point back, until no move
/// helps: the first order is close, but not always the best.
fn settle(place: &mut [usize], uses: Vec<(usize, usize, i64)>) {
    let met: BTreeSet<usize> = uses.iter().flat_map(|u| [u.0, u.1]).collect();
    let mut order: Vec<usize> = met.into_iter().collect();
    order.sort_by_key(|p| place[*p]);
    let mut net: BTreeMap<(usize, usize), i64> = BTreeMap::new();
    for (from, to, n) in uses {
        *net.entry((from, to)).or_default() += n;
        *net.entry((to, from)).or_default() -= n;
    }
    let net = |a: usize, b: usize| net.get(&(a, b)).copied().unwrap_or(0);
    loop {
        let mut best = (0, 0, 0);
        for at in 0..order.len() {
            // What is won by going past each neighbour in turn, either way.
            let mut won = 0;
            for to in at + 1..order.len() {
                won += net(order[to], order[at]);
                if won > best.0 { best = (won, at, to); }
            }
            won = 0;
            for to in (0..at).rev() {
                won += net(order[at], order[to]);
                if won > best.0 { best = (won, at, to); }
            }
        }
        if best.0 == 0 {
            break;
        }
        let part = order.remove(best.1);
        order.insert(best.2, part);
    }
    order.iter().enumerate().for_each(|(at, p)| place[*p] = at);
}

/// For each part the first one of the circle it is in: those that can reach
/// each other.
fn circles(parts: usize, uses: &[&mut Use]) -> Vec<usize> {
    let mut to = vec![vec![]; parts];
    uses.iter().for_each(|u| to[u.from].push(u.to));
    let reach: Vec<Vec<bool>> = (0..parts).map(|p| {
        let (mut seen, mut next) = (vec![false; parts], vec![p]);
        while let Some(at) = next.pop() {
            for n in &to[at] {
                if !std::mem::replace(&mut seen[*n], true) {
                    next.push(*n);
                }
            }
        }
        seen
    }).collect();
    (0..parts).map(|p| (0..p).find(|q| reach[p][*q] && reach[*q][p]).unwrap_or(p)).collect()
}

fn steps(parts: &mut [Part], uses: &[Use]) {
    // A directory and what is inside it count only where they close no circle,
    // the stronger way first.
    let mut uses: Vec<&Use> = uses.iter().filter(|u| !u.against).collect();
    uses.sort_by_key(|u| (u.within, std::cmp::Reverse(u.count)));
    let mut kept: Vec<&Use> = vec![];
    for u in uses {
        if !u.within || !leads(&kept, u.to, u.from) {
            kept.push(u);
        }
    }
    // Without what goes against it there are no circles, so this ends.
    for _ in 0..parts.len() {
        let mut moved = false;
        for u in &kept {
            if parts[u.to].step <= parts[u.from].step {
                parts[u.to].step = parts[u.from].step + 1;
                moved = true;
            }
        }
        if !moved {
            break;
        }
    }
}

fn leads(uses: &[&Use], from: usize, to: usize) -> bool {
    let (mut seen, mut next) = (BTreeSet::from([from]), vec![from]);
    while let Some(at) = next.pop() {
        if at == to {
            return true;
        }
        next.extend(uses.iter().filter(|u| u.from == at).map(|u| u.to).filter(|n| seen.insert(*n)));
    }
    false
}

/// What each file deals with itself of the outside.
pub(crate) fn outsides(model: &Model, vocabulary: &dyn Vocabulary) -> Vec<BTreeSet<String>> {
    model.units.iter().zip(&model.outside).map(|(unit, own)| {
        let mut found = own.clone();
        found.extend(unit.imports.iter().filter_map(|i| vocabulary.outside(unit.word(i.module))));
        found
    }).collect()
}

/// Files that deal with the outside, or use one that does. To name a contract
/// is not to use what fulfils it: that is what makes the difference.
pub(crate) fn tied(model: &Model, outside: &[BTreeSet<String>]) -> Vec<bool> {
    let mut users: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); model.units.len()];
    for l in model.links.iter().filter(|l| l.from.file != l.to.file) {
        let shape = |p: Place| matches!(model.kind(p), Kind::Contract | Kind::Alias | Kind::Type | Kind::Choice | Kind::Field | Kind::Variant);
        let within = |p: Place| shape(p) || model.around(p).take_while(|a| a.node != 0).any(|a| model.kind(a) == Kind::Contract);
        // To make one of a type that has code of its own is to run that.
        let unit = &model.units[l.to.file as usize];
        let runs = || model.kind(l.from) == Kind::Make && unit.children(l.to.node).any(|c| unit.nodes[c as usize].kind == Kind::Function);
        if !within(l.to) || runs() {
            users[l.to.file as usize].insert(l.from.file);
        }
    }
    let mut tied: Vec<bool> = outside.iter().map(|o| !o.is_empty()).collect();
    let mut next: Vec<u32> = (0..tied.len() as u32).filter(|f| tied[*f as usize]).collect();
    while let Some(file) = next.pop() {
        for by in &users[file as usize] {
            if !std::mem::replace(&mut tied[*by as usize], true) {
                next.push(*by);
            }
        }
    }
    tied
}

#[cfg(test)]
mod tests {
    use super::{rounds, settle};

    #[test]
    fn a_part_moves_to_where_the_fewest_uses_point_back() {
        // 1 uses 2 far more than 2 uses 1, though 2 was put first.
        let uses = vec![(0, 1, 9), (0, 2, 9), (1, 2, 59), (2, 1, 6), (2, 0, 1)];
        let mut place = [0, 2, 1];
        settle(&mut place, uses);
        assert_eq!(place, [0, 1, 2]);
    }

    #[test]
    fn what_can_reach_itself_through_others_is_a_circle() {
        let uses = [(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 3), (5, 0), (6, 6)];
        assert_eq!(rounds(7, &uses), [vec![0, 1, 2], vec![3, 4]]);
    }
}
