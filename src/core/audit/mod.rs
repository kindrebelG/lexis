//! The audit: a short list of claims about how a collection is divided, each
//! resting on names somebody can look up. A claim is only made when what
//! would refute it has been looked for and not found.

pub mod areas;
pub mod boundaries;
mod company;
pub mod concepts;
pub mod concerns;
pub mod contexts;
pub mod copies;
pub mod change;
pub mod drivers;
mod families;
pub mod files;
pub mod layers;
mod leak;
pub mod links;
pub mod modularity;
pub mod moves;
pub mod named;
pub mod qualities;
mod rarity;
mod renamed;
mod speech;

use crate::core::abstraction::{self, Abstraction};
use crate::core::corpus::Corpus;
use crate::core::audit::links::graph::Links;
use crate::core::audit::links::places::holds;
use crate::core::vocabulary::dictionary::Layer;
use crate::core::vocabulary::words::parts;
use std::borrow::Borrow;
use std::collections::BTreeSet;

/// In the order they are told: those that independent readers of the field
/// test found worth acting on most often come first (`eval/field`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// A long file whose parts have nothing to do with each other.
    GrabBag,
    /// Two directories use each other so much that they are one.
    Entangled,
    /// Two directories agree on who uses whom, but for a few places.
    AgainstTheGrain,
    /// A directory that goes both ways with most of those beside it.
    Hub,
    /// Directories that hold the same files.
    CopiedDirectory,
    /// One concept, written down more than once.
    WrittenTwice,
    /// Business and several unrelated machine concerns in one file.
    ManyConcerns,
    /// The one file of a business directory that deals with a machine matter.
    Leak,
    /// A file that serves separate groups of users with separate things.
    TwoInOne,
    /// One rule or step that several places write out for themselves. Only
    /// syntax trees tell.
    Repeated,
}

impl Kind {
    pub const ALL: [Kind; 10] = [Kind::GrabBag, Kind::Entangled, Kind::AgainstTheGrain, Kind::Hub, Kind::CopiedDirectory, Kind::WrittenTwice, Kind::ManyConcerns, Kind::Leak, Kind::TwoInOne, Kind::Repeated];

    /// Rests on what words mean, not on who uses whom. In the field test about
    /// one in three of these was wrong: a `StoragePath` may be the business.
    pub fn is_hunch(self) -> bool {
        self >= Kind::ManyConcerns
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::ManyConcerns => "many-concerns",
            Kind::Leak => "leak",
            Kind::Hub => "hub",
            Kind::AgainstTheGrain => "against-the-grain",
            Kind::Entangled => "entangled",
            Kind::TwoInOne => "two-in-one",
            Kind::Repeated => "repeated",
            Kind::GrabBag => "grab-bag",
            Kind::WrittenTwice => "written-twice",
            Kind::CopiedDirectory => "copied-directory",
        }
    }
}

/// Something to look at, and where.
#[derive(Clone, Debug, PartialEq)]
pub struct Exhibit {
    pub text: String,
    /// (path, line)
    pub at: Option<(String, u32)>,
}

#[derive(Clone, Debug)]
pub struct Claim {
    pub kind: Kind,
    /// The file, directory or name it is about.
    pub subject: String,
    pub says: String,
    pub exhibits: Vec<Exhibit>,
    pub action: String,
    /// For ordering among claims of one kind.
    pub weight: f32,
    /// Rests on a single name. One in five of these was a coincidence, against one
    /// in twelve of those with two (`eval/field/LEVELS.md`).
    pub thin: bool,
}

impl Claim {
    pub fn is_hunch(&self) -> bool {
        self.kind.is_hunch() || self.thin
    }
}

/// How far to believe a crossing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trust {
    /// A claim that is no hunch.
    Sure,
    /// Rests on one name.
    Likely,
    /// The use is there; there is a harmless reason it often has.
    Unjudged,
}

/// Files of one directory that reach back into another that uses it.
#[derive(Clone, Debug)]
pub struct Crossing {
    pub from: String,
    pub to: String,
    pub back: usize,
    pub there: usize,
    /// One use of each file that does.
    pub files: Vec<Exhibit>,
    pub trust: Trust,
    /// Why nobody has judged it.
    pub doubt: Option<Doubt>,
}

