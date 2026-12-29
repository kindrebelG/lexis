//! Which files a Go package is: all those in its directory.

use lexis_sitter::{join, parent};
use lexis_tree::{Files, Resolver};

pub struct Packages<'a> {
    files: &'a dyn Files,
    /// (module path, its directory), the longest path first.
    modules: Vec<(String, String)>,
}

impl<'a> Packages<'a> {
    pub fn new(files: &'a dyn Files) -> Self {
        let mut modules: Vec<(String, String)> = files.named("go.mod").iter().filter_map(|path| {
            let text = files.read(path)?;
            let name = text.lines().find_map(|l| l.trim().strip_prefix("module "))?.trim().trim_matches('"').to_string();
            Some((name, parent(path).to_string()))
        }).collect();
        modules.sort_by_key(|(name, _)| std::cmp::Reverse(name.len()));
        Packages { files, modules }
    }
}

impl Resolver for Packages<'_> {
    fn files(&self, module: &str, _from: &str) -> Vec<String> {
        let found = self.modules.iter().find_map(|(name, dir)| {
            let rest = module.strip_prefix(name.as_str())?;
            (rest.is_empty() || rest.starts_with('/')).then(|| join(dir, rest))
        });
        let Some(dir) = found else { return vec![] };
        self.files.inside(&dir).into_iter().filter(|p| p.ends_with(".go") && !p.ends_with("_test.go")).collect()
    }

    fn beside(&self, from: &str) -> Vec<String> {
        let test = from.ends_with("_test.go");
        self.files.inside(parent(from)).into_iter().filter(|p| p.ends_with(".go") && p != from && (test || !p.ends_with("_test.go"))).collect()
    }
}
