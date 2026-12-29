//! What a collection names. Every declared name counts once, by the words in
//! it: `getOrderById` is a business name, whatever `get`, `by` and `id` are.
//! Local values are left out: `result` in a function names nothing for others.

use crate::core::corpus::{Corpus, FileStat};
use crate::core::vocabulary::words::split_ident;
use crate::core::vocabulary::dictionary::Layer;
use crate::core::vocabulary::words::singular;

/// How many declared names speak of what.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Named {
    pub business: u32,
    /// Business and machine in one name: `OrderCache`.
    pub both: u32,
    pub machine: u32,
    /// Neither: `result`, `getValue`.
    pub plain: u32,
}

pub fn of_files<'a>(c: &Corpus, files: impl Iterator<Item = &'a FileStat>) -> Named {
    let mut n = Named::default();
    // What comes before the first declaration has no name.
    for name in files.flat_map(|f| &f.segments).filter(|s| !s.local).map(|s| s.name.as_str()).filter(|n| !n.starts_with('(')) {
        let mut parts = vec![];
        split_ident(name, &mut parts);
        let speaks = |layer: Layer| {
            let of = |p: &str| c.vocab.index.get(singular(&p.to_ascii_lowercase()).as_ref()).map(|&t| c.vocab.layer[t as usize]);
            parts.iter().any(|p| of(p.as_ref()).is_some_and(|l| l == layer))
        };
        match (speaks(Layer::Domain), speaks(Layer::Technical)) {
            (true, true) => n.both += 1,
            (true, false) => n.business += 1,
            (false, true) => n.machine += 1,
            (false, false) => n.plain += 1,
        }
    }
    n
}
