//! The parts a repository is divided into: its directories.

use lexis_model::Model;
use std::collections::BTreeMap;

pub struct Modules {
    /// Sorted paths.
    pub names: Vec<String>,
    /// The module of each file.
    pub of: Vec<u32>,
}

impl Modules {
    pub fn of(model: &Model) -> Self {
        let directory = |p: &str| p.rsplit_once('/').map_or(".", |(d, _)| d).to_string();
        let mut numbers: BTreeMap<String, u32> = model.paths.iter().map(|p| (directory(p), 0)).collect();
        numbers.values_mut().enumerate().for_each(|(i, n)| *n = i as u32);
        let of = model.paths.iter().map(|p| numbers[&directory(p)]).collect();
        Modules { names: numbers.into_keys().collect(), of }
    }

    pub fn name(&self, file: u32) -> &str {
        &self.names[self.of[file as usize] as usize]
    }
}
