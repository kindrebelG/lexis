//! Which file a module name stands for: relative paths, `paths` in tsconfig,
//! and packages that live in the same repository.

use lexis_sitter::{join, parent, reach};
use lexis_tree::{Files, Resolver, Wanted};
use serde_json::Value;
use std::collections::HashMap;

const ENDINGS: &[&str] = &["", ".ts", ".tsx", ".d.ts", ".js", ".jsx", ".mts", ".cts", ".mjs", ".cjs", "/index.ts", "/index.tsx", "/index.js", "/index.jsx", "/index.d.ts"];

/// What an import may name that is no code.
const ASSETS: &[&str] = &[
    "avif", "bmp", "conf", "css", "csv", "frag", "gif", "glsl", "gql", "graphql", "htm", "html", "ico", "ini", "jpeg", "jpg", "json", "jsonc",
    "less", "md", "mdx", "mp3", "mp4", "ogg", "otf", "pdf", "png", "proto", "ps1", "sass", "scss", "sh", "snap", "sql", "styl", "sss", "svg",
    "toml", "ttf", "txt", "vert", "wasm", "wav", "webm", "webp", "wgsl", "woff", "woff2", "xml", "yaml", "yml",
];

/// Names that stand for what a build makes up: the types of a route.
const MADE: &[&str] = &["$types", "+types"];

/// The endings a module is written with, or left without.
const CODE: &[&str] = &[".ts", ".tsx", ".js", ".jsx", ".mts", ".cts", ".mjs", ".cjs"];

pub struct Modules<'a> {
    files: &'a dyn Files,
    /// Package name to its directory and the entry it declares.
    packages: HashMap<String, (String, Option<String>)>,
    /// Per tsconfig directory, deepest first: (pattern, targets from the root).
    aliases: Vec<(String, Vec<(String, Vec<String>)>)>,
}

