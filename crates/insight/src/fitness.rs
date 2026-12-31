//! What must stay true of a repository as it changes, at every depth: that
//! directories beside each other use each other one way, and that those which
//! knew nothing of the world outside stay so. It is held against itself only.

use crate::rings::{outsides, tied};
use crate::{is_aside, Vocabulary};
use lexis_model::{Model, Place};
use std::collections::{BTreeMap, BTreeSet};

/// A directory with fewer files has no character to lose.
const FILES: usize = 4;

/// Somewhere in the code, by path so that it means the same in two versions.
#[derive(Clone, Debug)]
pub struct Spot {
    pub path: String,
    pub line: u32,
    /// What is used there.
    pub what: String,
}

#[derive(Default)]
pub struct Fitness {
    /// Uses between directories that lie beside each other: user, used.
    pub uses: BTreeMap<(String, String), (u32, Spot)>,
    /// Files in and below each directory, and those that deal with the outside
    /// themselves, with what they use.
    pub directories: BTreeMap<String, (usize, BTreeMap<String, BTreeSet<String>>)>,
    /// Files that depend on the outside, themselves or through what they run.
    pub tied: BTreeSet<String>,
    pub files: BTreeSet<String>,
}

pub enum Break {
    /// `user` now uses `used`, which already leads back along `way`.
    Loop { user: String, used: String, times: u32, at: Spot, way: Vec<String> },
    /// The first dealings of a directory with the outside.
    Outside { directory: String, files: usize, path: String, with: Vec<String> },
    /// Something in what is declared as core.
    Core { directory: String, path: String, with: Vec<String> },
}

impl Fitness {
    pub fn of(model: &Model, vocabulary: &dyn Vocabulary) -> Fitness {
        let outside = outsides(model, vocabulary);
        let mut f = Fitness::default();
        for l in model.links.iter().filter(|l| l.from.file != l.to.file) {
            let (user, used) = (&model.paths[l.from.file as usize], &model.paths[l.to.file as usize]);
            if let Some(pair) = beside(user, used) {
                f.uses.entry(pair).or_insert_with(|| (0, spot(model, l.from, l.to))).0 += 1;
            }
        }
        // What a file only hands on is mentioned nowhere in it, and ties it as much.
        for a in model.asked.iter().filter(|a| model.units[a.file as usize].imports[a.import as usize].passed_on) {
            let Some(at) = a.at.filter(|at| *at != a.file) else { continue };
            let (user, used) = (&model.paths[a.file as usize], &model.paths[at as usize]);
            if let Some(pair) = beside(user, used) {
                let what = if a.name == "*" { used.clone() } else { a.name.clone() };
                f.uses.entry(pair).or_insert_with(|| (0, Spot { path: user.clone(), line: a.line, what })).0 += 1;
            }
        }
        for (file, path) in model.paths.iter().enumerate() {
            f.files.insert(path.clone());
            for (at, _) in path.match_indices('/') {
                let d = f.directories.entry(path[..at].to_string()).or_default();
                d.0 += 1;
                // Screens come to draw on their page all the time; that is no news.
                let met: BTreeSet<String> = outside[file].iter().filter(|o| !o.starts_with(lexis_tree::HOST)).cloned().collect();
                if !met.is_empty() {
                    d.1.insert(path.clone(), met);
                }
            }
        }
        f.tied = tied(model, &outside).into_iter().zip(&model.paths).filter(|(t, _)| *t).map(|(_, p)| p.clone()).collect();
        f
    }

    /// The shortest way from one directory to another beside it.
    fn way(&self, from: &str, to: &str) -> Option<Vec<String>> {
        let mut before: BTreeMap<&str, &str> = BTreeMap::new();
        let mut next = std::collections::VecDeque::from([from]);
        while let Some(at) = next.pop_front() {
            if at == to {
                let mut way = vec![to.to_string()];
                let mut at = to;
                while at != from {
                    at = before[at];
                    way.push(at.to_string());
                }
                way.reverse();
                return Some(way);
            }
            for (_, used) in self.uses.range((at.to_string(), String::new())..).map(|(k, _)| k).take_while(|k| k.0 == at) {
                if used != from && !before.contains_key(used.as_str()) {
                    before.insert(used, at);
                    next.push_back(used);
                }
            }
        }
        None
    }

