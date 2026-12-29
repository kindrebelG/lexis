//! Two parts that do the same job: often an old way and the new one that was
//! meant to replace it. They name the same things, know nothing of each other,
//! and something else uses both. Code can only suggest this, so it is asked.

use crate::{is_aside, Vocabulary};
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A part with fewer lines is no system of its own.
const LINES: u32 = 400;
/// Names both must define.
const SHARED: usize = 4;
/// A name more usual than this does not count among them.
const USUAL: f32 = 0.6;
/// Share of the names of the one with fewer, by what each says.
const ALIKE: f32 = 0.10;
/// The same where nothing uses both, so that only the names speak.
const ALIKE_ALONE: f32 = 0.35;
/// A name that more directories outside the two define belongs to a family that is meant to
/// look alike: every router has its own `CreateOptions`.
const FAMILY: usize = 2;
/// Share of what either has to do with others that is with the other one.
const STRANGERS: f32 = 0.03;
/// All of these when the directories are named as versions of one thing.
const SHARED_NAMED: usize = 2;
const ALIKE_NAMED: f32 = 0.05;
const STRANGERS_NAMED: f32 = 0.25;

pub struct Twins {
    /// Directories; the one with more lines first.
    pub of: [String; 2],
    pub lines: [u32; 2],
    /// What both define, the most telling first.
    pub shared: Vec<(Place, Place)>,
    /// Files outside both that use both.
    pub users: Vec<u32>,
    /// How much of the one with fewer names the other names too, 0 to 1.
    pub alike: f32,
    /// The directories are named as two versions of one thing.
    pub named: bool,
}

#[derive(Default)]
struct Part {
    lines: u32,
    /// Lines by language.
    spoken: BTreeMap<&'static str, u32>,
    names: BTreeMap<String, Place>,
    /// Uses across its border.
    across: u32,
    users: BTreeSet<u32>,
}

