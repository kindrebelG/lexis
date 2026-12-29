//! Hand-labelled words and files, and how well the classifier agrees with
//! the words.

use crate::core::vocabulary::dictionary::Layer;
use std::collections::HashMap;

/// What a word is judged to be: a layer, or `None` when it carries no signal.
pub type Verdict = Option<Layer>;

/// One labelled word: `term<TAB>D|G|T|B<TAB>origin`.
pub struct Label<'a> {
    pub term: &'a str,
    pub truth: Verdict,
    /// The repository the word was sampled from.
    pub origin: &'a str,
}

/// Parse a gold set. Words marked `?` are ambiguous and left out.
pub fn parse(text: &str) -> Vec<Label<'_>> {
    text.lines()
        .filter(|l| !l.starts_with('#') && !l.starts_with("term\t"))
        .filter_map(|l| {
            let mut cols = l.split('\t');
            let (term, code) = (cols.next()?, cols.next()?);
            let truth = match code {
                "D" => Some(Layer::Domain),
                "G" => Some(Layer::Generic),
                "T" => Some(Layer::Technical),
                "B" => None,
                _ => return None,
            };
            Some(Label { term, truth, origin: cols.next().unwrap_or("") })
        })
        .collect()
}

/// Parse the true class of each file: `path<TAB>class` lines.
pub fn parse_files(text: &str) -> HashMap<&str, &str> {
    let rows = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    rows.filter_map(|l| l.split_once('\t')).collect()
}

pub struct Miss {
    pub term: String,
    pub origin: String,
    pub truth: Verdict,
    pub got: Verdict,
}

/// Verdicts tallied as `[truth][got]`, in `VERDICTS` order.
#[derive(Default)]
pub struct Confusion {
    pub cells: [[usize; 4]; 4],
    pub misses: Vec<Miss>,
}

pub const VERDICTS: [Verdict; 4] = [Some(Layer::Domain), Some(Layer::Generic), Some(Layer::Technical), None];

fn position(v: Verdict) -> usize {
    v.map_or(3, Layer::idx)
}

impl Confusion {
    pub fn record(&mut self, label: &Label, got: Verdict) {
        self.cells[position(label.truth)][position(got)] += 1;
        if label.truth != got {
            self.misses.push(Miss { term: label.term.into(), origin: label.origin.into(), truth: label.truth, got });
        }
    }

    pub fn total(&self) -> usize {
        self.cells.iter().flatten().sum()
    }

    pub fn right(&self) -> usize {
        (0..4).map(|i| self.cells[i][i]).sum()
    }

    pub fn accuracy(&self) -> f64 {
        share(self.right(), self.total())
    }

    /// Of the words called `layer`, how many really are.
    pub fn precision(&self, layer: Layer) -> f64 {
        let i = layer.idx();
        share(self.cells[i][i], (0..4).map(|truth| self.cells[truth][i]).sum())
    }

    /// Of the words that are `layer`, how many were found.
    pub fn recall(&self, layer: Layer) -> f64 {
        let i = layer.idx();
        share(self.cells[i][i], self.cells[i].iter().sum())
    }
}

fn share(part: usize, whole: usize) -> f64 {
    part as f64 / whole.max(1) as f64
}
