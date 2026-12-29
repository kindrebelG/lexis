//! Areas: what the files are named for, wherever they lie. Where directories
//! are layers (`controllers/`, `models/`), the business is only in the names:
//! `OrderController`, `order_service`, `order/`. Contexts follow directories
//! and links, areas follow names; neither can tell which of them is right, so
//! both are shown (`eval/field/LEVELS.md`).

use super::Scene;
use crate::core::abstraction::grade;
use crate::core::audit::links::places::directory;
use crate::core::vocabulary::words::parts;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A word that names more than this share of files names no part of them.
const COMMON: f32 = 0.25;
const FILES: usize = 3;
/// Shorter words are abbreviations of anything.
const LETTERS: usize = 3;
/// Words from this grade on may be about the subject.
const MAY_BE_SUBJECT: u8 = 2;

pub struct Area {
    pub name: String,
    pub files: Vec<usize>,
    /// The directories its files lie in, with how many, most first.
    pub across: Vec<(String, usize)>,
}

pub fn find(s: &Scene) -> Vec<Area> {
    let all = s.corpus.files.len();
    let named: Vec<BTreeSet<String>> = (0..all).map(|f| words(s.path(f))).collect();
    let mut files: HashMap<&str, usize> = HashMap::new();
    named.iter().flatten().for_each(|w| *files.entry(w).or_insert(0) += 1);
    let names_a_part = |w: &&String| {
        let n = files[w.as_str()];
        w.len() >= LETTERS && n >= FILES && n as f32 <= COMMON * all as f32 && grade(s.corpus, w).is_some_and(|g| g >= MAY_BE_SUBJECT)
    };
    let mut areas: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (f, words) in named.iter().enumerate() {
        // Of `OrderLine` and `Order`, the one more files are named for.
        if let Some(w) = words.iter().filter(names_a_part).max_by_key(|w| (files[w.as_str()], w.as_str())) {
            areas.entry(w).or_default().push(f);
        }
    }
    let mut found: Vec<Area> = areas.into_iter().filter(|a| a.1.len() >= FILES).map(|(name, files)| Area { name: name.to_string(), across: across(s, &files), files }).collect();
    found.sort_by_key(|a| (std::cmp::Reverse(a.files.len()), a.name.clone()));
    found
}

/// The words of a path, without its ending.
fn words(path: &str) -> BTreeSet<String> {
    let (place, name) = (directory(path), path.rsplit('/').next().unwrap_or(path));
    parts(place).into_iter().chain(parts(name.split('.').next().unwrap_or(name))).collect()
}

fn across(s: &Scene, files: &[usize]) -> Vec<(String, usize)> {
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    files.iter().for_each(|&f| *places.entry(directory(s.path(f))).or_insert(0) += 1);
    let mut places: Vec<(String, usize)> = places.into_iter().map(|(p, n)| (p.to_string(), n)).collect();
    places.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    places
}
