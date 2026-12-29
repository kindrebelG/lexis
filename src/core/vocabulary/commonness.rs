//! How common each word is in third-party library code. Library code is
//! overwhelmingly infrastructure, so a word that is common there and not
//! unusually concentrated in the analysed repo is evidence against it being
//! business vocabulary.

use std::collections::{BTreeSet, HashMap};

/// Word -> parts per million of library files that contain it.
#[derive(Clone, Default)]
pub struct Background {
    ppm: HashMap<String, u32>,
}

impl Background {
    /// Parse `word<TAB>ppm` lines (`#` comments allowed).
    pub fn parse(text: &str) -> Self {
        let ppm = text
            .lines()
            .filter(|l| !l.starts_with('#'))
            .filter_map(|l| {
                let (w, n) = l.split_once('\t')?;
                Some((w.to_string(), n.trim().parse().ok()?))
            })
            .collect();
        Background { ppm }
    }

    pub fn ppm(&self, word: &str) -> u32 {
        self.ppm.get(word).copied().unwrap_or(0)
    }

    pub fn is_empty(&self) -> bool {
        self.ppm.is_empty()
    }
}

/// Languages need at least this many documents for a rate to mean anything.
const MIN_DOCUMENTS: usize = 2000;

/// Counts, per language, how many documents contain each word.
#[derive(Default)]
pub struct Census {
    languages: HashMap<&'static str, (usize, HashMap<String, u32>)>,
}

impl Census {
    pub fn record(&mut self, language: &'static str, words: BTreeSet<String>) {
        let (documents, counts) = self.languages.entry(language).or_default();
        *documents += 1;
        for w in words {
            *counts.entry(w).or_insert(0) += 1;
        }
    }

    fn counted(&self) -> impl Iterator<Item = (&&'static str, &(usize, HashMap<String, u32>))> {
        self.languages.iter().filter(|(_, (documents, _))| *documents >= MIN_DOCUMENTS)
    }

    /// `language:documents` for every language that counted.
    fn summary(&self) -> Vec<String> {
        let mut v: Vec<String> = self.counted().map(|(l, (n, _))| format!("{l}:{n}")).collect();
        v.sort();
        v
    }

    /// The word list that `Background::parse` reads, and how many words are
    /// in it.
    pub fn background(&self, min_ppm: u32) -> (String, usize) {
        let mut text = format!(
            "# lexis background: word -> ppm of library files containing it (max over languages)\n# corpus: {}\n",
            self.summary().join(" ")
        );
        let rates = self.rates(min_ppm);
        for (word, ppm) in &rates {
            text.push_str(&format!("{word}\t{ppm}\n"));
        }
        (text, rates.len())
    }

    /// Each word's highest rate over the languages, most common first.
    fn rates(&self, min_ppm: u32) -> Vec<(String, u32)> {
        let mut best: HashMap<&str, u32> = HashMap::new();
        for (_, (documents, counts)) in self.counted() {
            for (w, n) in counts {
                let ppm = (*n as u64 * 1_000_000 / *documents as u64) as u32;
                let e = best.entry(w).or_insert(0);
                *e = (*e).max(ppm);
            }
        }
        let mut rates: Vec<(String, u32)> = best.into_iter().filter(|(_, p)| *p >= min_ppm).map(|(w, p)| (w.to_string(), p)).collect();
        rates.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        rates
    }
}
