//! The review use case: two versions of a collection, and what the change
//! between them does to its boundaries.

use super::audit::{settle, Trees};
use super::intake::{read_corpus, read_names};
use crate::core::audit::change::{introduced, Review, Version};
use crate::core::audit::links::graph::Links;
use crate::core::corpus::Corpus;
use crate::core::reading::profile::Weights;
use crate::core::vocabulary::dictionary::Dict;
use crate::ports::{LanguageCatalog, SourceRepository};
use anyhow::Result;
use std::collections::BTreeSet;

fn read(source: &dyn SourceRepository, languages: &dyn LanguageCatalog, dict: Dict, trees: Trees) -> Result<(Corpus, Links)> {
    let weights = Weights { comment: 0.0, string: 0.0, ..Weights::default() };
    let corpus = read_corpus(source, languages, dict, &weights)?;
    let paths: Vec<String> = corpus.files.iter().map(|f| f.path.clone()).collect();
    let mut links = Links::between(&paths, read_names(source, languages, &corpus));
    settle(&mut links, &paths, trees);
    Ok((corpus, links))
}

/// `words` makes a dictionary for each version; `trees` is what is
/// certain of each.
pub fn run(before: &dyn SourceRepository, after: &dyn SourceRepository, languages: &dyn LanguageCatalog, words: &(dyn Fn() -> Result<Dict> + Sync), trees: [Trees; 2]) -> Result<Review> {
    let [was, is] = trees;
    let (old, new) = rayon::join(|| read(before, languages, words()?, was), || read(after, languages, words()?, is));
    let (old, new) = (old?, new?);
    let changed: BTreeSet<String> = new.0.files.iter().filter(|f| before.read(&f.path) != after.read(&f.path)).map(|f| f.path.clone()).collect();
    let findings = introduced(&Version { corpus: &old.0, links: &old.1 }, &Version { corpus: &new.0, links: &new.1 }, &changed, &words()?);
    Ok(Review { changed, findings })
}
