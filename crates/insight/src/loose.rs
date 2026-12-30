//! Loose ends: imports that led somewhere before a change and lead nowhere
//! after it. Whoever moved, renamed or took away what they name forgot them.
//! And relative imports that lead nowhere at all, with those that are new.

use lexis_model::Model;
use std::collections::{BTreeMap, BTreeSet, HashMap};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Loose {
    pub path: String,
    pub line: u32,
    /// The module as it is written there.
    pub module: String,
    /// What is asked of it; empty when the module itself is gone.
    pub names: Vec<String>,
    /// Where these are declared now, if that is clear.
    pub now: Vec<String>,
}

/// A relative import that leads nowhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lost {
    pub path: String,
    pub line: u32,
    /// The module as it is written there.
    pub module: String,
    /// What is no longer in it; empty when the module itself is not there.
    pub names: Vec<String>,
}

/// Those of `is` that did not lead nowhere before. A file that has moved, or
/// was renamed where it lies, takes what already did with it.
pub fn since(old: &Model, was: &[Lost], new: &Model, is: &[Lost]) -> Vec<Lost> {
    let (before, after): (BTreeSet<&str>, BTreeSet<&str>) = (old.paths.iter().map(String::as_str).collect(), new.paths.iter().map(String::as_str).collect());
    let known = |l: &Lost| was.iter().filter(|w| w.module == l.module).any(|w| {
        let moved = || !before.contains(l.path.as_str()) && !after.contains(w.path.as_str());
        w.path == l.path || moved() && (called(&w.path) == called(&l.path) || directory(&w.path) == directory(&l.path))
    });
    is.iter().filter(|l| !known(l)).cloned().collect()
}

/// Relative imports of a module that is still there, for names that no longer
/// are: they led somewhere before the change.
pub fn left(old: &Model, new: &Model, is_left: &dyn Fn(&str) -> bool) -> Vec<Lost> {
    let found = loose(old, new, is_left).into_iter().filter(|l| l.module.starts_with('.') && !l.names.is_empty());
    found.map(|l| Lost { path: l.path, line: l.line, module: l.module, names: l.names }).collect()
}

type Asked<'a> = (&'a str, &'a str, &'a str);

/// `is_left`: whether a file is there after the change, read or not.
pub fn loose(old: &Model, new: &Model, is_left: &dyn Fn(&str) -> bool) -> Vec<Loose> {
    let led: BTreeMap<Asked, &str> = asked(old).filter(|a| a.2.leads).filter_map(|(p, m, a)| Some(((p, m, a.name.as_str()), old.paths[a.at? as usize].as_str()))).collect();
    let there: BTreeSet<&str> = new.paths.iter().map(String::as_str).collect();
    // Files that are gone, by what they were called: one of them may be the
    // same file somewhere else.
    let mut gone: HashMap<&str, Vec<&str>> = HashMap::new();
    for p in old.paths.iter().filter(|p| !there.contains(p.as_str())) {
        gone.entry(called(p)).or_default().push(p);
    }
    let before: BTreeSet<&str> = old.paths.iter().map(String::as_str).collect();
    let mut out: BTreeMap<(&str, u32, &str), (bool, Vec<String>)> = BTreeMap::new();
    for (path, module, a) in asked(new).filter(|a| !a.2.leads) {
        // A file that is there but was not read has not been taken away.
        let was = |p: &str| led.get(&(p, module, a.name.as_str())).is_some_and(|at| there.contains(at) || !is_left(at));
        let moved = || !before.contains(path) && gone.get(called(path)).is_some_and(|g| g.iter().any(|p| was(p)));
        if was(path) || moved() {
            let at = out.entry((path, a.line, module)).or_default();
            at.0 |= a.at.is_some();
            at.1.extend(Some(a.name.clone()).filter(|n| n != "*" && !n.is_empty()));
        }
    }
    let homes = homes(new);
    out.into_iter().map(|((path, line, module), (found, names))| {
        let now: BTreeSet<&str> = names.iter().filter_map(|n| homes.get(n.as_str())).filter(|h| h.len() == 1).flatten().copied().filter(|h| *h != path).collect();
        Loose { path: path.into(), line, module: module.into(), names: if found { names } else { vec![] }, now: now.into_iter().map(String::from).collect() }
    }).collect()
}

fn asked(m: &Model) -> impl Iterator<Item = (&str, &str, &lexis_model::Asked)> {
    m.asked.iter().map(|a| (m.paths[a.file as usize].as_str(), m.units[a.file as usize].word(m.units[a.file as usize].imports[a.import as usize].module), a))
}

fn directory(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |p| p.0)
}

fn called(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// Where each name is declared, outside of anything else.
fn homes(m: &Model) -> HashMap<&str, BTreeSet<&str>> {
    let mut out: HashMap<&str, BTreeSet<&str>> = HashMap::new();
    for (unit, path) in m.units.iter().zip(&m.paths) {
        for c in unit.children(0).filter(|c| unit.nodes[*c as usize].kind.is_definition()) {
            out.entry(unit.name(c)).or_default().insert(path);
        }
    }
    out
}
