//! `lexis model`: the repository as one model, and what it says.

use super::history;
use super::versions::Version;
use super::output::say;
use super::wiring::dictionary;
use anyhow::{Context, Result};
use lexis::adapters::checkout::Checkout;
use lexis::adapters::git;
use lexis::adapters::lexicon::builtin::{client, usual};
use lexis::adapters::presentation::explore::{self, Lenses};
use lexis::adapters::runs::{self, Runs};
use lexis::core::vocabulary::dictionary::{Dict, Layer};
use lexis::core::vocabulary::words::parts;
use lexis_insight::copies::copies;
use lexis_insight::loose::Lost;
use lexis_insight::rings::Rings;
use lexis_insight::traffic::Traffic;
use lexis_insight::twins::{twins, Twins};
use lexis_insight::{insight, Insight, Vocabulary};
use lexis_model::{Model, Place};
use lexis_tree::{Files, Language};
use lexis::ports::Past;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

pub(super) const LANGUAGES: &[&dyn Language] = &[&lexis_lang_typescript::TypeScript, &lexis_lang_rust::Rust, &lexis_lang_python::Python, &lexis_lang_go::Go,
    #[cfg(feature = "circuits")]
    &lexis_lang_verilog::Verilog,
];

/// Of parts that seem to do the same job, how many are shown.
const TWINS: usize = 3;
/// Of the circles of files, how many have their files named, and how many of
/// each are.
const CIRCLES: usize = 3;
const NAMED: usize = 6;
/// Of the ways round between parts, how many are shown.
const CUTS: usize = 5;
/// And of functions no test runs.
const UNTESTED: usize = 8;
const LATELY: i64 = 90 * 24 * 3600;

pub(super) struct Words(pub(super) Dict);

impl Vocabulary for Words {
    fn outside(&self, module: &str) -> Option<String> {
        client(module).map(String::from)
    }

    fn usual(&self, name: &str) -> f32 {
        usual(name)
    }

    fn words(&self, name: &str) -> Vec<String> {
        parts(name)
    }

    fn is_subject(&self, word: &str) -> bool {
        let mut classes = vec![];
        self.0.classify(word, &mut classes);
        word.len() > 2 && classes.iter().any(|(_, c)| self.0.layer(*c) == Layer::Domain)
    }
}

/// The files of a directory and what the syntax trees make of them. A wrong
/// path must not look like code with nothing wrong in it.
pub(super) fn opened(path: &Path, tests: bool) -> Result<(Checkout, Model)> {
    anyhow::ensure!(path.is_dir(), "{} is not a directory", path.display());
    let (files, sources) = Checkout::open(path, tests);
    let model = Model::read(sources, &files, LANGUAGES);
    let (place, given) = match path.to_str() {
        Some(".") => ("this directory".into(), ".".into()),
        _ => (path.display().to_string(), path.display().to_string()),
    };
    anyhow::ensure!(!model.paths.is_empty(), "no TypeScript, JavaScript, Rust, Python or Go in {place}. Give the path of a project; for other languages try `lexis {given}`, which goes by words");
    Ok((files, model))
}

/// Points in time on the page, and how far back changes are counted.
const POINTS: usize = 24;
const COMMITS: usize = 5000;

/// What git knows of how a repository came to be as it is.
pub(super) struct Before {
    points: Vec<history::Point>,
    pasts: BTreeMap<String, Past>,
}

impl Before {
    /// `points` is how many were asked for, if any were.
    pub(super) fn of(path: &Path, points: Option<usize>) -> Result<Before> {
        let most = points.unwrap_or(if git::is_partial(path) { 0 } else { POINTS });
        // Without git there is a page all the same, only without a past.
        let read = if most == 0 { vec![] } else {
            history::points(path, most).or_else(|e| if points.is_some() { Err(e) } else { Ok(vec![]) })?
        };
        Ok(Before { points: read, pasts: git::pasts(path, COMMITS).unwrap_or_default() })
    }
}

/// What a report says of the code, if one was named or lies where they do.
pub(super) fn ran(path: &Path, report: Option<&Path>, model: &Model) -> Result<Option<Runs>> {
    let Some(at) = report.map(Path::to_path_buf).or_else(|| runs::usual(path)) else { return Ok(None) };
    Ok(Some(Runs::read(&at, path, model).with_context(|| format!("cannot read {}", at.display()))?))
}

