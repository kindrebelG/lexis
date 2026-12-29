//! Where files really are, held against the contexts found without looking.
//! Directories may follow anything (layers, teams, history); that is a
//! finding about the layout, not a fault in it.

use crate::core::grading::partition::alike;
use std::collections::BTreeMap;

pub struct Directory {
    pub path: String,
    /// Files directly in it.
    pub files: Vec<usize>,
    /// How many of them each context has, most first.
    pub contexts: Vec<(usize, usize)>,
}

impl Directory {
    /// The context most of the placed files belong to, with its share.
    pub fn leader(&self) -> Option<(usize, f32)> {
        self.contexts.first().map(|c| (c.0, c.1 as f32 / self.placed() as f32))
    }

    pub fn count(&self, context: usize) -> usize {
        self.contexts.iter().find(|c| c.0 == context).map_or(0, |c| c.1)
    }

    /// Files that belong to any context.
    pub fn placed(&self) -> usize {
        self.contexts.iter().map(|c| c.1).sum()
    }

    /// Is `other` this directory or inside it?
    pub fn holds(&self, other: &str) -> bool {
        self.path.is_empty() || other == self.path || other.strip_prefix(&self.path).is_some_and(|r| r.starts_with('/'))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Follows {
    /// Directories and contexts are mostly the same partition.
    Contexts,
    Partly,
    /// Directories cut across contexts, as technical layers do.
    SomethingElse,
    /// Everything is in one directory, or there are no contexts.
    Unknown,
}

pub struct Layout {
    pub directories: Vec<Directory>,
    /// The directory of each file.
    pub home: Vec<usize>,
    /// Adjusted Rand index of directories and contexts.
    pub agreement: Option<f64>,
    pub follows: Follows,
}

pub fn compare(paths: &[String], context: &[Option<usize>]) -> Layout {
    let mut files: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (i, p) in paths.iter().enumerate() {
        files.entry(directory(p)).or_default().push(i);
    }
    let mut home = vec![0; paths.len()];
    let directories: Vec<Directory> = files
        .into_iter()
        .enumerate()
        .map(|(d, (path, files))| {
            let mut tally: BTreeMap<usize, usize> = BTreeMap::new();
            for &f in &files {
                home[f] = d;
                if let Some(k) = context[f] {
                    *tally.entry(k).or_insert(0) += 1;
                }
            }
            let mut contexts: Vec<(usize, usize)> = tally.into_iter().collect();
            contexts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            Directory { path: path.to_string(), files, contexts }
        })
        .collect();
    let agreement = alike(&home.iter().map(|h| Some(*h)).collect::<Vec<_>>(), context);
    let follows = match agreement {
        Some(a) if directories.len() > 1 => match a {
            0.6.. => Follows::Contexts,
            0.2.. => Follows::Partly,
            _ => Follows::SomethingElse,
        },
        _ => Follows::Unknown,
    };
    Layout { directories, home, agreement, follows }
}

pub fn directory(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |x| x.0)
}

/// The deepest directory that holds all of these.
pub fn common(paths: &[&str]) -> String {
    let mut shared: Vec<&str> = paths.first().map_or(vec![], |p| p.split('/').collect());
    for p in paths {
        let same = shared.iter().zip(p.split('/')).take_while(|(a, b)| *a == b).count();
        shared.truncate(same);
    }
    shared.join("/")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths(p: &[&str]) -> Vec<String> {
        p.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn layers_are_not_contexts() {
        let by_context = paths(&["a/x", "a/y", "a/z", "b/x", "b/y", "b/z"]);
        let by_layer = paths(&["x/a", "y/a", "z/a", "x/b", "y/b", "z/b"]);
        let context = [0, 0, 0, 1, 1, 1].map(Some);
        assert_eq!(compare(&by_context, &context).follows, Follows::Contexts);
        assert_eq!(compare(&by_layer, &context).follows, Follows::SomethingElse);
        assert_eq!(compare(&paths(&["a", "b", "c", "d", "e", "f"]), &context).follows, Follows::Unknown);
    }

    #[test]
    fn common_directory() {
        assert_eq!(common(&["src/a/x", "src/a/y"]), "src/a");
        assert_eq!(common(&["src/ab", "src/a"]), "src");
        let d = Directory { path: "src/a".into(), files: vec![], contexts: vec![] };
        assert!(d.holds("src/a/x") && d.holds("src/a") && !d.holds("src/ab"));
    }
}
