//! What the audit found, told as the qualities of a design that is easy to
//! change (Dave Farley, *Modern Software Engineering*): modularity, cohesion,
//! separation of concerns, abstraction and coupling. No scale of our own:
//! each is a question, how the answer compares with other repositories, and
//! where to look first.

use super::modularity::modularity;
use super::{Claim, Kind, Scene};
use crate::core::audit::links::places::directory;
use crate::core::vocabulary::words::parts;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aspect {
    Modularity,
    Cohesion,
    Separation,
    Abstraction,
    Coupling,
}

impl Aspect {
    pub const ALL: [Aspect; 5] = [Aspect::Modularity, Aspect::Cohesion, Aspect::Separation, Aspect::Abstraction, Aspect::Coupling];

    pub fn name(self) -> &'static str {
        match self {
            Aspect::Modularity => "Modularity",
            Aspect::Cohesion => "Cohesion",
            Aspect::Separation => "Separation of concerns",
            Aspect::Abstraction => "Consistent abstraction",
            Aspect::Coupling => "Coupling",
        }
    }

    pub fn question(self) -> &'static str {
        match self {
            Aspect::Modularity => "Can one part be changed without opening the others?",
            Aspect::Cohesion => "Does what belongs together live together, and only that?",
            Aspect::Separation => "Is business logic free of storage, network and vendor work?",
            Aspect::Abstraction => "Does each file stay at one level, from business idea to machine detail?",
            Aspect::Coupling => "Do dependencies run one way?",
        }
    }

    /// What a claim speaks about.
    fn of(kind: Kind) -> Aspect {
        match kind {
            Kind::GrabBag | Kind::TwoInOne | Kind::WrittenTwice | Kind::CopiedDirectory | Kind::Repeated => Aspect::Cohesion,
            Kind::Leak | Kind::ManyConcerns => Aspect::Separation,
            Kind::Entangled | Kind::AgainstTheGrain | Kind::Hub => Aspect::Coupling,
        }
    }

    /// Findings in 100 files: a quarter of 63 public repositories had no more
    /// than the first, a quarter had more than the second.
    fn usual(self) -> (f32, f32) {
        match self {
            Aspect::Modularity => (0.0, 0.0),
            Aspect::Cohesion => (0.09, 0.42),
            Aspect::Separation => (0.0, 0.23),
            Aspect::Abstraction => (2.0, 7.3),
            Aspect::Coupling => (0.15, 0.43),
        }
    }
}
/// Fewer findings than this say nothing about a whole repository.
const TELLING: usize = 3;
/// Nor do fewer files.
pub const FILES: usize = 20;

/// Beside other repositories.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    Better,
    Typical,
    Worse,
    Unknown,
}

impl Standing {
    pub fn name(self) -> &'static str {
        match self {
            Standing::Better => "better than most",
            Standing::Typical => "typical",
            Standing::Worse => "worse than most",
            Standing::Unknown => "too little to tell",
        }
    }
}

pub struct Finding {
    /// A file, directory or name.
    pub place: String,
    pub says: String,
    pub hunch: bool,
}

pub struct Quality {
    pub aspect: Aspect,
    pub standing: Standing,
    pub summary: String,
    /// Those to look at first come first.
    pub findings: Vec<Finding>,
}

/// So many names of the business beside so many things asked of the machine:
/// readers agreed on two in three such files (`eval/field/LEVELS.md`).
const HIGH: usize = 15;
const LOW: usize = 5;

pub fn judge(s: &Scene, claims: &[Claim]) -> Vec<Quality> {
    let files = s.corpus.files.len();
    let standing = |aspect: Aspect, n: usize| {
        let (few, many) = aspect.usual();
        let rate = n as f32 * 100.0 / files.max(1) as f32;
        match () {
            _ if files < FILES => Standing::Unknown,
            _ if rate > many && n >= TELLING => Standing::Worse,
            _ if rate <= few => Standing::Better,
            _ => Standing::Typical,
        }
    };
    let of_claims = |aspect: Aspect| {
        let mine: Vec<&Claim> = claims.iter().filter(|c| Aspect::of(c.kind) == aspect).collect();
        // One of each kind before the second of any.
        let mut seen: BTreeMap<Kind, usize> = BTreeMap::new();
        let mut order: Vec<(bool, usize, &Claim)> = mine.iter().map(|c| { let n = seen.entry(c.kind).or_insert(0); *n += 1; (c.is_hunch(), *n, *c) }).collect();
        order.sort_by_key(|o| (o.0, o.1));
        let counted = mine.iter().filter(|c| aspect == Aspect::Separation || !c.is_hunch()).count();
        let findings = order.into_iter().map(|(hunch, _, c)| Finding { place: c.subject.clone(), says: short(c), hunch }).collect();
        Quality { aspect, standing: standing(aspect, counted), summary: tally(&mine), findings }
    };
    Aspect::ALL.into_iter().map(|aspect| match aspect {
        Aspect::Modularity => modularity(s),
        Aspect::Abstraction => { let mut q = abstraction(s); q.standing = standing(aspect, q.findings.len()); q }
        _ => of_claims(aspect),
    }).collect()
}