/// Everything the page shows.
pub(super) fn explored(path: &Path, model: &Model, found: &Insight, rings: &Rings, before: &Before, runs: Option<&Runs>) -> Value {
    let root = std::fs::canonicalize(path).unwrap_or(path.into());
    let name = root.file_name().map_or("repository".into(), |n| n.to_string_lossy().into_owned());
    let lenses = Lenses { traffic: Traffic::of(model), copies: copies(model), pasts: &before.pasts, runs: runs.map(|r| &r.functions) };
    let mut data = explore::data(&name, version(&root), model, found, rings, &lenses, history::data(&before.points, &super::fitness::declared(path)));
    if let Some(r) = runs {
        data["report"] = json!({ "files": r.files, "stale": r.stale });
    }
    data
}

pub fn model(path: &Path, tests: bool, most: usize, html: Option<&Path>, open: bool, past: Option<usize>, report: Option<&Path>) -> Result<()> {
    let (files, model) = opened(path, tests)?;
    let words = Words(dictionary(&[])?);
    let found = insight(&model, &words);
    let rings = Rings::of(&model, &words);
    if let Some(file) = html {
        let page = lexis_explorer::page(&explored(path, &model, &found, &rings, &Before::of(path, past)?, ran(path, report, &model)?.as_ref()).to_string());
        std::fs::write(file, page).with_context(|| format!("cannot write {}", file.display()))?;
        // Beside the report, not in it: that says the same wherever it is run.
        eprintln!("page written to {}", file.display());
        if open {
            super::output::browse(file.as_os_str());
        }
    }
    print!("{}", told(path, &words, &files, &model, &lost(path, &model)?, &found, &rings, most));
    print!("{}", untested(&model, ran(path, report, &model)?.as_ref()));
    Ok(())
}

/// The same for an agent, without a page.
pub fn report(path: &Path, tests: bool, most: usize) -> Result<String> {
    let (files, model) = opened(path, tests)?;
    let words = Words(dictionary(&[])?);
    let found = insight(&model, &words);
    let rings = Rings::of(&model, &words);
    Ok(told(path, &words, &files, &model, &lost(path, &model)?, &found, &rings, most) + &untested(&model, ran(path, None, &model)?.as_ref()))
}

fn lost(path: &Path, model: &Model) -> Result<Vec<Lost>> {
    Version::Directory(path.into()).lost(model)
}

#[allow(clippy::too_many_arguments)]
fn told(path: &Path, words: &Words, files: &Checkout, model: &Model, lost: &[Lost], found: &Insight, rings: &Rings, most: usize) -> String {
    let mut out = String::new();
    say!(out, "{} files, {} uses resolved", model.paths.len(), model.links.len());
    if let Some(first) = lost.first() {
        let (leads, which) = match lost.len() { 1 => ("import leads nowhere", ":"), _ => ("imports lead nowhere", ", the first") };
        say!(out, "{} relative {leads}{which} `{}` at {}:{}", lost.len(), first.module, first.path, first.line);
    }
    shape(&mut out, model, rings);
    if !found.concepts.is_empty() {
        say!(out, "\nBuilt around");
    }
    for c in found.concepts.iter().take(12) {
        let home = c.home.map_or("no type of its own".into(), |p| format!("{}:{}", model.paths[p.file as usize], model.line(p)));
        say!(out, "  {:<16} {:>4} definitions in {:>3} modules   {home}", c.name, c.named.len(), c.places.len());
    }
    same_job(&mut out, path, model, &twins(model, words));
    if found.notes.is_empty() {
        say!(out, "\nNo repeated or scattered rules found. That does not mean there is nothing to change.");
        return out;
    }
    say!(out, "\nWorth changing ({} of {})", most.min(found.notes.len()), found.notes.len());
    for (i, n) in found.notes.iter().take(most).enumerate() {
        say!(out, "{:>3}. [{}: {}] {}", i + 1, n.quality.name(), n.kind, n.says);
        say!(out, "       {}", n.hint);
        for p in n.at.iter().take(6) {
            let path = &model.paths[p.file as usize];
            say!(out, "       {path}:{} {}", model.line(*p), code(files, path, model.line(*p)));
        }
    }
    say!(out, "\nThese are read from the code itself, each kind in turn, its strongest first. Whether one is meant so, it cannot tell.");
    say!(out, "What costs most to change may be none of them: a module that does too much, a missing boundary, a concept with");
    say!(out, "no name. Weigh them against what you see for yourself; take the one that matters most, not the easiest.");
    out
}

