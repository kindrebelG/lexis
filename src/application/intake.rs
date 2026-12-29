//! What every use case starts with: the documents of a collection, read into
//! words and names.

use crate::core::corpus::{self, Corpus};
use crate::core::reading::naming::{self, Naming};
use crate::core::reading::profile::{profile, Profile, Weights};
use crate::core::vocabulary::dictionary::Dict;
use crate::ports::{LanguageCatalog, SimilarityEngine, SourceRepository};
use anyhow::{bail, Result};
use rayon::prelude::*;

/// Name of the optional per-repository dictionary.
pub const REPO_DICTIONARY: &str = ".lexis.dict";

/// The outside world, as one analysis needs it.
#[derive(Clone, Copy)]
pub struct Ports<'a> {
    pub source: &'a dyn SourceRepository,
    pub languages: &'a dyn LanguageCatalog,
    pub similarity: &'a dyn SimilarityEngine,
}

/// Profile every document of a collection into a corpus.
pub fn read_corpus(source: &dyn SourceRepository, languages: &dyn LanguageCatalog, mut dict: Dict, weights: &Weights) -> Result<Corpus> {
    dict.ignore_name(&source.name());
    if let Some(text) = source.read(REPO_DICTIONARY) {
        dict.merge_user(&text);
    }
    let paths = source.list()?;
    if paths.is_empty() {
        bail!("no source files found under {}", source.location());
    }
    let read = |path: &String| profile(path, &source.read(path)?, languages.language_of(path)?, &dict, weights);
    let profiles: Vec<Profile> = paths.par_iter().map(read).collect::<Vec<_>>().into_iter().flatten().collect();
    let skipped = paths.len() - profiles.len();
    Ok(corpus::assemble(profiles, skipped, dict))
}

/// What each document of a corpus declares and mentions.
pub fn read_names(source: &dyn SourceRepository, languages: &dyn LanguageCatalog, corpus: &Corpus) -> Vec<Naming> {
    let read = |path: &String| Some(naming::read(&source.read(path)?, languages.language_of(path)?));
    corpus.files.par_iter().map(|f| read(&f.path).unwrap_or_default()).collect()
}
