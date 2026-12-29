//! Everything one analysis found.

use crate::core::abstraction::Abstraction;
use crate::core::contexts::Contexts;
use crate::core::corpus::Corpus;
use crate::core::semantic_map::MapTerm;

pub struct Analysis {
    /// Display name and location of the analysed collection.
    pub name: String,
    pub location: String,
    pub corpus: Corpus,
    pub contexts: Contexts,
    pub abstraction: Abstraction,
    pub map: Vec<MapTerm>,
    /// The similarity engine used, and whether it ran on an accelerator.
    pub engine: String,
    pub accelerated: bool,
    /// Milliseconds per stage.
    pub timings: Vec<(String, f64)>,
}
