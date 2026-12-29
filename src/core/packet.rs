//! Anonymous packets: what files say, with nothing about where they are. For
//! asking a reader what a service does without showing its source.

use crate::core::corpus::Corpus;
use crate::core::fingerprint::fingerprint;

/// One file of a blind corpus, as (word, occurrences) in alphabetical order.
/// A declared name counts as often as any other occurrence.
pub struct Unit {
    /// Its number says nothing: units are ordered by a hash of their words.
    /// In alphabetical order, units about the same thing would be neighbours.
    pub id: String,
    pub words: Vec<(String, u32)>,
    /// The file behind it. For the key only.
    pub file: usize,
}

pub fn units(c: &Corpus) -> Vec<Unit> {
    let words = |file: usize| {
        let mut w: Vec<(String, u32)> = c.files[file].terms.iter().map(|&(t, n)| (c.vocab.terms[t as usize].clone(), n.round() as u32)).collect();
        w.sort();
        w
    };
    let hashed = |f| {
        let words = words(f);
        (fingerprint(&words.iter().map(|(w, n)| format!("{w} {n}
")).collect::<String>()), words, f)
    };
    let mut units: Vec<_> = (0..c.files.len()).map(hashed).filter(|u| !u.1.is_empty()).collect();
    units.sort();
    units.into_iter().enumerate().map(|(i, (_, words, file))| Unit { id: format!("U{:03}", i + 1), words, file }).collect()
}
