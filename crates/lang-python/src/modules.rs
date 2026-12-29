//! Which file a Python module is.

use lexis_sitter::{join, parent};
use lexis_tree::{Files, Resolver};

pub struct Modules<'a> {
    pub files: &'a dyn Files,
}

impl Modules<'_> {
    fn file(&self, stem: &str) -> Option<String> {
        [format!("{stem}.py"), format!("{stem}/__init__.py"), format!("{stem}.pyi")].into_iter().find(|p| self.files.has(p))
    }
}

impl Resolver for Modules<'_> {
    fn files(&self, module: &str, from: &str) -> Vec<String> {
        let dots = module.len() - module.trim_start_matches('.').len();
        let path = module[dots..].replace('.', "/");
        if dots > 0 {
            let dir = join(parent(from), &"../".repeat(dots - 1));
            return self.file(join(&dir, &path).trim_end_matches('/')).into_iter().collect();
        }
        // From the nearest directory outwards, as if each were on the path.
        let mut dir = parent(from);
        loop {
            if let Some(f) = self.file(&join(dir, &path)) {
                return if f == from { vec![] } else { vec![f] };
            }
            if dir.is_empty() { break }
            dir = parent(dir);
        }
        // Another source root of the repository, if only one fits.
        if !path.contains('/') {
            return vec![];
        }
        let last = path.rsplit('/').next().unwrap_or(&path);
        let mut found = self.files.named(&format!("{last}.py"));
        found.retain(|p| p.ends_with(&format!("/{path}.py")));
        if found.is_empty() {
            found = self.files.named("__init__.py");
            found.retain(|p| p.ends_with(&format!("/{path}/__init__.py")));
        }
        if found.len() == 1 { found } else { vec![] }
    }

    fn inner(&self, module: &str, name: &str, from: &str) -> Vec<String> {
        let dot = if module.ends_with('.') { "" } else { "." };
        self.files(&format!("{module}{dot}{name}"), from)
    }
}
