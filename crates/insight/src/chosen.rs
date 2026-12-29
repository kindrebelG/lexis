//! The parts a repository is shown as: few enough to name, and each one that
//! somebody who works on it would name. Every view and every count uses these.

use std::collections::{BTreeMap, BTreeSet};

/// Folders are opened, the largest first, until there are about this many parts.
const MANY: usize = 24;
/// Or this many, to open one that holds a good part of all the code: closed, it
/// would hide more than the others show.
const MANY_FOR_LARGE: usize = 40;
/// With fewer than this, there is nothing to look at yet.
const FEW: usize = 8;
/// A repository may be flat; what is smaller than the rest is then one part.
const MOST: usize = 48;

pub struct Chosen {
    /// A folder or a file; a folder that was opened stands for its own files.
    pub path: String,
    pub label: String,
    pub files: Vec<u32>,
    /// Small files taken together only because they are small.
    pub loose: bool,
}

#[derive(Default)]
struct Folder {
    folders: BTreeSet<String>,
    files: Vec<u32>,
    lines: u32,
}

struct Part {
    path: String,
    files: Vec<u32>,
    lines: u32,
    /// Can be opened.
    folder: bool,
}

struct Shelf<'a> {
    paths: &'a [String],
    lines: &'a [u32],
    folders: BTreeMap<String, Folder>,
}

fn around(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(d, _)| d)
}

/// Shares of a hundred, so that nothing depends on how fractions are rounded.
fn over(part: u32, whole: u32, share: u64) -> bool {
    part as u64 * 100 > whole as u64 * share
}

pub fn chosen(paths: &[String], lines: &[u32]) -> Vec<Chosen> {
    let mut shelf = Shelf { paths, lines, folders: BTreeMap::from([(String::new(), Folder::default())]) };
    for (file, path) in paths.iter().enumerate() {
        shelf.folders.entry(around(path).into()).or_default().files.push(file as u32);
        let mut at = around(path);
        shelf.folders.entry(at.into()).or_default().lines += lines[file];
        while !at.is_empty() {
            let up = around(at);
            let f = shelf.folders.entry(up.into()).or_default();
            f.folders.insert(at.into());
            f.lines += lines[file];
            at = up;
        }
    }
    let whole = shelf.folders[""].lines;
    let mut parts = shelf.inside("", 0, whole);
    let mut shut = BTreeSet::new();
    loop {
        let next = parts.iter().enumerate().filter(|(_, p)| p.folder && !shut.contains(&p.path))
            .filter(|(_, p)| parts.len() < FEW || (over(p.lines, whole, 20) && shelf.divided(&p.path, whole)))
            .max_by_key(|(i, p)| (p.lines, std::cmp::Reverse(*i))).map(|(i, _)| i);
        let Some(next) = next else { break };
        let into = shelf.inside(&parts[next].path, parts.len() - 1, whole);
        let room = if over(parts[next].lines, whole, 30) { MANY_FOR_LARGE } else { MANY };
        if into.len() < 2 || parts.len() - 1 + into.len() > room {
            shut.insert(parts[next].path.clone());
        } else {
            parts.splice(next..=next, into);
        }
    }
    if parts.len() > MOST {
        parts.sort_by_key(|p| std::cmp::Reverse(p.lines));
        let small = parts.split_off(MOST - 1);
        let own = parts.iter_mut().find(|p| p.path == ".");
        let files = small.into_iter().flat_map(|p| p.files);
        match own {
            Some(own) => own.files.extend(files),
            None => parts.push(Part { path: ".".into(), files: files.collect(), lines: 0, folder: false }),
        }
    }
    parts.sort_by(|a, b| a.path.cmp(&b.path));
    let labels = labels(&parts, paths);
    parts.into_iter().zip(labels).map(|(p, label)| Chosen { loose: !p.folder && p.files.len() > 1, path: p.path, label, files: p.files }).collect()
}

