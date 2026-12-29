//! Reading: from raw text to one document's weighted vocabulary.

pub mod admission;
pub mod imports;
pub mod language;
pub mod naming;
pub mod profile;
pub mod scanner;
pub mod strict;

use crate::core::vocabulary::words::{alpha_runs, singular, split_ident};
use language::Lang;
use std::collections::BTreeSet;

/// The distinct canonical words of one document (lowercase, singular).
pub fn distinct_words(text: &str, lang: &Lang) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    scanner::scan(text, lang, |ident, _, _| {
        let mut parts: Vec<&str> = Vec::new();
        split_ident(ident, &mut parts);
        for p in &parts {
            let lower = p.to_ascii_lowercase();
            for run in alpha_runs(&lower) {
                if run.len() >= 3 && run.len() <= 24 {
                    out.insert(singular(run).into_owned());
                }
            }
        }
    });
    out
}
