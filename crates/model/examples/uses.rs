//! Every link of a repository, to compare with a compiler's:
//! `path line name path line name`, parted by tabs.
use lexis_model::Model;
use lexis_tree::{Files, Language};
use std::collections::{HashMap, HashSet};
use std::io::Write;

struct Disk { root: String, all: HashSet<String>, named: HashMap<String, Vec<String>>, dirs: HashMap<String, Vec<String>> }
impl Files for Disk {
    fn has(&self, p: &str) -> bool { self.all.contains(p) }
    fn read(&self, p: &str) -> Option<String> { std::fs::read_to_string(format!("{}/{p}", self.root)).ok() }
    fn named(&self, f: &str) -> Vec<String> { self.named.get(f).cloned().unwrap_or_default() }
    fn inside(&self, d: &str) -> Vec<String> { self.dirs.get(d).cloned().unwrap_or_default() }
}

fn main() {
    let root = std::env::args().nth(1).unwrap().trim_end_matches('/').to_string();
    let quiet = std::env::args().nth(2).is_some();
    let t = std::time::Instant::now();
    let mut paths: Vec<String> = ignore::Walk::new(&root).flatten().filter(|e| e.file_type().is_some_and(|t| t.is_file()))
        .filter(|e| e.metadata().is_ok_and(|m| m.len() < 1_000_000))
        .filter_map(|e| e.path().strip_prefix(&root).ok()?.to_str().map(str::to_string)).collect();
    paths.sort();
    let mut named: HashMap<String, Vec<String>> = HashMap::new();
    for p in &paths { named.entry(p.rsplit('/').next().unwrap().into()).or_default().push(p.clone()); }
    let mut dirs: HashMap<String, Vec<String>> = HashMap::new();
    for p in &paths { dirs.entry(p.rsplit_once('/').map_or("", |(d, _)| d).into()).or_default().push(p.clone()); }
    let disk = Disk { dirs, root, all: paths.iter().cloned().collect(), named };
    let found = t.elapsed();
    let languages: Vec<&dyn Language> = vec![&lexis_lang_typescript::TypeScript, &lexis_lang_python::Python, &lexis_lang_rust::Rust, &lexis_lang_go::Go];
    let m = Model::read(paths, &disk, &languages);
    eprintln!("{} files, {} nodes, {} links, {} partial; find {found:.2?}, all {:.2?}", m.paths.len(), m.units.iter().map(|u| u.nodes.len()).sum::<usize>(), m.links.len(), m.units.iter().filter(|u| u.partial).count(), t.elapsed());
    if quiet { return }
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for l in &m.links {
        let _ = writeln!(out, "{}\t{}\t{}\t{}\t{}\t{}", m.paths[l.from.file as usize], m.line(l.from), m.name(l.from), m.paths[l.to.file as usize], m.line(l.to), m.name(l.to));
    }
}