    /// Every loop there is now: the lesser way of each pair that uses each other.
    pub fn loops(&self) -> Vec<(&str, &str, u32, u32, &Spot)> {
        let back = |a: &str, b: &str| self.uses.get(&(b.to_string(), a.to_string())).map(|u| u.0);
        let mut out: Vec<_> = self.uses.iter().filter_map(|((a, b), (n, at))| {
            back(a, b).filter(|m| (n, a) < (m, b)).map(|m| (a.as_str(), b.as_str(), *n, m, at))
        }).collect();
        out.sort_by_key(|l| std::cmp::Reverse(l.2));
        out
    }
}

/// What the change from `was` to `is` breaks.
pub fn breaks(was: &Fitness, is: &Fitness, core: &[String]) -> Vec<Break> {
    let mut out = vec![];
    for ((user, used), (times, at)) in &is.uses {
        let is_new = !was.uses.contains_key(&(user.clone(), used.clone())) && was.directories.contains_key(user) && was.directories.contains_key(used);
        if let Some(way) = is_new.then(|| is.way(used, user)).flatten() {
            out.push(Break::Loop { user: user.clone(), used: used.clone(), times: *times, at: at.clone(), way });
        }
    }
    let mut told: Vec<&String> = vec![];
    // From the top down, so that the largest directory it is news for is named.
    for (directory, (_, dealing)) in &is.directories {
        let Some((files, before)) = was.directories.get(directory) else { continue };
        if is_aside(directory) || *files < FILES || !before.is_empty() || dealing.is_empty() || told.iter().any(|t| directory.starts_with(&format!("{t}/"))) {
            continue;
        }
        told.push(directory);
        for (path, with) in dealing.iter().take(3) {
            out.push(Break::Outside { directory: directory.clone(), files: *files, path: path.clone(), with: with.iter().cloned().collect() });
        }
    }
    for directory in core {
        let within = |p: &&String| p.starts_with(&format!("{}/", directory.trim_end_matches('/')));
        for path in is.tied.iter().filter(within).filter(|p| !was.tied.contains(*p)) {
            let with = is.directories.values().find_map(|d| d.1.get(path)).map(|w| w.iter().cloned().collect()).unwrap_or_default();
            out.push(Break::Core { directory: directory.clone(), path: path.clone(), with });
        }
    }
    out
}

/// The two directories in which two files part, if each lies in one.
fn beside(a: &str, b: &str) -> Option<(String, String)> {
    let same = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
    let from = a[..a.floor_char_boundary(same)].rfind('/').map_or(0, |i| i + 1);
    let next = |p: &str| p[from..].find('/').map(|i| p[..from + i].to_string());
    Some((next(a)?, next(b)?)).filter(|(x, y)| x != y)
}

fn spot(model: &Model, at: Place, to: Place) -> Spot {
    let what = if to.node == 0 { model.paths[to.file as usize].clone() } else { model.name(to).to_string() };
    Spot { path: model.paths[at.file as usize].clone(), line: model.line(at), what }
}

#[cfg(test)]
mod tests {
    use super::beside;

    #[test]
    fn two_files_part_in_directories_beside_each_other() {
        let two = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(beside("src/core/a/x.rs", "src/cli/y.rs"), two("src/core", "src/cli"));
        assert_eq!(beside("src/core/x.rs", "src/core2/y.rs"), two("src/core", "src/core2"));
        assert_eq!(beside("src/x.rs", "src/cli/y.rs"), None);
        assert_eq!(beside("src/x.rs", "src/y.rs"), None);
    }
}