/// That two parts both have a `State` says nothing, so usual names count little.
pub fn twins(model: &Model, vocabulary: &dyn Vocabulary) -> Vec<Twins> {
    let within: Vec<Vec<&str>> = model.paths.iter().map(|p| p.match_indices('/').map(|(at, _)| &p[..at]).collect()).collect();
    let mut parts: HashMap<&str, Part> = HashMap::new();
    let mut spread: HashMap<String, BTreeSet<&str>> = HashMap::new();
    for (file, unit) in model.units.iter().enumerate().filter(|(i, u)| !u.generated && !is_aside(&model.paths[*i])) {
        let names: Vec<(String, Place)> = unit.nodes.iter().enumerate()
            .filter(|(_, n)| matches!(n.kind, Kind::Type | Kind::Contract | Kind::Choice | Kind::Alias) && !n.name.is_none())
            .map(|(i, n)| (plain(unit.word(n.name)), Place::at(file, i))).collect();
        for (name, _) in &names {
            spread.entry(name.clone()).or_default().insert(within[file].last().copied().unwrap_or("."));
        }
        for dir in &within[file] {
            let part = parts.entry(dir).or_default();
            part.lines += unit.nodes[0].lines.1;
            *part.spoken.entry(speech(&model.paths[file])).or_default() += unit.nodes[0].lines.1;
            names.iter().for_each(|(n, p)| { part.names.entry(n.clone()).or_insert(*p); });
        }
    }
    let mut between: HashMap<(&str, &str), u32> = HashMap::new();
    for l in model.links.iter().filter(|l| l.from.file != l.to.file) {
        let (user, used) = (&within[l.from.file as usize], &within[l.to.file as usize]);
        // From where the two paths part, every pair of directories meets.
        let same = user.iter().zip(used.iter()).take_while(|(a, b)| a == b).count();
        for a in &user[same..] {
            parts.entry(a).or_default().across += 1;
            used[same..].iter().for_each(|b| *between.entry((a.min(b), a.max(b))).or_default() += 1);
        }
        for b in &used[same..] {
            let part = parts.entry(b).or_default();
            part.across += 1;
            part.users.insert(l.from.file);
        }
    }
    let directories = within.iter().filter_map(|w| w.last()).collect::<BTreeSet<_>>().len().max(1) as f32;
    let says = |name: &str| (directories / spread[name].len() as f32).ln().max(0.0) * (1.0 - vocabulary.usual(name));
    let told = |p: &Part| p.names.keys().map(|n| says(n)).sum::<f32>();
    let mut large: Vec<(&str, &Part, f32)> = parts.iter().filter(|(_, p)| p.lines >= LINES && p.names.len() >= SHARED_NAMED).map(|(d, p)| (*d, p, told(p))).collect();
    large.sort_by(|a, b| b.1.lines.cmp(&a.1.lines).then(a.0.cmp(b.0)));
    let mut found = vec![];
    for (i, (a, one, one_says)) in large.iter().enumerate() {
        for (b, two, two_says) in &large[i + 1..] {
            // What two languages have to agree on has to be written in both.
            if holds(a, b) || holds(b, a) || mostly(one) != mostly(two) {
                continue;
            }
            let (few, many) = if one.names.len() < two.names.len() { (one, two) } else { (two, one) };
            let mut shared: Vec<&String> = few.names.keys().filter(|n| many.names.contains_key(*n) && vocabulary.usual(n) < USUAL && spread[*n].iter().filter(|d| [a, b].iter().all(|x| *d != *x && !holds(x, d))).count() <= FAMILY).collect();
            let alike = shared.iter().map(|n| says(n)).sum::<f32>() / one_says.min(*two_says).max(1.0);
            let met = between.get(&((*a).min(b), (*a).max(b))).copied().unwrap_or(0);
            let users: Vec<u32> = one.users.intersection(&two.users).copied().filter(|f| !within[*f as usize].iter().any(|d| d == a || d == b)).collect();
            let named = plain(last(a)) == plain(last(b)) && last(a) != last(b);
            let (least, likeness, strangers) = match (named, users.is_empty()) {
                (true, _) => (SHARED_NAMED, ALIKE_NAMED, STRANGERS_NAMED),
                (_, true) => (SHARED, ALIKE_ALONE, STRANGERS),
                _ => (SHARED, ALIKE, STRANGERS),
            };
            if shared.len() < least || alike < likeness || met as f32 > strangers * one.across.min(two.across) as f32 {
                continue;
            }
            shared.sort_by(|x, y| says(y).total_cmp(&says(x)).then(x.cmp(y)));
            found.push(Twins {
                of: [a.to_string(), b.to_string()],
                lines: [one.lines, two.lines],
                shared: shared.iter().map(|n| (one.names[*n], two.names[*n])).collect(),
                users,
                alike,
                named,
            });
        }
    }
    // Of pairs that lie in one another, the one that says most stands for all.
    let weight = |t: &Twins| t.alike * (t.shared.len() as f32).sqrt() * if t.named { 2.0 } else { 1.0 };
    found.sort_by(|a, b| weight(b).total_cmp(&weight(a)).then_with(|| a.of.cmp(&b.of)));
    let mut kept: Vec<Twins> = vec![];
    for t in found {
        let near = |a: &str, b: &str| a == b || holds(a, b) || holds(b, a);
        let same = |k: &Twins| (near(&k.of[0], &t.of[0]) && near(&k.of[1], &t.of[1])) || (near(&k.of[0], &t.of[1]) && near(&k.of[1], &t.of[0]));
        if !kept.iter().any(same) {
            kept.push(t);
        }
    }
    kept
}

fn mostly(p: &Part) -> Option<&'static str> {
    p.spoken.iter().max_by_key(|(_, lines)| **lines).map(|(l, _)| *l)
}

/// What the files that can use one another have in common.
fn speech(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("rs") => "rust",
        Some("py" | "pyi") => "python",
        Some("go") => "go",
        Some("v" | "sv" | "vh" | "svh") => "verilog",
        _ => "script",
    }
}

fn holds(outer: &str, inner: &str) -> bool {
    inner.strip_prefix(outer).is_some_and(|rest| rest.starts_with('/'))
}

fn last(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// A name without what only tells versions of one thing apart.
fn plain(name: &str) -> String {
    let mut name = name.to_lowercase().replace(['_', '-'], "");
    for mark in ["legacy", "deprecated", "old", "new", "next"] {
        for cut in [name.strip_prefix(mark), name.strip_suffix(mark)].into_iter().flatten().map(String::from).collect::<Vec<_>>() {
            if cut.len() > 2 {
                name = cut;
            }
        }
    }
    let end = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let end = if end.len() < name.len() { end.strip_suffix('v').unwrap_or(end) } else { end };
    let end = end.strip_suffix('s').unwrap_or(end);
    if end.len() > 2 { end.to_string() } else { name }
}
