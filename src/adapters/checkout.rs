//! A directory on disk as the language plugins need it: every file by name,
//! so that they can find configuration and what an import means.

use super::sources::admission::SourcePolicy;
use lexis_tree::Files;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

pub(super) const LARGEST: u64 = 1_000_000;

/// Every file by its path, its name and its directory.
pub(super) struct Shelf {
    all: HashSet<String>,
    named: HashMap<String, Vec<String>>,
    inside: HashMap<String, Vec<String>>,
}

impl Shelf {
    pub(super) fn of(paths: Vec<String>) -> Self {
        let (mut named, mut inside) = (HashMap::<String, Vec<String>>::new(), HashMap::<String, Vec<String>>::new());
        for p in &paths {
            let (dir, name) = p.rsplit_once('/').unwrap_or(("", p));
            named.entry(name.into()).or_default().push(p.clone());
            inside.entry(dir.into()).or_default().push(p.clone());
        }
        Shelf { all: paths.into_iter().collect(), named, inside }
    }

    pub(super) fn has(&self, path: &str) -> bool {
        self.all.contains(path)
    }

    pub(super) fn rest(&self) -> Vec<String> {
        let mut out: Vec<String> = self.all.iter().filter(|p| is_rest(p)).cloned().collect();
        out.sort();
        out
    }

    pub(super) fn named(&self, file: &str) -> Vec<String> {
        self.named.get(file).cloned().unwrap_or_default()
    }

    pub(super) fn inside(&self, dir: &str) -> Vec<String> {
        self.inside.get(dir).cloned().unwrap_or_default()
    }

    pub(super) fn ending(&self, end: &str) -> Vec<String> {
        self.all.iter().filter(|p| p.ends_with(end)).cloned().collect()
    }
}

/// What people write besides code and still mean: queries, settings, documents.
const REST: &[&str] = &["sql", "prisma", "graphql", "gql", "proto", "json", "jsonc", "toml", "yaml", "yml", "ini", "conf", "md", "mdx", "sh", "html"];

/// Is it that, and nothing a tool wrote?
pub fn is_rest(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path).to_lowercase();
    let written_by_tool = name.contains("lock") || name.contains("changelog") || name.contains(".min.") || name.contains("snapshot");
    !written_by_tool && name.rsplit_once('.').is_some_and(|(_, end)| REST.contains(&end))
}

/// Paths are written with `/` wherever lexis runs; elsewhere a `\` is part of a name.
fn slashed(path: &str) -> String {
    if cfg!(windows) { path.replace('\\', "/") } else { path.into() }
}

pub struct Checkout {
    root: PathBuf,
    shelf: Shelf,
}

impl Checkout {
    /// Also gives the paths to read, sorted.
    pub fn open(root: &Path, include_tests: bool) -> (Checkout, Vec<String>) {
        let policy = SourcePolicy { include_tests };
        let entries = ignore::WalkBuilder::new(root).follow_links(false)
            .filter_entry(move |e| e.depth() == 0 || !e.file_type().is_some_and(|t| t.is_dir()) || policy.admits_dir(&e.file_name().to_string_lossy()))
            .build().flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file()));
        let mut paths: Vec<String> = entries.filter(|e| e.metadata().is_ok_and(|m| m.len() <= LARGEST))
            .filter_map(|e| Some(e.path().strip_prefix(root).ok()?.to_str().map(slashed)?)).collect();
        paths.sort();
        let sources = paths.iter().filter(|p| policy.admits_file(p.rsplit('/').next().unwrap_or(p))).cloned().collect();
        (Checkout { root: root.into(), shelf: Shelf::of(paths) }, sources)
    }

    /// Queries, settings and documents, sorted.
    pub fn rest(&self) -> Vec<String> {
        self.shelf.rest()
    }
}

impl Files for Checkout {
    fn has(&self, path: &str) -> bool {
        self.shelf.has(path)
    }

    fn read(&self, path: &str) -> Option<String> {
        std::fs::read_to_string(self.root.join(path)).ok()
    }

    fn named(&self, file: &str) -> Vec<String> {
        self.shelf.named(file)
    }

    fn inside(&self, dir: &str) -> Vec<String> {
        self.shelf.inside(dir)
    }

    fn ending(&self, end: &str) -> Vec<String> {
        self.shelf.ending(end)
    }
}