impl<'a> Modules<'a> {
    pub fn new(files: &'a dyn Files) -> Self {
        let json = |path: &String| serde_json::from_str::<Value>(&relaxed(&files.read(path)?)).ok();
        let mut packages = HashMap::new();
        for path in files.named("package.json") {
            let Some(v) = json(&path) else { continue };
            let Some(name) = v["name"].as_str() else { continue };
            let entry = ["source", "types", "module", "main"].iter().find_map(|k| v[*k].as_str()).map(str::to_string);
            packages.entry(name.to_string()).or_insert((parent(&path).to_string(), entry));
        }
        // A package may go by another name where it is used:
        // `"shop": "workspace:@acme/shop-app@*"`, `"shop": "file:../app"`.
        for path in files.named("package.json") {
            let Some(v) = json(&path) else { continue };
            for (name, what) in ["dependencies", "devDependencies"].iter().filter_map(|k| v[*k].as_object()).flatten() {
                let Some(what) = what.as_str() else { continue };
                let meant = match what.split_once(':') {
                    Some(("workspace" | "npm", other)) => other.rfind('@').filter(|at| *at > 0).and_then(|at| packages.get(&other[..at]).cloned()),
                    Some(("file" | "link", at)) => {
                        let dir = join(parent(&path), at);
                        packages.values().find(|p| p.0 == dir).cloned()
                    }
                    _ => None,
                };
                if let Some(meant) = meant {
                    packages.entry(name.clone()).or_insert(meant);
                }
            }
        }
        let read = |path: &String| -> Vec<(String, Vec<String>)> {
            let Some(v) = json(path) else { return vec![] };
            let options = &v["compilerOptions"];
            let base = join(parent(path), options["baseUrl"].as_str().unwrap_or("."));
            let mut known: Vec<(String, Vec<String>)> = options["paths"].as_object().into_iter().flatten().map(|(pattern, to)| {
                let to = to.as_array().into_iter().flatten().filter_map(|t| t.as_str()).map(|t| join(&base, t)).collect();
                (pattern.clone(), to)
            }).collect();
            // The most telling pattern first.
            known.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
            if options["baseUrl"].is_string() {
                known.push(("*".into(), vec![join(&base, "*")]));
            }
            known
        };
        let mut aliases: Vec<(String, Vec<(String, Vec<String>)>)> = ["tsconfig.json", "tsconfig.base.json", "jsconfig.json", "tsconfig.app.json"].iter()
            .flat_map(|f| files.named(f)).map(|path| (parent(&path).to_string(), read(&path))).filter(|(_, known)| !known.is_empty()).collect();
        // Some keep only `tsconfig.oss.json` and its like, or put the paths
        // into one that the others extend. Whichever way fits a file is taken.
        for package in files.named("package.json") {
            let dir = parent(&package).to_string();
            if aliases.iter().any(|(d, _)| *d == dir) {
                continue;
            }
            let mut kinds: Vec<String> = files.inside(&dir).into_iter().filter(|p| p.rsplit('/').next().is_some_and(|n| n.starts_with("tsconfig.") && n.ends_with(".json"))).collect();
            kinds.sort();
            let mut known: Vec<(String, Vec<String>)> = vec![];
            for (pattern, to) in kinds.iter().flat_map(read) {
                match known.iter_mut().find(|k| k.0 == pattern) {
                    Some(k) => k.1.extend(to),
                    None => known.push((pattern, to)),
                }
            }
            known.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
            if !known.is_empty() {
                aliases.push((dir, known));
            }
        }
        // `#types/*` under `imports` of a package holds inside that package.
        for path in files.named("package.json") {
            let Some(v) = json(&path) else { continue };
            let dir = parent(&path).to_string();
            let mut own: Vec<(String, Vec<String>)> = v["imports"].as_object().into_iter().flatten().map(|(pattern, to)| {
                let ways: Vec<&str> = match to {
                    Value::Object(ways) => ways.values().filter_map(Value::as_str).collect(),
                    one => one.as_str().into_iter().collect(),
                };
                (pattern.clone(), ways.into_iter().filter(|w| w.starts_with('.')).map(|w| join(&dir, w)).collect())
            }).collect();
            own.sort_by_key(|(p, _)| std::cmp::Reverse(p.len()));
            if own.is_empty() {
                continue;
            }
            match aliases.iter_mut().find(|(d, _)| *d == dir) {
                Some((_, known)) => known.splice(0..0, own).for_each(drop),
                None => aliases.push((dir, own)),
            }
        }
        aliases.sort_by_key(|(dir, _)| std::cmp::Reverse(dir.len()));
        Modules { files, packages, aliases }
    }

    fn file(&self, path: &str) -> Option<String> {
        let found = |stem: &str| ENDINGS.iter().map(|e| format!("{stem}{e}")).find(|p| self.files.has(p));
        // `./x.js` is how a compiled import of `./x.ts` is written.
        found(path).or_else(|| found([".js", ".jsx", ".mjs", ".cjs"].iter().find_map(|e| path.strip_suffix(e))?))
    }

    fn package(&self, module: &str) -> Option<String> {
        let cut = module.match_indices('/').nth(usize::from(module.starts_with('@'))).map_or(module.len(), |(i, _)| i);
        let (dir, entry) = self.packages.get(&module[..cut])?;
        let rest = module[cut..].trim_start_matches('/');
        if rest.is_empty() {
            let declared = entry.as_ref().and_then(|e| self.file(&join(dir, e)));
            return declared.or_else(|| ["src/index", "index", "src/main", "lib/index", "src"].iter().find_map(|e| self.file(&join(dir, e))));
        }
        self.file(&join(dir, rest)).or_else(|| self.file(&join(dir, &format!("src/{rest}"))))
    }
}

