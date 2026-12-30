//! The review use case: two versions of a collection, and what the change
//! between them does to its boundaries.

use super::audit::{settle, Trees};
use super::intake::{read_corpus, read_names};
use crate::core::audit::change::{introduced, Review, Version};
use crate::core::audit::links::graph::Links;
use crate::core::audit::moves::{self, Document};
use crate::core::corpus::Corpus;
use crate::core::reading::profile::Weights;
use crate::core::vocabulary::dictionary::Dict;
use crate::ports::{LanguageCatalog, SourceRepository};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};

fn read(source: &dyn SourceRepository, languages: &dyn LanguageCatalog, dict: Dict, trees: Trees) -> Result<(Corpus, Links)> {
    let weights = Weights { comment: 0.0, string: 0.0, ..Weights::default() };
    let corpus = read_corpus(source, languages, dict, &weights)?;
    let paths: Vec<String> = corpus.files.iter().map(|f| f.path.clone()).collect();
    let mut links = Links::between(&paths, read_names(source, languages, &corpus));
    settle(&mut links, &paths, trees);
    Ok((corpus, links))
}

/// Files that went to another path, by the path they have now. What is left of
/// one may still be there, as a way to the new place.
fn moved(before: &dyn SourceRepository, after: &dyn SourceRepository, languages: &dyn LanguageCatalog, was: &Corpus, is: &Corpus) -> BTreeMap<String, String> {
    let texts = |source: &dyn SourceRepository, corpus: &Corpus, keep: &dyn Fn(&str) -> bool| -> Vec<(String, String)> {
        corpus.files.iter().filter(|f| keep(&f.path)).filter_map(|f| Some((f.path.clone(), source.read(&f.path)?))).collect()
    };
    let new = texts(after, is, &|p| before.read(p).is_none());
    if new.is_empty() {
        return BTreeMap::new();
    }
    let holds_nothing = |p: &str, text: &str| languages.language_of(p).is_some_and(|lang| moves::holds_nothing(&Document { path: p, text, lang }));
    // Gone, or emptied of what it held.
    let gone = texts(before, was, &|p| after.read(p).is_none_or(|now| holds_nothing(p, &now) && before.read(p).is_some_and(|then| !holds_nothing(p, &then))));
    moves::moved(&documents(&gone, languages), &documents(&new, languages))
}

fn documents<'a>(texts: &'a [(String, String)], languages: &dyn LanguageCatalog) -> Vec<Document<'a>> {
    texts.iter().filter_map(|(path, text)| Some(Document { path, text, lang: languages.language_of(path)? })).collect()
}

/// `words` makes a dictionary for each version; `trees` is what is
/// certain of each.
pub fn run(before: &dyn SourceRepository, after: &dyn SourceRepository, languages: &dyn LanguageCatalog, words: &(dyn Fn() -> Result<Dict> + Sync), trees: [Trees; 2]) -> Result<Review> {
    let [was, is] = trees;
    let (old, new) = rayon::join(|| read(before, languages, words()?, was), || read(after, languages, words()?, is));
    let (old, new) = (old?, new?);
    let changed: BTreeSet<String> = new.0.files.iter().filter(|f| before.read(&f.path) != after.read(&f.path)).map(|f| f.path.clone()).collect();
    let moved = moved(before, after, languages, &old.0, &new.0);
    let findings = introduced(&Version { corpus: &old.0, links: &old.1 }, &Version { corpus: &new.0, links: &new.1 }, &changed, &moved, &words()?);
    let mut moved: Vec<(String, String)> = moved.into_iter().map(|(to, from)| (from, to)).collect();
    moved.sort();
    Ok(Review { changed, moved, findings })
}
