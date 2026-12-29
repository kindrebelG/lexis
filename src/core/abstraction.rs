//! How near each file is to the subject of the program, and whether it does
//! the machine's work in the same breath. Both go by names, not by words: a
//! name is as near as the graded words in it are on average, and a name in
//! which no word says anything has no say.
//!
//! Compared with readers' levels in `eval/field/LEVELS.md`.

use crate::core::corpus::{Corpus, Module};
use crate::core::reading::naming::{Kind, Naming};
use crate::core::vocabulary::dictionary::Layer;
use crate::core::vocabulary::grades::{Grade, LEANS_TO_SUBJECT, MACHINE, SUBJECT};
use crate::core::vocabulary::words::{singular, split_ident};
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap, HashSet};

/// With so many names about the subject and so many things asked of the
/// machine a file does both.
const OF_SUBJECT: usize = 6;
const OF_MACHINE: usize = 3;
/// Fewer names than this do not make a level.
const ENOUGH: u32 = 3;
/// A word in the names of this many types is what the collection is about.
const TYPES: u32 = 8;

#[derive(Clone, Default)]
pub struct Level {
    sum: f32,
    names: u32,
    /// Its names that are about the subject.
    pub subject: Vec<String>,
    /// What it asks of the machine: names reached through another
    /// (`query.where`) in which every word is the machine's, and that do more
    /// than compute on values and that nobody here declares: calling one's own
    /// `save_order` is leaving the work to it.
    pub machine: Vec<String>,
}

impl Level {
    /// 0 is the machine, 1 the subject. `None` when it names too little.
    pub fn altitude(&self) -> Option<f32> {
        (self.names >= ENOUGH).then(|| self.sum / self.names as f32 / SUBJECT as f32)
    }

    pub fn is_mixed(&self) -> bool {
        self.subject.len() >= OF_SUBJECT && self.machine.len() >= OF_MACHINE
    }
}

/// The files of a directory taken together.
#[derive(Clone, Copy, Default)]
pub struct Together {
    pub altitude: Option<f32>,
    /// Files with a level, and those of them that mix.
    pub judged: usize,
    pub mixed: usize,
}

impl Together {
    /// Share of the files that keep to one side.
    pub fn apart(&self) -> Option<f32> {
        (self.judged > 0).then(|| 1.0 - self.mixed as f32 / self.judged as f32)
    }
}

pub struct Abstraction {
    pub files: Vec<Level>,
    pub modules: Vec<Together>,
}

impl Abstraction {
    pub fn together(&self, files: impl Iterator<Item = usize>) -> Together {
        together(&self.files, files)
    }
}

pub fn measure(c: &Corpus, namings: &[Naming]) -> Abstraction {
    let subjects = subjects(c, namings);
    let own: HashSet<&str> = namings.iter().flat_map(|n| &n.declared).map(|d| d.name.as_str()).collect();
    let files: Vec<Level> = namings.par_iter().map(|n| level(c, &subjects, &own, n)).collect();
    let modules = c.modules.iter().map(|m: &Module| together(&files, m.files.iter().copied())).collect();
    Abstraction { files, modules }
}

fn together(levels: &[Level], files: impl Iterator<Item = usize>) -> Together {
    let mut all = Level::default();
    let mut found = Together::default();
    for l in files.map(|f| &levels[f]) {
        all.sum += l.sum;
        all.names += l.names;
        found.judged += usize::from(l.altitude().is_some());
        found.mixed += usize::from(l.is_mixed());
    }
    Together { altitude: all.altitude(), ..found }
}

fn words(name: &str) -> Vec<String> {
    let mut parts = vec![];
    split_ident(name, &mut parts);
    parts.iter().map(|p| singular(p.to_ascii_lowercase().trim_end_matches(|c: char| c.is_ascii_digit())).into_owned()).filter(|w| !w.is_empty()).collect()
}

/// The words most types are named with, unless they are infrastructure: in
/// an engine `entity` and `mesh` are the subject.
fn subjects(c: &Corpus, namings: &[Naming]) -> BTreeSet<String> {
    let mut types: HashMap<String, u32> = HashMap::new();
    for d in namings.iter().flat_map(|n| &n.declared).filter(|d| matches!(d.kind, Kind::Type | Kind::Class)) {
        words(&d.name).into_iter().collect::<BTreeSet<_>>().into_iter().for_each(|w| *types.entry(w).or_insert(0) += 1);
    }
    types.into_iter().filter(|(w, n)| *n >= TYPES && c.vocab.is_business(w)).map(|(w, _)| w).collect()
}

/// How near a word is to the subject; one that is not in the list is what the
/// dictionary makes of it.
pub fn grade(c: &Corpus, word: &str) -> Option<Grade> {
    c.dict.grades.of(word).unwrap_or_else(|| match c.vocab.layer_of(word) {
        Some(Layer::Domain) => Some(LEANS_TO_SUBJECT),
        Some(Layer::Technical) => Some(MACHINE),
        _ => None,
    })
}

fn level(c: &Corpus, subjects: &BTreeSet<String>, own: &HashSet<&str>, n: &Naming) -> Level {
    let graded = |w: &String| -> Option<Grade> {
        let own = grade(c, w);
        if subjects.contains(w) { own.max(Some(LEANS_TO_SUBJECT)) } else { own }
    };
    let grades = |name: &str| words(name).iter().filter_map(&graded).collect::<Vec<Grade>>();
    let mut found = Level::default();
    let names: BTreeSet<&str> = n.declared.iter().map(|d| d.name.as_str()).chain(n.mentions.keys().map(String::as_str)).chain(n.bound.iter().map(String::as_str)).collect();
    for name in names {
        let g = grades(name);
        if g.is_empty() {
            continue;
        }
        found.sum += g.iter().map(|&g| g as f32).sum::<f32>() / g.len() as f32;
        found.names += 1;
        let Some(m) = n.mentions.get(name).filter(|m| !m.brought) else { continue };
        if g.iter().any(|&g| g >= LEANS_TO_SUBJECT) {
            found.subject.push(name.to_string());
        } else if g.iter().all(|&g| g == MACHINE) && m.through.is_some() && !n.bound.contains(name) && !own.contains(name) && !words(name).iter().all(|w| c.dict.values.contains(w.as_str())) {
            found.machine.push(name.to_string());
        }
    }
    found
}
