//! How often code really ran, from a report in LCOV, which the test tools of
//! most languages can write. Nothing is run here.

use lexis_model::{Model, Place};
use lexis_tree::Kind;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// Where tools leave it when nobody says otherwise.
const USUAL: &[&str] = &["lcov.info", "coverage/lcov.info", "coverage.lcov", "target/lcov.info"];

/// The report a repository has, if any.
pub fn usual(root: &Path) -> Option<PathBuf> {
    USUAL.iter().map(|p| root.join(p)).find(|p| p.is_file())
}

/// One file of a report.
#[derive(Default)]
struct Counted {
    /// By line: how often it ran.
    lines: BTreeMap<u32, u64>,
    /// By the line a function begins at.
    functions: BTreeMap<u32, u64>,
}

#[derive(Default)]
pub struct Runs {
    /// For every function of a file the report knows, how often it ran.
    pub functions: HashMap<Place, u64>,
    /// Files the report is about and that are as they were then.
    pub files: usize,
    /// Files changed since, of which it can no longer be told.
    pub stale: usize,
}

impl Runs {
    pub fn read(report: &Path, root: &Path, model: &Model) -> std::io::Result<Runs> {
        let written = std::fs::metadata(report)?.modified()?;
        let is_older = |path: &str| std::fs::metadata(root.join(path)).and_then(|m| m.modified()).is_ok_and(|at: SystemTime| at <= written);
        let root = std::fs::canonicalize(root)?;
        let root = root.to_string_lossy().replace('\\', "/");
        Ok(Runs::of(&String::from_utf8_lossy(&std::fs::read(report)?), &root, model, &is_older))
    }

    fn of(text: &str, root: &str, model: &Model, is_older: &dyn Fn(&str) -> bool) -> Runs {
        let mut out = Runs::default();
        for (path, counted) in parse(text) {
            let Some(file) = place(&path, root, model) else { continue };
            if !is_older(&model.paths[file]) {
                out.stale += 1;
                continue;
            }
            out.files += 1;
            for (n, node) in model.units[file].nodes.iter().enumerate().filter(|(_, n)| n.kind == Kind::Function) {
                if let Some(times) = counted.times(node.lines) {
                    *out.functions.entry(Place::at(file, n)).or_default() += times;
                }
            }
        }
        out
    }
}

impl Counted {
    /// A function begins on its first line, or a few below it when something
    /// is written on it. Without functions in the report its first line inside
    /// is taken: the one it begins on also runs when it is only defined.
    fn times(&self, (first, last): (u32, u32)) -> Option<u64> {
        let begins = self.functions.range(first..=last.min(first + 3)).next().map(|f| *f.1);
        begins.or_else(|| self.lines.range((first + 1).min(last)..=last).next().map(|l| *l.1))
    }
}

/// Two reports about one file are added up.
fn parse(text: &str) -> BTreeMap<String, Counted> {
    let mut out: BTreeMap<String, Counted> = BTreeMap::new();
    let mut path = String::new();
    // Names stand for lines within one record; one name may be there for
    // several, and one line for several names, as with generics.
    let mut named: HashMap<&str, u32> = HashMap::new();
    for line in text.lines() {
        let Some((what, rest)) = line.split_once(':') else {
            named.clear();
            continue;
        };
        match what {
            "SF" => {
                path = rest.trim().replace('\\', "/");
                out.entry(path.clone()).or_default();
            }
            "FN" => {
                // `line,name`, or `line,last line,name` in newer reports.
                let mut parts = rest.splitn(2, ',');
                let (Some(at), Some(name)) = (parts.next().and_then(|n| n.parse().ok()), parts.next()) else { continue };
                let name = name.split_once(',').filter(|(n, _)| n.parse::<u32>().is_ok()).map_or(name, |n| n.1);
                named.insert(name, at);
                out.entry(path.clone()).or_default().functions.entry(at).or_default();
            }
            "FNDA" => {
                let Some((times, name)) = rest.split_once(',') else { continue };
                if let (Ok(times), Some(at)) = (times.parse::<u64>(), named.get(name)) {
                    *out.entry(path.clone()).or_default().functions.entry(*at).or_default() += times;
                }
            }
            "DA" => {
                let mut parts = rest.split(',');
                if let (Some(at), Some(times)) = (parts.next().and_then(|n| n.parse().ok()), parts.next().and_then(|n| n.parse::<u64>().ok())) {
                    *out.entry(path.clone()).or_default().lines.entry(at).or_default() += times;
                }
            }
            _ => {}
        }
    }
    out
}

/// The file a path in the report means: below the root, or, when the report
/// was made elsewhere, the only one that ends the same.
fn place(path: &str, root: &str, model: &Model) -> Option<usize> {
    let find = |p: &str| model.paths.binary_search_by(|x| x.as_str().cmp(p)).ok();
    let near = path.strip_prefix(root).map(|p| p.trim_start_matches('/')).unwrap_or(path.trim_start_matches("./"));
    find(near).or_else(|| {
        let mut rest = near;
        while let Some((_, shorter)) = rest.split_once('/') {
            if let Some(found) = find(shorter) {
                return Some(found);
            }
            rest = shorter;
        }
        None
    })
}
