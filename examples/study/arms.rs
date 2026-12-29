//! The ways of partitioning documents that the study compares. Every arm sees
//! the same rendered documents and returns a group per document.

use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::lexicon::builtin;
use lexis::adapters::similarity::cpu::CpuSimilarity;
use lexis::adapters::sources::admission::SourcePolicy;
use lexis::adapters::sources::memory::MemorySource;
use lexis::application::analyze::{Analyzer, Settings};
use lexis::application::intake::{Ports};
use lexis::application::blind;
use lexis::core::contexts::{self, Params};
use lexis::core::diagnosis::grouping::{self, Answer, Rules};
use lexis::core::reading::profile::Weights;
use lexis::ports::SourceRepository;
use std::collections::HashMap;

pub type Texts = [(String, String)];
pub type Partition = Vec<Option<usize>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arm {
    /// lexis as it ships: code, comments, strings, imports and paths.
    Current,
    /// The same without path words. Imports still repeat the paths.
    PathFree,
    /// Without path words, imports and module qualifiers.
    LocationFree,
    /// Identifiers only, read blindly (`application::blind`).
    Strict,
    /// Clustering on path words alone.
    PathWords,
    /// No clustering: one group per directory.
    Directories,
    /// Trivial controls.
    Alone,
    Heap,
    /// The candidate: read like `Strict`, every boundary tested against
    /// chance. All in one when it proposes nothing.
    Proposed,
}

pub const ALL: &[Arm] = &[
    Arm::Current, Arm::PathFree, Arm::LocationFree, Arm::Strict, Arm::Proposed, Arm::PathWords, Arm::Directories, Arm::Alone, Arm::Heap,
];

impl Arm {
    pub fn name(self) -> &'static str {
        match self {
            Arm::Current => "current",
            Arm::PathFree => "path-free",
            Arm::LocationFree => "location-free",
            Arm::Strict => "strict",
            Arm::PathWords => "path-words",
            Arm::Directories => "directories",
            Arm::Alone => "each-alone",
            Arm::Heap => "all-in-one",
            Arm::Proposed => "proposed",
        }
    }

    pub fn partition(self, texts: &Texts) -> Partition {
        let plain = Weights::default();
        match self {
            Arm::Current => scan(texts, plain),
            Arm::PathFree => scan(texts, Weights { path: 0.0, ..plain }),
            Arm::LocationFree => scan(texts, Weights { path: 0.0, imports: 0.0, ..plain }),
            Arm::Strict => strict(texts),
            Arm::PathWords => scan(texts, Weights { code: 0.0, comment: 0.0, string: 0.0, ..plain }),
            Arm::Directories => directories(texts),
            Arm::Alone => (0..texts.len()).map(Some).collect(),
            Arm::Heap => vec![Some(0); texts.len()],
            Arm::Proposed => proposed(texts),
        }
    }
}

pub fn source(texts: &Texts) -> MemorySource {
    texts.iter().fold(MemorySource::new("case", SourcePolicy { include_tests: false }), |s, (p, t)| s.with(p, t))
}

/// Put groups found per path back in the order of the documents.
pub fn by_document<'a>(texts: &Texts, found: impl IntoIterator<Item = (&'a str, Option<usize>)>) -> Partition {
    let of: HashMap<&str, Option<usize>> = found.into_iter().collect();
    texts.iter().map(|(p, _)| of.get(p.as_str()).copied().flatten()).collect()
}

fn scan(texts: &Texts, weights: Weights) -> Partition {
    let source = source(texts);
    let ports = Ports { source: &source, languages: &BuiltinLanguages, similarity: &CpuSimilarity };
    // A channel can be so empty that no document is left to analyse.
    let Ok(a) = Analyzer::new(ports, builtin::dictionary(), Settings { weights, ..Settings::default() }).run() else {
        return vec![None; texts.len()];
    };
    by_document(texts, a.corpus.files.iter().zip(&a.contexts.file_ctx).map(|(f, c)| (f.path.as_str(), *c)))
}

fn strict(texts: &Texts) -> Partition {
    let source = source(texts);
    let paths = source.list().expect("memory lists");
    let read = blind::read(&source, &paths, &BuiltinLanguages, builtin::dictionary(), &Weights::IDENTIFIERS);
    let found = contexts::discover(&read.corpus, &CpuSimilarity, &Params::default(), None);
    by_document(texts, read.paths.iter().map(String::as_str).zip(found.file_ctx))
}

pub fn proposed(texts: &Texts) -> Partition {
    let source = source(texts);
    let paths = source.list().expect("memory lists");
    let read = blind::read(&source, &paths, &BuiltinLanguages, builtin::dictionary(), &Weights::IDENTIFIERS);
    let found = grouping::group(&read.corpus, &CpuSimilarity, &Rules::default());
    if found.answer != Answer::Candidates {
        return vec![Some(0); texts.len()];
    }
    by_document(texts, read.paths.iter().map(String::as_str).zip(found.contexts.file_ctx))
}

fn directories(texts: &Texts) -> Partition {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    texts
        .iter()
        .map(|(p, _)| {
            let n = ids.len();
            Some(*ids.entry(p.rsplit_once('/').map_or("", |x| x.0)).or_insert(n))
        })
        .collect()
}
