//! What the model of a repository says about its design: which concepts it is
//! built around, where the rules about each live, and what is worth changing.
//! Every note rests on definitions and uses somebody can open.

pub mod about;
mod chosen;
mod alike;
pub mod concepts;
pub mod copies;
pub mod conflicts;
mod decisions;
pub mod fitness;
mod groups;
mod modules;
pub mod loose;
pub mod parts;
pub mod rings;
mod settled;
pub mod shared;
mod steps;
mod twice;
pub mod traffic;
pub mod twins;

use std::collections::BTreeMap;
use lexis_model::{Model, Place};
pub use modules::Modules;

/// What words mean. The engine brings none of its own.
pub trait Vocabulary: Sync {
    /// The words of a name, lowercase and singular.
    fn words(&self, name: &str) -> Vec<String>;
    /// Could this word be what a program is about?
    fn is_subject(&self, word: &str) -> bool;
    /// How usual a type of this name is in any program, from 0 to 1.
    fn usual(&self, _name: &str) -> f32 {
        0.0
    }
    /// Does this library deal with the world outside: a database, a network, a
    /// service? Then what to call it.
    fn outside(&self, _module: &str) -> Option<String> {
        None
    }
}

/// Dave Farley's qualities of a design that is easy to change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Quality {
    Modularity,
    Cohesion,
    Separation,
    Abstraction,
    Coupling,
}

impl Quality {
    pub fn name(self) -> &'static str {
        match self {
            Quality::Modularity => "modularity",
            Quality::Cohesion => "cohesion",
            Quality::Separation => "separation",
            Quality::Abstraction => "abstraction",
            Quality::Coupling => "coupling",
        }
    }
}

/// Something worth changing, or at least worth knowing.
#[derive(Clone, Debug)]
pub struct Note {
    pub kind: &'static str,
    pub quality: Quality,
    /// What is so.
    pub says: String,
    /// Why it matters.
    pub why: &'static str,
    /// What to try.
    pub hint: String,
    /// The definitions it rests on, the most telling first.
    pub at: Vec<Place>,
    /// How much of the code it touches; for ordering.
    pub weight: f32,
    /// The same, in the few words the page shows.
    pub page: Page,
}

/// A finding as the page words it: what it is called, and one short sentence.
#[derive(Clone, Debug)]
pub struct Page {
    pub name: String,
    pub says: String,
    pub why: String,
    pub hint: String,
}

pub struct Insight {
    pub modules: Modules,
    pub concepts: Vec<concepts::Concept>,
    /// The strongest of each kind, then the second of each.
    pub notes: Vec<Note>,
}

pub fn insight(model: &Model, vocabulary: &dyn Vocabulary) -> Insight {
    let modules = Modules::of(model);
    let concepts = concepts::concepts(model, &modules, vocabulary);
    let mut notes = decisions::notes(model, &modules);
    notes.extend(alike::notes(model));
    notes.extend(groups::notes(model));
    notes.extend(twice::notes(model, &modules));
    notes.extend(shared::notes(model, &modules));
    notes.extend(steps::notes(model, &modules));
    // What is mostly about code beside the program comes after the program's own.
    let beside = |n: &Note| 2 * n.at.iter().filter(|p| is_beside(&model.paths[p.file as usize])).count() > n.at.len();
    // Steps are the least sure of all.
    let is_step = |n: &Note| n.kind == steps::KIND;
    notes.sort_by(|a, b| beside(a).cmp(&beside(b)).then(is_step(a).cmp(&is_step(b))).then(b.weight.total_cmp(&a.weight)).then_with(|| a.says.cmp(&b.says)));
    // One common kind would fill the list: the strongest of each comes first, then the second of each.
    let mut seen: BTreeMap<(&str, bool), usize> = BTreeMap::new();
    let turns: Vec<usize> = notes.iter().map(|n| {
        let turn = seen.entry((n.kind, beside(n))).or_default();
        *turn += 1;
        *turn
    }).collect();
    let mut turned: Vec<(usize, Note)> = turns.into_iter().zip(std::mem::take(&mut notes)).collect();
    turned.sort_by_key(|(turn, n)| (beside(n), is_step(n), *turn));
    notes.extend(turned.into_iter().map(|(_, n)| n));
    Insight { modules, concepts, notes }
}

/// Is this code that is shown, tried out or kept, and not run?
fn is_aside(path: &str) -> bool {
    const ASIDE: &[&str] = &["examples", "example", "templates", "template", "migrations", "fixtures", "tests", "playground", "playgrounds", "docs", "vendor"];
    path.split('/').any(|d| ASIDE.contains(&d.to_lowercase().as_str()))
}

/// Does this lie beside the program: shown, or there to test, measure or build it?
fn is_beside(path: &str) -> bool {
    const BESIDE: &[&str] = &["scripts", "script", "eval", "evals", "bench", "benches", "benchmark", "benchmarks", "test", "e2e", "__tests__"];
    is_aside(path) || path.split('/').any(|d| BESIDE.contains(&d.to_lowercase().as_str()))
}

/// So many, in words.
fn modules(n: usize) -> String {
    if n == 1 { "one module".into() } else { format!("{n} modules") }
}

/// So many folders, for the page.
fn folders(n: usize) -> String {
    if n == 1 { "one folder".into() } else { format!("{n} folders") }
}

/// Up to `most` of these, in words.
fn listed(names: &[String], most: usize) -> String {
    let shown = names.iter().take(most).map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ");
    match names.len().saturating_sub(most) {
        0 => shown,
        more => format!("{shown} and {more} more"),
    }
}