/// What much of the code leads to and no test ran, where a report tells.
fn untested(model: &Model, runs: Option<&Runs>) -> String {
    let mut out = String::new();
    let Some(runs) = runs.filter(|r| r.files > 0) else { return out };
    let leading = Traffic::of(model).leading;
    let mut idle: Vec<_> = runs.functions.iter().filter(|(_, n)| **n == 0).map(|(p, _)| (leading.get(p).copied().unwrap_or(0), *p)).collect();
    idle.sort_by_key(|(n, p)| (std::cmp::Reverse(*n), *p));
    say!(out, "\nNo test runs {} of {} functions, by the report on {} files", idle.len(), runs.functions.len(), runs.files);
    if runs.stale > 0 {
        say!(out, "  {} more files changed since it was written and are left out", runs.stale);
    }
    for (n, p) in idle.iter().filter(|i| i.0 > 0).take(UNTESTED) {
        say!(out, "  {n:>4} functions lead to `{}` at {}:{}", model.name(*p), model.paths[p.file as usize], model.line(*p));
    }
    out
}

/// Parts that seem to do the same job, and which of them is still worked on.
fn same_job(out: &mut String, path: &Path, model: &Model, twins: &[Twins]) {
    if twins.is_empty() {
        return;
    }
    say!(out, "\nThe same job twice? ({} of {})", twins.len().min(TWINS), twins.len());
    for t in twins.iter().take(TWINS) {
        say!(out, "  {} ({} lines) and {} ({} lines)", t.of[0], t.lines[0], t.of[1], t.lines[1]);
        let names: Vec<&str> = t.shared.iter().take(6).map(|(a, _)| model.name(*a)).collect();
        say!(out, "      both define {}{}; they hardly use each other", names.join(", "), if t.shared.len() > names.len() { format!(" and {} more", t.shared.len() - names.len()) } else { String::new() });
        if let Some(user) = t.users.first() {
            let more = match t.users.len() { 1 => "uses both".into(), n => format!("and {} more use both", n - 1) };
            say!(out, "      {} {more}", model.paths[*user as usize]);
        }
        let worked: Vec<_> = t.of.iter().map(|d| git::touched(path, d, 400).unwrap_or_default()).collect();
        // A history that was cut short says nothing.
        if let (Some(a), Some(b), true) = (worked[0].first(), worked[1].first(), worked.iter().any(|w| w.len() > 1)) {
            let newest = a.0.max(b.0);
            for (directory, commits) in t.of.iter().zip(&worked) {
                let lately = commits.iter().filter(|c| c.0 > newest - LATELY).count();
                say!(out, "      {directory}: last changed {}, {lately} commits in the 90 days before the newest", commits[0].1);
            }
        }
    }
    say!(out, "  If one is to replace the other, say so where the old one starts, and move its users over. If both are to stay,");
    say!(out, "  give what they share one home. A guess from names: it misses more than half of such pairs, so silence says nothing.");
}

/// Which way it leans, as the page draws it.
fn shape(out: &mut String, model: &Model, r: &Rings) {
    say!(out, "\nShape ({} parts)", r.parts.len());
    let circled: usize = r.circles.iter().map(Vec::len).sum();
    match r.circles.first() {
        None => say!(out, "  no circular links: no file uses one that, directly or through others, uses it"),
        Some(c) => say!(out, "  {circled} of {} files are in a circle: each uses the others, directly or through others. The largest holds {}", model.paths.len(), c.len()),
    }
    for c in r.circles.iter().take(CIRCLES) {
        say!(out, "      {}", circle(model, c));
    }
    let (with, against) = r.ways();
    if against > 0 {
        say!(out, "  between parts, {against} of {} uses close a circle:", with + against);
    }
    back_and_forth(out, model, r);
    if !r.inner.is_empty() {
        say!(out, "  inside parts, folders side by side that use each other, directly or through others:");
    }
    for i in r.inner.iter().take(NAMED) {
        say!(out, "      in {}: {}", i.within, i.folders.join(", "));
    }
    if r.inner.len() > NAMED {
        say!(out, "      and {} more", r.inner.len() - NAMED);
    }
    say!(out, "  {}% of the code reaches no files, network, database, browser or other program, directly or through what it uses", (100.0 * r.free as f64 / r.lines.max(1) as f64).round());
    let mut deep: Vec<_> = r.parts.iter().filter(|p| !p.outside.is_empty() && p.step > 0).collect();
    deep.sort_by_key(|p| std::cmp::Reverse((p.step, p.lines)));
    if !deep.is_empty() {
        say!(out, "  parts that touch them directly, the most built on first:");
    }
    for p in deep.iter().take(4) {
        say!(out, "      {} ({} steps in): {}", p.name, p.step, p.outside.iter().take(4).cloned().collect::<Vec<_>>().join(", "));
    }
}