impl Resolver for Modules<'_> {
    fn wanted(&self, module: &str, from: &str) -> Option<Wanted> {
        // `./icon.svg?raw` asks for the file in a certain way.
        let module = module.split(['?', '#']).next().unwrap_or(module);
        let relative = matches!(module, "." | "..") || module.starts_with("./") || module.starts_with("../");
        let ending = module.rsplit('/').next().and_then(|last| last.rsplit_once('.')).map(|(_, e)| e.to_ascii_lowercase());
        if !relative || ending.is_some_and(|e| ASSETS.contains(&e.as_str())) || module.split('/').any(|s| MADE.contains(&s)) {
            return None;
        }
        let written = reach(parent(from), module);
        let stem = CODE.iter().find_map(|e| written.strip_suffix(e)).unwrap_or(&written);
        let index = |e: &str| if stem.is_empty() { e.trim_start_matches('/').to_string() } else { format!("{stem}{e}") };
        let source: Vec<String> = [".ts", ".tsx", "/index.ts"].iter().map(|e| index(e)).collect();
        let mut other: Vec<String> = ENDINGS.iter().skip(1).map(|e| index(e)).collect();
        other.extend([".json", ".node", ".vue", ".svelte", ".astro", "/index.vue", "/index.svelte", "/index.json", "/package.json"].iter().map(|e| index(e)));
        other.push(written.clone());
        Some(Wanted { source, other })
    }

    fn files(&self, module: &str, from: &str) -> Vec<String> {
        if module.starts_with('.') {
            return self.file(&join(parent(from), module)).into_iter().collect();
        }
        for (dir, known) in &self.aliases {
            if !(dir.is_empty() || from.strip_prefix(dir.as_str()).is_some_and(|r| r.starts_with('/'))) {
                continue;
            }
            for (pattern, targets) in known {
                let Some(star) = matched(pattern, module) else { continue };
                if let Some(f) = targets.iter().find_map(|t| self.file(&t.replacen('*', star, 1))) {
                    return vec![f];
                }
            }
        }
        if let Some(f) = self.package(module) {
            return vec![f];
        }
        // Code that is built from elsewhere goes by the names used there, as
        // long as only one place in the repository gives this one a meaning.
        let mut far: Vec<String> = self.aliases.iter().flat_map(|(_, known)| known).filter(|(pattern, _)| pattern != "*")
            .filter_map(|(pattern, to)| matched(pattern, module).and_then(|star| to.iter().find_map(|t| self.file(&t.replacen('*', star, 1))))).collect();
        far.sort();
        far.dedup();
        if far.len() == 1 { far } else { vec![] }
    }
}

/// What `*` stands for when the pattern fits.
fn matched<'m>(pattern: &str, module: &'m str) -> Option<&'m str> {
    match pattern.split_once('*') {
        None => (pattern == module).then_some(""),
        Some((before, after)) => module.strip_prefix(before)?.strip_suffix(after),
    }
}

/// JSON as people write it in configuration: with comments and stray commas.
fn relaxed(text: &str) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(text.len());
    let bytes = text.as_bytes();
    let (mut i, mut quoted) = (0, false);
    while i < bytes.len() {
        let b = bytes[i];
        if quoted {
            out.push(b);
            if b == b'\\' && i + 1 < bytes.len() {
                i += 1;
                out.push(bytes[i]);
            } else if b == b'"' {
                quoted = false;
            }
        } else if bytes[i..].starts_with(b"//") {
            while i < bytes.len() && bytes[i] != b'\n' { i += 1 }
            continue;
        } else if bytes[i..].starts_with(b"/*") {
            i += 2;
            while i < bytes.len() && !bytes[i..].starts_with(b"*/") { i += 1 }
            i += 2;
            continue;
        } else {
            if matches!(b, b'}' | b']') {
                while out.last().is_some_and(u8::is_ascii_whitespace) { out.pop(); }
                if out.last() == Some(&b',') { out.pop(); }
            }
            quoted = b == b'"';
            out.push(b);
        }
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}
