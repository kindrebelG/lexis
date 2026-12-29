//! What a context seems to do, read from the names of its functions: the
//! first word and the first business word after it (`chargeLateInvoice` ->
//! "charge invoice"). Names are a promise; the bodies are not interpreted.

use crate::core::corpus::Corpus;
use crate::core::vocabulary::dictionary::Layer;
use crate::core::vocabulary::words::split_ident;
use std::collections::BTreeMap;

pub struct Duty {
    pub verb: String,
    pub object: String,
    /// (file, line) of every function that says so.
    pub places: Vec<(usize, u32)>,
}

/// The duties of some files, most frequent first.
pub fn of(c: &Corpus, files: &[usize]) -> Vec<Duty> {
    let mut found: BTreeMap<(String, String), Vec<(usize, u32)>> = BTreeMap::new();
    for &f in files {
        for s in c.files[f].segments.iter().filter(|s| s.callable) {
            let mut parts = vec![];
            split_ident(&s.name, &mut parts);
            let Some((verb, rest)) = parts.split_first() else { continue };
            if let Some(object) = rest.iter().find_map(|w| business_word(c, w)) {
                found.entry((verb.to_ascii_lowercase(), object)).or_default().push((f, s.line));
            }
        }
    }
    let mut duties: Vec<Duty> = found.into_iter().map(|((verb, object), places)| Duty { verb, object, places }).collect();
    duties.sort_by(|a, b| b.places.len().cmp(&a.places.len()).then_with(|| (&a.object, &a.verb).cmp(&(&b.object, &b.verb))));
    duties
}

fn business_word(c: &Corpus, word: &str) -> Option<String> {
    let mut hits = vec![];
    c.dict.classify(&word.to_ascii_lowercase(), &mut hits);
    hits.into_iter().find(|(_, class)| c.dict.layer(*class) == Layer::Domain).map(|(term, _)| term)
}