/// The claim in a few words: the lines and numbers are in the audit.
fn short(c: &Claim) -> String {
    match c.kind {
        Kind::Leak => c.says.split("; ").next().unwrap_or(&c.says).to_string(),
        _ => c.says.clone(),
    }
}

fn plain(kind: Kind) -> (&'static str, &'static str) {
    match kind {
        Kind::GrabBag | Kind::TwoInOne => ("file does unrelated things", "files do unrelated things"),
        Kind::WrittenTwice => ("idea is written more than once", "ideas are written more than once"),
        Kind::Repeated => ("rule is written out in several places", "rules are written out in several places"),
        Kind::CopiedDirectory => ("set of directories is a copy", "sets of directories are copies"),
        Kind::Leak | Kind::ManyConcerns => ("business file does machine work itself", "business files do machine work themselves"),
        Kind::Entangled => ("pair of directories uses each other", "pairs of directories use each other"),
        Kind::AgainstTheGrain => ("directory reaches back into one that depends on it", "directories reach back into ones that depend on them"),
        Kind::Hub => ("directory is tied to most of its neighbours", "directories are tied to most of their neighbours"),
    }
}

fn tally(claims: &[&Claim]) -> String {
    let mut counts: Vec<((&str, &str), usize)> = vec![];
    for c in claims {
        let what = plain(c.kind);
        match counts.iter_mut().find(|x| x.0 == what) {
            Some(x) => x.1 += 1,
            None => counts.push((what, 1)),
        }
    }
    if counts.is_empty() {
        return "nothing found".into();
    }
    counts.sort_by_key(|x| std::cmp::Reverse(x.1));
    counts.iter().map(|((one, many), n)| format!("{n} {}", if *n == 1 { one } else { many })).collect::<Vec<_>>().join(", ")
}

/// Files that fly high and low at once: ideas of the business beside details
/// of the machine. An adapter is where the two should meet.
fn abstraction(s: &Scene) -> Quality {
    let both = |f: &usize| s.abstraction.files[*f].subject.len() >= HIGH && s.abstraction.files[*f].machine.len() >= LOW;
    let is_adapter = |f: &usize| s.path(*f).rsplitn(3, '/').take(2).any(|p| s.corpus.dict.names_a_place(p.split('.').next().unwrap_or(p)));
    let (adapters, mut files): (Vec<usize>, Vec<usize>) = (0..s.corpus.files.len()).filter(both).partition(is_adapter);
    files.sort_by_key(|&f| (std::cmp::Reverse((s.abstraction.files[f].subject.len() / (HIGH / LOW)).min(s.abstraction.files[f].machine.len())), f));
    let telling = |names: &[String]| {
        // Two words say more than one, and four are hard to read.
        let words = |n: &str| parts(n).len();
        let mut names: Vec<&str> = names.iter().map(String::as_str).filter(|n| n.len() > 3 && !n.starts_with('_')).collect();
        names.sort_by_key(|n| (words(n).abs_diff(2), std::cmp::Reverse(n.len()), *n));
        names.into_iter().take(3).map(|n| format!("`{n}`")).collect::<Vec<_>>().join(", ")
    };
    let findings: Vec<Finding> = files.iter().map(|&f| Finding {
        place: s.path(f).to_string(),
        says: format!("speaks of {} and handles {} itself", telling(&s.abstraction.files[f].subject), telling(&s.abstraction.files[f].machine)),
        hunch: true,
    }).collect();
    let mut summary = match findings.len() {
        0 => "nothing found".to_string(),
        1 => "1 file seems to mix business ideas with machine detail".to_string(),
        n => format!("{n} files seem to mix business ideas with machine detail"),
    };
    // A whole directory can be the one that does not keep to a level.
    let mut most: BTreeMap<&str, usize> = BTreeMap::new();
    files.iter().for_each(|&f| *most.entry(directory(s.path(f))).or_insert(0) += 1);
    let beside = |d: &str| s.corpus.files.iter().filter(|f| directory(&f.path) == d).count();
    if let Some((d, n)) = most.into_iter().max_by_key(|x| (x.1, std::cmp::Reverse(x.0))).filter(|x| x.1 >= TELLING) {
        summary += &format!(", most in {} ({n} of its {} files)", super::shown(d), beside(d));
    }
    if !adapters.is_empty() {
        summary += &format!("; so do {} adapters, as expected", adapters.len());
    }
    Quality { aspect: Aspect::Abstraction, standing: Standing::Unknown, summary, findings }
}