/// The harmless reason a crossing may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Doubt {
    /// Too few uses, either way, to say which way is meant.
    Few,
    /// Nothing breaks when it runs, but neither side stands alone.
    OnlyTypes,
    /// The file puts things together, and has to reach everywhere.
    Assembles,
    /// One of the two goes both ways with most of its neighbours.
    Hub,
    /// No import speaks for it: perhaps another thing of the same name.
    SameName,
}

/// A place to look at, with no judgement: the uses are there, but there is a
/// harmless reason they often have.
#[derive(Clone, Debug)]
pub struct Lead {
    pub says: String,
    /// The uses, one for each file.
    pub exhibits: Vec<Exhibit>,
    /// Files not shown.
    pub more: usize,
    /// Against a settled direction; otherwise both ways are used.
    pub settled: bool,
    pub weight: f32,
}

pub struct Audit {
    pub name: String,
    pub corpus: Corpus,
    pub links: Links,
    /// Directories with parts that stand in an order, the widest first.
    pub layers: Vec<layers::Layers>,
    /// The parts the collection falls into, the largest first.
    pub contexts: Vec<contexts::Context>,
    /// What its files are named for, the largest first.
    pub areas: Vec<areas::Area>,
    /// Where the files go, if somebody has named the contexts.
    pub named: Option<named::Placed>,
    /// By kind, the weightiest first.
    pub claims: Vec<Claim>,
    /// Those against a settled direction first, the clearest first.
    pub leads: Vec<Lead>,
    pub crossings: Vec<Crossing>,
    /// Where drivers and clients are brought in, the least usual first.
    pub drivers: Vec<drivers::Reach>,
    /// Where a cache or database is taken in, as next to none beside does.
    pub handles: Vec<drivers::Reach>,
    /// All of it as qualities of the design.
    pub qualities: Vec<qualities::Quality>,
}

/// What the claims are read from. Documents have the same index everywhere.
pub struct Scene<'a> {
    pub corpus: &'a Corpus,
    pub links: &'a Links,
    pub abstraction: &'a Abstraction,
}

impl Scene<'_> {
    pub fn path(&self, file: usize) -> &str {
        &self.corpus.files[file].path
    }

    /// The files below a directory. They come in order of their paths, so these
    /// lie side by side.
    fn below(&self, path: &str) -> std::ops::Range<usize> {
        let files = &self.corpus.files;
        let start = if path.is_empty() { String::new() } else { format!("{path}/") };
        let from = files.partition_point(|f| f.path < start);
        from..from + files[from..].partition_point(|f| f.path.starts_with(&start))
    }

    /// The words of a name that say what it is about: no glue.
    fn subjects(&self, name: &str) -> Vec<u32> {
        let vocab = &self.corpus.vocab;
        let known = parts(name).into_iter().filter_map(|p| vocab.index.get(&p).copied());
        known.filter(|&t| vocab.layer[t as usize] != Layer::Generic).collect()
    }

    /// Where `user` mentions what it takes from `used`.
    fn exhibit(&self, user: usize, used: usize) -> Exhibit {
        let link = (user, used);
        let shown = listed(self.links.names(&[link]).into_iter(), 3);
        Exhibit { text: format!("uses {shown} of {}", self.path(used)), at: Some((self.path(user).to_string(), self.links.uses[&link][0].line)) }
    }
}

/// `whole` works out the parts the collection falls into as well, which takes
/// longer than everything else together. `read` are claims somebody who has
/// read the code itself makes; what is told here already is left out.
pub fn audit(name: String, corpus: Corpus, links: Links, read: Vec<Claim>, whole: bool) -> Audit {
    let abstraction = abstraction::measure(&corpus, &links.namings);
    let scene = Scene { corpus: &corpus, links: &links, abstraction: &abstraction };
    let mut claims = boundaries::claims(&scene);
    claims.extend(files::claims(&scene));
    claims.extend(concerns::claims(&scene));
    let copies = copies::find(&scene);
    let told = told_once(copies::claims(&scene, &copies), concepts::claims(&scene, &copies));
    claims.extend(copies::files(&scene, &copies, &told));
    let names: BTreeSet<String> = told.iter().map(|c| c.subject.clone()).collect();
    claims.extend(told);
    claims.extend(renamed::claims(&scene, &copies, &names));
    let fresh: Vec<Claim> = read.into_iter().filter(|c| !claims.iter().any(|known| tells(known, c))).collect();
    claims.extend(fresh);
    claims.sort_by(|a, b| a.kind.cmp(&b.kind).then(b.weight.total_cmp(&a.weight)).then_with(|| (&a.subject, &a.says).cmp(&(&b.subject, &b.says))));
    let leads = boundaries::leads(&scene, &claims);
    let crossings = boundaries::crossings(&scene, &claims);
    let drivers = drivers::find(&scene);
    let handles = drivers::handles(&scene);
    let layers = if whole { layers::find(&scene) } else { vec![] };
    let contexts = if whole { contexts::find(&scene) } else { vec![] };
    let areas = if whole { areas::find(&scene) } else { vec![] };
    let qualities = qualities::judge(&scene, &claims);
    Audit { name, corpus, links, layers, contexts, areas, named: None, claims, leads, crossings, drivers, handles, qualities }
}

