//! Which file a name means. Verilog has one space of names for modules,
//! interfaces and packages, whatever file they are in.

use crate::{names, ENDINGS};
use lexis_sitter::{join, parent};
use lexis_tree::{Files, Resolver};
use std::collections::HashMap;

pub struct Units<'a> {
    files: &'a dyn Files,
    declared: std::sync::OnceLock<HashMap<String, Vec<String>>>,
}

impl<'a> Units<'a> {
    pub fn new(files: &'a dyn Files) -> Self {
        Units { files, declared: Default::default() }
    }

    fn declared(&self) -> &HashMap<String, Vec<String>> {
        self.declared.get_or_init(|| {
            let mut out: HashMap<String, Vec<String>> = HashMap::new();
            let mut paths: Vec<String> = ENDINGS.iter().flat_map(|e| self.files.ending(&format!(".{e}"))).collect();
            paths.sort();
            for path in paths {
                for name in self.files.read(&path).map(|s| names::declared(&s)).unwrap_or_default() {
                    let at = out.entry(name).or_default();
                    if at.last() != Some(&path) {
                        at.push(path.clone());
                    }
                }
            }
            out
        })
    }
}

/// The one that shares the longest way with `from`. A tool would be told which
/// by its list of files, which is not here: of several equally near, none.
fn nearest(found: &[String], from: &str) -> Vec<String> {
    let dir = parent(from);
    let near = |p: &String| {
        let other = parent(p);
        let shared = dir.split('/').zip(other.split('/')).take_while(|(a, b)| a == b).count();
        (other == dir, shared)
    };
    let Some(best) = found.iter().map(near).max() else { return vec![] };
    let mut all = found.iter().filter(|p| near(p) == best);
    match (all.next(), all.next()) {
        (Some(one), None) => vec![one.clone()],
        _ => vec![],
    }
}

impl Resolver for Units<'_> {
    fn files(&self, module: &str, from: &str) -> Vec<String> {
        // No name of a module has these: it is the file of an `include`.
        if module.contains(['.', '/']) {
            let beside = join(parent(from), module);
            if self.files.has(&beside) {
                return vec![beside];
            }
            // Or in a directory the tool would be told to search.
            let file = module.rsplit('/').next().unwrap_or(module);
            let found: Vec<String> = self.files.named(file).into_iter().filter(|p| p == module || p.ends_with(&format!("/{module}"))).collect();
            return nearest(&found, from);
        }
        self.declared().get(module).map(|at| nearest(at, from)).unwrap_or_default()
    }
}