impl Shelf<'_> {
    fn below(&self, path: &str, files: &mut Vec<u32>) {
        let f = &self.folders[path];
        files.extend(&f.files);
        f.folders.iter().for_each(|c| self.below(c, files));
    }

    /// Past folders that only wrap another one, with the files met on the way.
    fn through<'p>(&'p self, mut path: &'p str) -> (&'p str, Vec<u32>) {
        let mut met = vec![];
        loop {
            let f = &self.folders[path];
            let loose: u32 = f.files.iter().map(|i| self.lines[*i as usize]).sum();
            match f.folders.first() {
                Some(only) if f.folders.len() == 1 && !over(loose, f.lines, 12) => {
                    met.extend(&f.files);
                    path = only;
                }
                _ => return (path, met),
            }
        }
    }

    /// Whether it holds several folders worth a look, itself or further in.
    fn divided(&self, path: &str, whole: u32) -> bool {
        let f = &self.folders[path];
        let mut large = f.folders.iter().filter(|c| over(self.folders[*c].lines, whole, 3));
        match (large.next(), large.next()) {
            (Some(_), Some(_)) => true,
            (Some(one), None) => over(self.folders[one].lines, f.lines, 85) && self.divided(one, whole),
            _ => false,
        }
    }

    fn inside(&self, path: &str, others: usize, whole: u32) -> Vec<Part> {
        let (at, mut loose) = self.through(path);
        let f = &self.folders[at];
        let mut out: Vec<Part> = f.folders.iter().map(|c| {
            let mut files = vec![];
            self.below(c, &mut files);
            Part { path: c.clone(), files, lines: self.folders[c].lines, folder: true }
        }).collect();
        loose.extend(&f.files);
        let alone = |i: &u32| Part { path: self.paths[*i as usize].clone(), files: vec![*i], lines: self.lines[*i as usize], folder: false };
        let (large, rest): (Vec<u32>, Vec<u32>) = loose.into_iter().partition(|i| over(self.lines[*i as usize], whole, 4));
        out.extend(large.iter().map(alone));
        // Few keep their names: taken together, the file everybody uses and
        // the one that starts it all would look like a circle.
        if rest.len() <= 4 || others + out.len() + rest.len() < MANY {
            out.extend(rest.iter().map(alone));
        } else {
            let lines = rest.iter().map(|i| self.lines[*i as usize]).sum();
            out.push(Part { path: if at.is_empty() { ".".into() } else { at.into() }, files: rest, lines, folder: false });
        }
        out
    }
}

/// Short names, longer only where two would be the same.
fn labels(parts: &[Part], paths: &[String]) -> Vec<String> {
    let dull = |s: &str| matches!(s, "src" | "lib" | "source");
    let step = |path: &str| -> String {
        let mut at = path;
        while dull(at.rsplit('/').next().unwrap_or(at)) && at.contains('/') {
            at = around(at);
        }
        at.rsplit('/').next().unwrap_or(at).to_string()
    };
    let file = |p: &Part| p.files.len() == 1 && paths[p.files[0] as usize] == p.path;
    let mut out: Vec<String> = parts.iter().map(|p| {
        if p.path == "." {
            return "other files".into();
        }
        if !file(p) {
            return step(&p.path);
        }
        let name = step(&p.path);
        let stem = name.rsplit_once('.').map_or(name.as_str(), |(s, _)| s).to_string();
        // A file that only speaks for its folder goes by the folder's name.
        if matches!(stem.as_str(), "mod" | "index" | "__init__") && p.path.contains('/') { step(around(&p.path)) } else { stem }
    }).collect();
    let same = |out: &[String], i: usize| out.iter().filter(|o| **o == out[i]).count() > 1;
    let twice: Vec<usize> = (0..out.len()).filter(|i| same(&out, *i)).collect();
    for i in twice {
        let above = step(around(&parts[i].path));
        if !above.is_empty() && above != out[i] {
            out[i] = format!("{above}/{}", out[i]);
        }
    }
    let twice: Vec<usize> = (0..out.len()).filter(|i| same(&out, *i)).collect();
    for i in twice {
        out[i] = parts[i].path.clone();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(files: &[(&str, u32)]) -> Vec<String> {
        let paths: Vec<String> = files.iter().map(|f| f.0.to_string()).collect();
        let lines: Vec<u32> = files.iter().map(|f| f.1).collect();
        let all = chosen(&paths, &lines);
        let mut held: Vec<u32> = all.iter().flat_map(|c| c.files.clone()).collect();
        held.sort();
        assert_eq!(held, (0..files.len() as u32).collect::<Vec<_>>(), "every file is in one part");
        all.into_iter().map(|c| c.label).collect()
    }

    #[test]
    fn a_small_repository_is_its_files() {
        assert_eq!(labels(&[("src/shop/order.py", 90), ("src/shop/price.py", 80), ("src/shop/__init__.py", 3)]), ["shop", "order", "price"]);
    }

    #[test]
    fn a_workspace_is_its_crates_and_not_their_src() {
        let files: Vec<(String, u32)> = ["cli", "core", "tree", "model", "page", "words", "links", "notes", "plug"].iter()
            .flat_map(|c| (0..9).map(move |i| (format!("crates/{c}/src/f{i}.rs"), 50))).collect();
        let files: Vec<(&str, u32)> = files.iter().map(|(p, n)| (p.as_str(), *n)).collect();
        assert_eq!(labels(&files), ["cli", "core", "links", "model", "notes", "page", "plug", "tree", "words"]);
    }

    #[test]
    fn many_loose_files_are_one_part_and_large_ones_stay() {
        let mut files: Vec<(String, u32)> = (0..40).map(|i| (format!("f{i:02}.go"), 5)).collect();
        files.push(("engine.go".into(), 900));
        files.push(("store/a.go".into(), 300));
        files.push(("store/b.go".into(), 300));
        let files: Vec<(&str, u32)> = files.iter().map(|(p, n)| (p.as_str(), *n)).collect();
        assert_eq!(labels(&files), ["other files", "engine", "a", "b"]);
    }
}