impl Audit {
    pub fn name_contexts(&mut self, wanted: &[named::Wanted]) {
        self.named = Some(named::place(&self.corpus, &self.links, wanted));
    }
}

/// Does `known` name a copy at every place that `new` does?
fn tells(known: &Claim, new: &Claim) -> bool {
    let copy = |c: &Claim| matches!(c.kind, Kind::WrittenTwice | Kind::CopiedDirectory);
    let places = |c: &Claim| c.exhibits.iter().filter_map(|e| e.at.as_ref()).map(|at| at.0.clone()).collect::<BTreeSet<String>>();
    let there = |path: &String| match known.kind {
        // Those name a file or two of each directory.
        Kind::CopiedDirectory => known.exhibits.iter().filter_map(|e| e.text.rsplit_once(" has ")).any(|(d, _)| holds(d.trim_end_matches('/'), path)),
        _ => places(known).contains(path),
    };
    copy(known) && (known.kind == Kind::CopiedDirectory || copy(new)) && places(new).iter().all(there)
}

/// Copied files and concepts written twice, less what is about the same
/// directories: there the concepts say more, when they weigh more.
fn told_once(copied: Vec<Claim>, twice: Vec<Claim>) -> Vec<Claim> {
    let places = |c: &Claim| -> Vec<String> { c.subject.split(", ").map(|p| p.trim_end_matches('/').to_string()).filter(|p| p.contains('/') || c.subject.contains(", ")).collect() };
    // Each place of one is, holds or lies in a place of its own of the other.
    let within = |a: &[String], b: &[String]| {
        let met: BTreeSet<Option<usize>> = a.iter().map(|p| b.iter().position(|q| holds(q, p) || holds(p, q))).collect();
        !met.contains(&None) && met.len() == a.len() && a.len() > 1
    };
    let same = |a: &Claim, b: &Claim| a.subject.contains(", ") && b.subject.contains(", ") && within(&places(a), &places(b));
    let kept: Vec<Claim> = copied.iter().filter(|c| !twice.iter().any(|t| same(c, t) && t.weight > c.weight)).cloned().collect();
    kept.into_iter().chain(twice).collect()
}

/// `a`, `b`, `c` and 4 more.
pub fn listed<'a>(names: impl Iterator<Item = &'a str>, most: usize) -> String {
    let names: Vec<&str> = names.collect();
    let shown = names.iter().take(most).map(|n| format!("`{}`", n.chars().take(60).collect::<String>())).collect::<Vec<_>>().join(", ");
    if names.len() > most { format!("{shown} and {} more", names.len() - most) } else { shown }
}

/// What `here` has that `there` does not, and what it lacks. `None` when
/// they have the same names.
pub fn differences<T: Borrow<str> + Ord>(here: &BTreeSet<T>, there: &BTreeSet<T>) -> Option<String> {
    let say = |what: &str, a: &BTreeSet<T>, b: &BTreeSet<T>| {
        let mut own = a.difference(b).map(Borrow::borrow).peekable();
        own.peek().is_some().then(|| format!("{what} {}", listed(own, 4)))
    };
    let said: Vec<String> = [say("has also", here, there), say("lacks", there, here)].into_iter().flatten().collect();
    (!said.is_empty()).then(|| said.join(", "))
}

/// Paths, in full.
pub fn places<'a>(paths: impl Iterator<Item = &'a str>, most: usize) -> String {
    let paths: Vec<&str> = paths.collect();
    let shown = paths.iter().take(most).copied().collect::<Vec<_>>().join(", ");
    if paths.len() > most { format!("{shown} and {} more", paths.len() - most) } else { shown }
}

/// A directory as people write it.
pub fn shown(place: &str) -> String {
    if place.is_empty() { "./".into() } else { format!("{place}/") }
}
