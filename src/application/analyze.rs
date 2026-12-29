//! The main use case: read a collection of source and analyse it.

use super::intake::{read_corpus, read_names, Ports};
use crate::core::analysis::Analysis;
use crate::core::reading::profile::Weights;
use crate::core::contexts::space::embedding::Embeddings;
use crate::core::vocabulary::dictionary::Dict;
use crate::core::{abstraction, contexts, semantic_map};
use anyhow::Result;
use std::time::Instant;

pub struct Settings {
    /// Occurrence weights used when profiling documents.
    pub weights: Weights,
    /// Context discovery parameters.
    pub contexts: contexts::Params,
    /// Domain and technical terms placed on the semantic map.
    pub map_terms: (usize, usize),
}

impl Default for Settings {
    fn default() -> Self {
        Settings { weights: Weights::default(), contexts: contexts::Params::default(), map_terms: (140, 50) }
    }
}

pub struct Analyzer<'a> {
    ports: Ports<'a>,
    dictionary: Dict,
    settings: Settings,
    embeddings: Option<&'a Embeddings>,
    division: Option<Vec<Vec<String>>>,
}

impl<'a> Analyzer<'a> {
    pub fn new(ports: Ports<'a>, dictionary: Dict, settings: Settings) -> Self {
        Analyzer { ports, dictionary, settings, embeddings: None, division: None }
    }

    /// Word embeddings for context discovery (optional).
    pub fn with_embeddings(mut self, e: Option<&'a Embeddings>) -> Self {
        self.embeddings = e;
        self
    }

    /// Contexts found by other means, as the paths in each: they are described
    /// here, not searched for.
    pub fn with_division(mut self, division: Vec<Vec<String>>) -> Self {
        self.division = Some(division);
        self
    }

    pub fn run(self) -> Result<Analysis> {
        let engine = self.ports.similarity;
        let mut watch = Stopwatch::start();

        let Ports { source, languages, .. } = self.ports;
        let corpus = read_corpus(source, languages, self.dictionary, &self.settings.weights)?;
        watch.lap("lex+classify");
        let contexts = match &self.division {
            Some(division) => contexts::given(&corpus, division, &self.settings.contexts),
            None => contexts::discover(&corpus, engine, &self.settings.contexts, self.embeddings),
        };
        watch.lap("contexts");
        let (business, technical) = self.settings.map_terms;
        let map = semantic_map::build(&corpus, &contexts, engine, business, technical);
        watch.lap("map");
        let abstraction = abstraction::measure(&corpus, &read_names(source, languages, &corpus));
        watch.lap("names");

        Ok(Analysis {
            name: source.name(),
            location: source.location(),
            abstraction,
            engine: engine.describe(),
            accelerated: engine.accelerated() && contexts.placed > 0,
            timings: watch.laps,
            corpus,
            contexts,
            map,
        })
    }
}

struct Stopwatch {
    since: Instant,
    laps: Vec<(String, f64)>,
}

impl Stopwatch {
    fn start() -> Self {
        Stopwatch { since: Instant::now(), laps: vec![] }
    }

    fn lap(&mut self, name: &str) {
        self.laps.push((name.to_string(), self.since.elapsed().as_secs_f64() * 1000.0));
        self.since = Instant::now();
    }
}
