//! What each file speaks of, as far as its names tell: the business, and the
//! machine matters it has words of.

use super::Scene;
use crate::core::vocabulary::words::parts;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

/// A matter is spoken of with at least this many different words...
const WORDS: usize = 2;
/// ...in this many different names. One name used often is one thing.
const NAMES: usize = 4;
/// ...of which this many say that something is done. A price list of
/// databases speaks of storage too, but only in nouns.
const DEEDS: usize = 1;
/// A word in more than this share of files is part of how everybody talks.
const USUAL: f32 = 0.2;
/// Business words a file must have, and names they must be in.
const BUSINESS: (usize, usize) = (3, 12);

/// Names that speak of something: name -> line.
pub type Spoken<'a> = BTreeMap<&'a str, u32>;

/// What a file speaks of: the business, and machine matters it deals with.
#[derive(Default)]
pub struct Speech<'a> {
    pub business: (BTreeSet<u32>, Spoken<'a>),
    pub matters: BTreeMap<usize, (BTreeSet<u32>, Spoken<'a>)>,
    /// Matters it has any unmistakable word of.
    pub touched: BTreeMap<usize, (BTreeSet<u32>, Spoken<'a>)>,
    /// Matters it has several words of, mistakable or not.
    pub hinted: BTreeSet<usize>,
}

impl Speech<'_> {
    pub fn is_business(&self) -> bool {
        self.business.0.len() >= BUSINESS.0 && self.business.1.len() >= BUSINESS.1
    }

    /// Has it several unmistakable words of a matter, or one of them?
    pub fn has_words_of(&self, matter: usize) -> bool {
        self.touched.get(&matter).is_some_and(|x| x.0.len() >= WORDS)
    }
}

/// Of every file, in their order.
pub fn heard<'a>(s: &Scene<'a>) -> Vec<Speech<'a>> {
    // Words of names only: what a comment says changes nothing.
    let mut files: BTreeMap<String, usize> = BTreeMap::new();
    for n in &s.links.namings {
        let words: BTreeSet<String> = n.names().flat_map(parts).collect();
        words.into_iter().for_each(|w| *files.entry(w).or_insert(0) += 1);
    }
    let usual: BTreeSet<String> = files.into_iter().filter(|w| w.1 as f32 > USUAL * s.corpus.files.len() as f32).map(|w| w.0).collect();
    (0..s.corpus.files.len()).into_par_iter().map(|f| speech(s, f, &usual)).collect()
}

fn speech<'a>(s: &Scene<'a>, file: usize, usual: &BTreeSet<String>) -> Speech<'a> {
    let c = s.corpus;
    let mut out = Speech::default();
    let naming = &s.links.namings[file];
    let own = naming.declared.iter().map(|d| (d.name.as_str(), d.line));
    // What an import brings in is somebody else's word.
    let mentioned = naming.mentions.iter().filter(|m| !m.1.brought).map(|(n, m)| (n.as_str(), m.line));
    // Words this collection has types for, that elsewhere are machine words.
    let mut claimed: Vec<(usize, u32, &str, u32)> = vec![];
    for (name, line) in own.chain(mentioned) {
        for part in parts(name) {
            let Some(&t) = c.vocab.index.get(&part) else { continue };
            let category = c.category_of(&part);
            let spoken = if c.vocab.is_business(&part) {
                &mut out.business
            } else if let Some(m) = c.dict.matters.iter().position(|m| Some(m.category) == category && !usual.contains(&part) && !is_usual(s, &part)) {
                out.matters.entry(m).or_default()
            } else {
                let of = c.dict.matters.iter().position(|m| m.proofs.contains(&part.as_str()));
                claimed.extend(of.filter(|_| !usual.contains(&part)).map(|m| (m, t, name, line)));
                continue;
            };
            spoken.0.insert(t);
            spoken.1.entry(name).or_insert(line);
        }
    }
    out.hinted = out.matters.iter().filter(|(_, x)| x.0.len() >= WORDS && x.1.len() >= NAMES).map(|(m, _)| *m).collect();
    let proves = |m: usize, t: &u32| c.dict.matters[m].proofs.contains(&c.vocab.terms[*t as usize].as_str());
    out.matters.retain(|&m, x| x.0.iter().any(|t| proves(m, t)));
    // `Storage` may be anything's; beside `sql` it is what it is elsewhere.
    for (m, t, name, line) in claimed {
        if let Some(x) = out.matters.get_mut(&m) {
            x.0.insert(t);
            x.1.entry(name).or_insert(line);
        }
    }
    out.touched = out.matters.clone();
    out.matters.retain(|_, x| x.0.len() >= WORDS && x.1.len() >= NAMES && x.1.keys().filter(|n| c.dict.names_a_deed(n)).count() >= DEEDS);
    out
}

/// Is this word no sign of a machine matter here?
fn is_usual(s: &Scene, word: &str) -> bool {
    let usage = &s.corpus.usage;
    usage.subjects.contains(word) || usage.roles.contains(word)
}
