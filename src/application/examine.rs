//! The diagnosis use case: read blindly, group, and only then look at where
//! the files are.

use super::intake::{Ports, REPO_DICTIONARY};
use crate::application::blind;
use crate::core::diagnosis::grouping::Rules;
use crate::core::diagnosis::{diagnose, Examined};
use crate::core::reading::profile::Weights;
use crate::core::vocabulary::dictionary::Dict;
use anyhow::{bail, Result};

/// `roles` are the words that name a place where infrastructure is expected.
pub fn examine(ports: Ports, mut dict: Dict, rules: &Rules, roles: &[&str]) -> Result<Examined> {
    let Ports { source, languages, similarity } = ports;
    let hints = source.read(REPO_DICTIONARY);
    if let Some(text) = &hints {
        dict.merge_user(text);
    }
    let paths = source.list()?;
    if paths.is_empty() {
        bail!("no source files found under {}", source.location());
    }
    let read = blind::read(source, &paths, languages, dict, &Weights::IDENTIFIERS);
    let diagnosis = diagnose(read.corpus, read.paths, similarity, rules, roles);
    Ok(Examined { name: source.name(), hints: hints.is_some(), diagnosis })
}