/// What to cut where parts use each other, and what else closes a circle.
fn back_and_forth(out: &mut String, model: &Model, r: &Rings) {
    let what = |of: Place| if of.node == 0 { model.paths[of.file as usize].clone() } else { model.name(of).to_string() };
    let name = |part: usize| &r.parts[part].name;
    let cuts = r.cuts(model);
    for c in cuts.iter().take(CUTS) {
        let many = |n: usize, one: &str| if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") };
        let imports = match (c.imports, c.bare) {
            (n, 0) => many(n, "import"),
            (0, n) => format!("{} with no import", many(n, "use")),
            (n, m) => format!("{} and {} with none", many(n, "import"), many(m, "use")),
        };
        let only = if c.types { ", only types" } else { "" };
        say!(out, "      {} -> {} rests on {imports}{only}, as `{}` at {}:{}; the way back on {}", name(c.from), name(c.to), what(c.of), model.paths[c.at.file as usize], c.line, c.back);
    }
    // Longer ways round, where no two use each other.
    let paired = |a: usize, b: usize| r.uses.iter().any(|u| u.from == b && u.to == a && !u.within);
    let mut long: Vec<_> = r.uses.iter().filter(|u| u.against && r.circular(u) && !paired(u.from, u.to)).collect();
    long.sort_by_key(|u| std::cmp::Reverse(u.count));
    for u in long.iter().take(CUTS.saturating_sub(cuts.len())) {
        say!(out, "      {} -> {}, {} times, as `{}` at {}:{}", name(u.from), name(u.to), u.count, what(u.of), model.paths[u.at.file as usize], model.line(u.at));
    }
}

/// The files of a circle in a line, those tied to most of the others first.
fn circle(model: &Model, files: &[u32]) -> String {
    let inside: BTreeSet<u32> = files.iter().copied().collect();
    let pairs: BTreeSet<(u32, u32)> = model.links.iter().map(|l| (l.from.file, l.to.file)).filter(|(a, b)| a != b && inside.contains(a) && inside.contains(b)).collect();
    let mut ties: BTreeMap<u32, usize> = BTreeMap::new();
    pairs.iter().for_each(|(a, b)| [a, b].into_iter().for_each(|f| *ties.entry(*f).or_default() += 1));
    let mut most: Vec<u32> = files.to_vec();
    most.sort_by_key(|f| (std::cmp::Reverse(ties.get(f).copied().unwrap_or(0)), *f));
    // The directory they all lie in is said once.
    let paths: Vec<&str> = files.iter().map(|f| model.paths[*f as usize].as_str()).collect();
    let shared = std::iter::successors(paths[0].rsplit_once('/').map(|p| p.0), |d| d.rsplit_once('/').map(|p| p.0))
        .find(|d| paths.iter().all(|p| p.strip_prefix(d).is_some_and(|rest| rest.starts_with('/'))));
    let cut = shared.map_or(0, |d| d.len() + 1);
    let names: Vec<&str> = most.iter().take(NAMED).map(|f| &model.paths[*f as usize][cut..]).collect();
    let within = shared.map_or(String::new(), |d| format!(" in {d}"));
    let more = if files.len() > names.len() { format!(" and {} more", files.len() - names.len()) } else { String::new() };
    format!("{} files{within}: {}{more}", files.len(), names.join(", "))
}

/// A line of a file, as far as it helps to recognise it.
pub(super) fn code(files: &dyn Files, path: &str, line: u32) -> String {
    let text = files.read(path).unwrap_or_default();
    text.lines().nth(line as usize - 1).unwrap_or_default().trim().chars().take(110).collect()
}

/// Date and short name of the commit that is checked out.
fn version(root: &Path) -> Option<(String, String)> {
    let git = std::process::Command::new("git").arg("--no-optional-locks").arg("-C").arg(root).args(["log", "-1", "--format=%cI %h"]).output().ok()?;
    let text = String::from_utf8(git.stdout).ok()?;
    let (at, commit) = text.trim().split_once(' ')?;
    Some((at.into(), commit.into()))
}
