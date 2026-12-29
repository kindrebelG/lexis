//! The audit use case: read words and names, link, and claim.

use super::intake::{read_corpus, read_names};
use crate::core::audit::named::{parse, Wanted};
use crate::core::audit::{self, Audit, Claim};
use crate::core::audit::links::graph::Links;
use crate::core::reading::profile::Weights;
use crate::core::vocabulary::dictionary::Dict;
use crate::ports::{LanguageCatalog, SourceRepository};
use anyhow::Result;

/// Contexts somebody has named, one a line, at the root of what is audited.
pub const NAMED_CONTEXTS: &str = ".lexis.contexts";

/// A link known from elsewhere.
pub struct Known {
    pub user: String,
    pub used: String,
    pub line: u32,
    pub names: Vec<String>,
    /// Nothing is taken that is there when the program runs.
    pub only_types: bool,
}

/// What syntax trees tell for certain.
#[derive(Default)]
pub struct Trees {
    /// The files they were read from.
    pub read: Vec<String>,
    pub links: Vec<Known>,
    /// (user, used) for every import that leads to a file. One that only hands
    /// things on uses nothing itself, but a guess that says so is right.
    pub imports: Vec<(String, String)>,
    pub claims: Vec<Claim>,
}

/// `known` may be empty: names alone are enough for most links. `whole` is
/// for readers who also want the contexts, which take the longest.
pub fn run(source: &dyn SourceRepository, languages: &dyn LanguageCatalog, dict: Dict, trees: Trees, known: Vec<Known>, whole: bool) -> Result<Audit> {
    // What a type says is in its own code, not in the comments around it.
    let weights = Weights { comment: 0.0, string: 0.0, ..Weights::default() };
    let corpus = read_corpus(source, languages, dict, &weights)?;
    let paths: Vec<String> = corpus.files.iter().map(|f| f.path.clone()).collect();
    let mut links = Links::between(&paths, read_names(source, languages, &corpus));
    let mut trees = trees;
    let claims = std::mem::take(&mut trees.claims);
    settle(&mut links, &paths, trees);
    add(&mut links, &paths, known);
    let mut found = audit::audit(source.name(), corpus, links, claims, whole);
    if let Some(text) = source.read(NAMED_CONTEXTS) {
        found.name_contexts(&named(&text, NAMED_CONTEXTS)?);
    }
    Ok(found)
}

/// Let the trees decide wherever they have read both sides.
pub(super) fn settle(links: &mut Links, paths: &[String], trees: Trees) {
    let place = |p: &String| paths.binary_search(p).ok();
    let read = trees.read.iter().filter_map(place).collect();
    let ends = trees.links.iter().map(|k| (&k.user, &k.used)).chain(trees.imports.iter().map(|(a, b)| (a, b)));
    let known = ends.filter_map(|(a, b)| Some((place(a)?, place(b)?))).collect();
    add(links, paths, trees.links);
    links.trust(&read, &known);
}

/// `paths` are sorted.
pub(super) fn add(links: &mut Links, paths: &[String], known: Vec<Known>) {
    let place = |p: &String| paths.binary_search(p).ok();
    links.add(known.into_iter().filter_map(|k| Some((place(&k.user)?, place(&k.used)?, k.line, k.names, k.only_types))));
}

pub fn named(text: &str, file: &str) -> Result<Vec<Wanted>> {
    parse(text).map_err(|e| anyhow::anyhow!("{file}: {e}"))
}
