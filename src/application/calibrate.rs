//! Calibration use case: measure how common words are in library code.

use crate::core::vocabulary::commonness::Census;
use crate::ports::{LanguageCatalog, SourceRepository};
use anyhow::Result;
use rayon::prelude::*;

/// Add every readable document of `source` to the census. Returns how many
/// documents were listed.
pub fn survey(source: &dyn SourceRepository, languages: &dyn LanguageCatalog, census: &mut Census) -> Result<usize> {
    let paths = source.list()?;
    let read: Vec<_> = paths
        .par_iter()
        .filter_map(|p| {
            let lang = languages.language_of(p)?;
            Some((lang.name, crate::core::reading::distinct_words(&source.read(p)?, lang)))
        })
        .collect();
    for (lang, words) in read {
        census.record(lang, words);
    }
    Ok(paths.len())
}
