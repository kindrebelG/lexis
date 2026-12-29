//! Diagnosis: candidate contexts that had to beat chance, compared with where
//! the files really are, and the checks that follow.

pub mod checks;
pub mod duties;
pub mod grouping;
pub mod layout;
mod placement;
pub mod sampling;
pub mod support;
mod tangle;

use crate::core::corpus::Corpus;
use crate::ports::SimilarityEngine;
use checks::{Check, Scene};
use grouping::{Grouping, Rules};
use layout::Layout;

/// How much the evidence carries. An ordering, not a probability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Strength {
    Weak,
    Moderate,
    Strong,
}

impl Strength {
    pub fn factor(self) -> f32 {
        match self {
            Strength::Weak => 0.4,
            Strength::Moderate => 0.7,
            Strength::Strong => 1.0,
        }
    }
}

pub struct Diagnosis {
    /// Read blindly: its file paths are numbers.
    pub corpus: Corpus,
    /// The real path of each file.
    pub paths: Vec<String>,
    pub grouping: Grouping,
    /// Per context.
    pub strength: Vec<Strength>,
    pub layout: Layout,
    /// Most urgent first.
    pub checks: Vec<Check>,
}

/// A diagnosis with the name of what was diagnosed.
pub struct Examined {
    pub name: String,
    /// Whether the collection brought its own dictionary.
    pub hints: bool,
    pub diagnosis: Diagnosis,
}

/// `roles` are the words that name a place where infrastructure is expected.
pub fn diagnose(corpus: Corpus, paths: Vec<String>, engine: &dyn SimilarityEngine, rules: &Rules, roles: &[&str]) -> Diagnosis {
    let grouping = grouping::group(&corpus, engine, rules);
    // Only from here on does anything see a path.
    let layout = layout::compare(&paths, &grouping.contexts.file_ctx);
    let strength: Vec<Strength> = (0..grouping.contexts.contexts.len()).map(|k| strength(&grouping, k)).collect();
    let checks = checks::run(&Scene { corpus: &corpus, paths: &paths, grouping: &grouping, layout: &layout, strength: &strength, roles });
    Diagnosis { corpus, paths, grouping, strength, layout, checks }
}

/// How often a context's files stayed together when others were left out.
pub fn stability(g: &Grouping, context: usize) -> f32 {
    let files = &g.contexts.contexts[context].files;
    files.iter().filter_map(|&f| g.settled[f]).sum::<f32>() / files.len().max(1) as f32
}

fn strength(g: &Grouping, context: usize) -> Strength {
    let (excess, stability) = (g.boundaries[context].support.excess(), stability(g, context));
    if excess >= 0.2 && stability >= 0.9 && g.contexts.contexts[context].files.len() >= 5 {
        Strength::Strong
    } else if excess >= 0.1 && stability >= 0.75 {
        Strength::Moderate
    } else {
        Strength::Weak
    }
}
