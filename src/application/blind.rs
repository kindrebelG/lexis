//! Blind reading: a corpus that cannot know where its documents live. Paths,
//! the collection's name, comments, strings and imports are left out before
//! any word is inserted, and documents are ordered and named by what they
//! say. The real paths are kept aside, to be joined to the findings later.

use crate::core::corpus::{self, Corpus};
use crate::core::packet::{units, Unit};
use crate::core::reading::profile::{self, Profile, Weights};
use crate::core::reading::{admission, strict};
use crate::core::vocabulary::dictionary::Dict;
use crate::ports::{CodeCatalog, LanguageCatalog, SourceRepository};
use rayon::prelude::*;

pub struct Blind {
    pub corpus: Corpus,
    /// The path behind each file of the corpus, by file index.
    pub paths: Vec<String>,
}

/// Read `paths` of a collection blindly. The caller lists the documents, so
/// that failing to list them stays its own business.
pub fn read(source: &dyn SourceRepository, paths: &[String], languages: &dyn LanguageCatalog, dict: Dict, weights: &Weights) -> Blind {
    let weights = Weights { path: 0.0, ..*weights };
    let read = |path: &String| {
        let (text, lang) = (source.read(path)?, languages.language_of(path)?);
        admission::admits(&text, lang).then(|| (profile::read("", &text, lang, &dict, &weights), path.clone()))
    };
    let read: Vec<(Profile, String)> = paths.par_iter().filter_map(read).collect();
    let skipped = paths.len() - read.len();
    assemble(read, skipped, dict)
}

/// A collection as a packet may show it.
pub struct Code {
    pub blind: Blind,
    pub units: Vec<Unit>,
    /// Documents that were not used, and why. For the key only.
    pub left_out: Vec<(String, String)>,
}

/// Read nothing but the code of documents in which it can be told from the
/// rest. A document that cannot be told apart is left out as a whole, and
/// what is left out leaves no trace in the units.
pub fn read_code(source: &dyn SourceRepository, paths: &[String], languages: &dyn CodeCatalog, dict: Dict) -> Code {
    // How often a word occurs, not how prominently.
    let weights = Weights { declaration: 1.0, ..Weights::IDENTIFIERS };
    let read = |path: &String| -> Result<Profile, String> {
        let grammar = languages.grammar_of(path).ok_or("not a supported language")?;
        let text = source.read(path).ok_or("cannot be read")?;
        let bare = strict::code(&text, grammar).map_err(|why| format!("ambiguous: {why}"))?;
        let mut identifiers = vec![];
        strict::identifiers(&bare.code, |word, at| identifiers.push((at, word.len())));
        if admission::is_minified(&text, &identifiers) {
            return Err("minified".into());
        }
        Ok(profile::read_code(&text, bare, grammar.lang, &dict, &weights))
    };
    let (mut used, mut left_out) = (vec![], vec![]);
    for (path, profile) in paths.iter().zip(paths.par_iter().map(read).collect::<Vec<_>>()) {
        match profile {
            Ok(p) => used.push((p, path.clone())),
            Err(why) => left_out.push((path.clone(), why)),
        }
    }
    let blind = assemble(used, left_out.len(), dict);
    Code { units: units(&blind.corpus), blind, left_out }
}

fn assemble(mut read: Vec<(Profile, String)>, skipped: usize, dict: Dict) -> Blind {
    // Order by content. Paths only decide between documents that read the same.
    read.sort_by_cached_key(|(p, path)| (content(p), path.clone()));
    let (mut profiles, paths): (Vec<Profile>, Vec<String>) = read.into_iter().unzip();
    for (i, p) in profiles.iter_mut().enumerate() {
        p.path = format!("{i:08}");
    }
    Blind { corpus: corpus::assemble(profiles, skipped, dict), paths }
}

/// Everything clustering can see of a document, in a canonical order.
fn content(p: &Profile) -> Vec<(String, u32)> {
    let mut words: Vec<(String, u32)> = p.terms.iter().map(|(t, (_, w))| (t.clone(), w.to_bits())).collect();
    words.sort();
    words
}
