//! Which file a Rust module is.

use lexis_sitter::{join, parent};
use lexis_tree::{Files, Resolver};
use std::collections::HashMap;

pub struct Modules<'a> {
    files: &'a dyn Files,
    /// Crate name, as used in code, to its directory and its library's file.
    crates: HashMap<String, (String, Option<String>)>,
    /// Where a manifest says that a program starts, and the manifest's directory.
    programs: Vec<(String, String)>,
}

impl<'a> Modules<'a> {
    pub fn new(files: &'a dyn Files) -> Self {
        let (mut crates, mut programs) = (HashMap::new(), vec![]);
        for path in files.named("Cargo.toml") {
            let text = files.read(&path).unwrap_or_default();
            // The first `name` after `[package]`, and the library's own if it has one.
            let named = |section: &str| setting(&text[text.find(section)? + section.len()..], "name").map(|n| n.replace('-', "_"));
            let library = text.find("[lib]").and_then(|at| setting(&text[at + 5..], "path")).map(|p| join(parent(&path), p));
            programs.extend(text.match_indices("[[bin]]").filter_map(|(at, _)| setting(&text[at + 7..], "path")).map(|p| (parent(&path).to_string(), join(parent(&path), p))));
            for name in [named("[package]"), named("[lib]")].into_iter().flatten() {
                crates.entry(name).or_insert((parent(&path).to_string(), library.clone()));
            }
        }
        Modules { files, crates, programs }
    }

    /// The directory of the crate a file belongs to.
    fn home(&self, from: &str) -> String {
        let mut dir = parent(from);
        while !dir.is_empty() && !self.files.has(&join(dir, "Cargo.toml")) {
            dir = parent(dir);
        }
        dir.to_string()
    }

    fn root(&self, home: &str) -> Option<String> {
        ["src/lib.rs", "src/main.rs"].iter().map(|f| join(home, f)).find(|p| self.files.has(p))
    }

    /// The file `crate` means in this one. Every test, example, benchmark and
    /// extra binary is a crate of its own.
    fn own_root(&self, from: &str) -> Option<String> {
        let home = self.home(from);
        let within = from.strip_prefix(&home).map_or(from, |p| p.trim_start_matches('/'));
        for apart in ["tests/", "examples/", "benches/", "src/bin/"] {
            let Some(rest) = within.strip_prefix(apart) else { continue };
            return match rest.split_once('/') {
                Some((name, _)) => Some(join(&home, &format!("{apart}{name}/main.rs"))).filter(|p| self.files.has(p)),
                None => Some(from.to_string()),
            };
        }
        if within == "src/main.rs" {
            return Some(from.to_string());
        }
        // `path = "crates/core/main.rs"`: what lies beside it is of that program.
        let program = self.programs.iter().filter(|(dir, start)| *dir == home && !parent(start).is_empty() && !join(&home, "src/main.rs").starts_with(parent(start)))
            .find(|(_, start)| from.strip_prefix(parent(start)).is_some_and(|rest| rest.starts_with('/')));
        if let Some((_, start)) = program {
            return Some(start.clone()).filter(|p| self.files.has(p));
        }
        let named = self.crates.values().find(|(dir, library)| *dir == home && library.is_some());
        named.and_then(|(_, library)| library.clone()).filter(|p| self.files.has(p)).or_else(|| self.root(&home))
    }

    /// Where the modules declared in a file lie.
    fn below(&self, file: &str) -> String {
        if self.own_root(file).as_deref() == Some(file) { parent(file).to_string() } else { inside(file) }
    }

    /// The files along a module path, as far as they go, and the steps left.
    fn walk<'m>(&self, module: &'m str, from: &str) -> (Option<String>, Vec<&'m str>) {
        let mut steps = module.split("::").filter(|s| !s.is_empty()).peekable();
        let first = steps.peek().copied().unwrap_or("self");
        let (dir, mut file) = match first {
            "crate" => {
                steps.next();
                let root = self.own_root(from);
                (root.as_deref().map_or("", parent).to_string(), root)
            }
            "self" => {
                steps.next_if_eq(&"self");
                (self.below(from), Some(from.to_string()))
            }
            "super" => {
                steps.next();
                let mut dir = parent(&self.below(from)).to_string();
                while steps.next_if_eq(&"super").is_some() {
                    dir = parent(&dir).to_string();
                }
                let file = self.module(&dir).or_else(|| ["lib.rs", "main.rs"].iter().map(|f| join(&dir, f)).find(|p| self.files.has(p)));
                (dir, file)
            }
            // A module beside us, another crate of the repository, or
            // something declared in this very file.
            name => match self.crates.get(name).filter(|_| self.module(&join(&self.below(from), name)).is_none()) {
                Some((home, library)) => {
                    steps.next();
                    let root = library.clone().filter(|p| self.files.has(p)).or_else(|| self.root(home));
                    (root.as_deref().map_or("", parent).to_string(), root)
                }
                None => (self.below(from), Some(from.to_string())),
            },
        };
        let rest: Vec<&str> = steps.collect();
        let mut taken = 0;
        // A step without a file may still have files below it: an inline module.
        let mut at = dir;
        for (i, step) in rest.iter().enumerate() {
            at = join(&at, step);
            if let Some(found) = self.module(&at) {
                (file, taken) = (Some(found), i + 1);
            }
        }
        (file, rest[taken..].to_vec())
    }

    fn module(&self, dir: &str) -> Option<String> {
        [format!("{dir}.rs"), format!("{dir}/mod.rs")].into_iter().find(|p| self.files.has(p))
    }
}

/// Where the modules inside a file lie.
fn inside(file: &str) -> String {
    let (dir, name) = file.rsplit_once('/').unwrap_or(("", file));
    match name {
        "mod.rs" | "lib.rs" | "main.rs" => dir.to_string(),
        name => join(dir, name.trim_end_matches(".rs")),
    }
}

/// What a key of a manifest says, in the section `text` starts in.
fn setting<'t>(text: &'t str, key: &str) -> Option<&'t str> {
    let section = &text[..text.find("\n[").unwrap_or(text.len())];
    section.lines().find_map(|l| l.trim().strip_prefix(key)?.trim_start().strip_prefix('=')).map(|v| v.trim().trim_matches('"'))
}

impl Resolver for Modules<'_> {
    fn files(&self, module: &str, from: &str) -> Vec<String> {
        match self.walk(module, from) {
            (file, rest) if rest.is_empty() => file.into_iter().collect(),
            _ => vec![],
        }
    }

    fn nearest(&self, module: &str, from: &str) -> Option<(Vec<String>, Vec<String>)> {
        let (file, rest) = self.walk(module, from);
        Some((vec![file?], rest.into_iter().map(str::to_string).collect()))
    }

    fn sees(&self, from: &str, of: &str) -> bool {
        from.strip_prefix(&self.below(of)).is_some_and(|rest| rest.starts_with('/'))
    }

    fn inner(&self, module: &str, name: &str, from: &str) -> Vec<String> {
        self.files(&format!("{module}::{name}"), from)
    }
}
