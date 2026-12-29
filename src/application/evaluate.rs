//! Grading use cases: how good is lexis at classifying words, and at finding
//! contexts whose true partition is known?

use super::intake::read_corpus;
use crate::core::analysis::Analysis;
use crate::core::grading::agreement::{agreement, Agreement};
use crate::core::grading::gold::{Confusion, Label};
use crate::core::grading::partition::{score, Score};
use crate::core::reading::profile::Weights;
use crate::core::vocabulary::dictionary::{Dict, Layer};
use crate::ports::{LanguageCatalog, SourceRepository};
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Grade words one at a time, each knowing only the name of its origin.
pub fn grade_words(gold: &[Label], dictionary: &Dict) -> Confusion {
    let mut confusion = Confusion::default();
    for label in gold {
        let mut dict = dictionary.clone();
        dict.ignore_name(label.origin);
        let mut hits = vec![];
        dict.classify(label.term, &mut hits);
        confusion.record(label, hits.first().map(|(_, class)| dict.layer(*class)));
    }
    confusion
}

/// Grade words by the layer they really get when their origin is analysed.
pub fn grade_words_in_context(
    gold: &[Label],
    dictionary: &Dict,
    languages: &dyn LanguageCatalog,
    open: impl Fn(&str) -> Box<dyn SourceRepository>,
) -> Result<Confusion> {
    let mut layers: HashMap<&str, HashMap<String, Layer>> = HashMap::new();
    for origin in gold.iter().map(|l| l.origin).collect::<BTreeSet<_>>() {
        let vocab = read_corpus(open(origin).as_ref(), languages, dictionary.clone(), &Weights::default())?.vocab;
        layers.insert(origin, vocab.terms.into_iter().zip(vocab.layer).collect());
    }
    let mut confusion = Confusion::default();
    for label in gold {
        confusion.record(label, layers[label.origin].get(label.term).copied());
    }
    Ok(confusion)
}

/// Contexts compared with a truth that was written down outside the scanned
/// tree. Files the truth does not mention are left out and counted.
pub fn grade_against(analysis: &Analysis, truth: &HashMap<&str, &str>) -> (Score, usize) {
    let classes: Vec<&str> = truth.values().copied().collect::<BTreeSet<_>>().into_iter().collect();
    let files = analysis.corpus.files.iter().zip(&analysis.contexts.file_ctx);
    let (found, wanted): (Vec<Option<usize>>, Vec<usize>) = files
        .filter_map(|(f, found)| Some((*found, classes.binary_search(truth.get(f.path.as_str())?).ok()?)))
        .unzip();
    (score(&found, &wanted), analysis.corpus.files.len() - wanted.len())
}

/// Contexts compared with the partition given by leading path components.
/// Circular while path words are weighted: the profile has then already read
/// the answer. Use `grade_against` to measure discovery.
pub struct ContextGrade {
    pub classes: usize,
    pub agreement: Agreement,
    /// Per context: the true classes of its files, most common first.
    pub composition: Vec<Vec<(String, usize)>>,
}

pub fn grade_contexts(analysis: &Analysis, depth: usize) -> ContextGrade {
    let class_of: Vec<String> =
        analysis.corpus.files.iter().map(|f| f.path.split('/').take(depth).collect::<Vec<_>>().join("/")).collect();
    let classes: Vec<&String> = class_of.iter().collect::<BTreeSet<_>>().into_iter().collect();
    let truth: Vec<usize> = class_of.iter().map(|k| classes.binary_search(&k).expect("every class is listed")).collect();
    let composition = analysis
        .contexts
        .contexts
        .iter()
        .map(|context| {
            let mut tally: BTreeMap<&String, usize> = BTreeMap::new();
            for &f in &context.files {
                *tally.entry(&class_of[f]).or_insert(0) += 1;
            }
            let mut tally: Vec<(String, usize)> = tally.into_iter().map(|(k, n)| (k.clone(), n)).collect();
            tally.sort_by(|a, b| b.1.cmp(&a.1));
            tally
        })
        .collect();
    ContextGrade { classes: classes.len(), agreement: agreement(&analysis.contexts.file_ctx, &truth), composition }
}
