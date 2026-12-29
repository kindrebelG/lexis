//! How far each part of a repository can be worked on by itself: what it needs
//! from elsewhere, and what elsewhere relies on.

use crate::Modules;
use lexis_model::{Model, Place};
use std::collections::{BTreeMap, BTreeSet};

pub struct Part {
    pub name: String,
    pub lines: u32,
    /// Definitions elsewhere that it uses, each with the files here that do.
    pub needs: BTreeMap<Place, BTreeSet<u32>>,
    /// Definitions here that are used elsewhere, each with the parts that do.
    pub gives: BTreeMap<Place, BTreeSet<u32>>,
}

/// One for each module, in the same order.
pub struct Parts(pub Vec<Part>);

impl Parts {
    pub fn of(model: &Model, modules: &Modules) -> Self {
        let mut parts: Vec<Part> = modules.names.iter()
            .map(|n| Part { name: n.clone(), lines: 0, needs: BTreeMap::new(), gives: BTreeMap::new() }).collect();
        for (file, unit) in model.units.iter().enumerate() {
            parts[modules.of[file] as usize].lines += unit.nodes[0].lines.1;
        }
        for l in &model.links {
            let (user, owner) = (modules.of[l.from.file as usize], modules.of[l.to.file as usize]);
            if user != owner {
                parts[user as usize].needs.entry(l.to).or_default().insert(l.from.file);
                parts[owner as usize].gives.entry(l.to).or_default().insert(user);
            }
        }
        Parts(parts)
    }

    /// The parts it is linked to, whichever of the two uses the other.
    pub fn linked(&self, part: usize, modules: &Modules) -> BTreeSet<u32> {
        let p = &self.0[part];
        p.needs.keys().map(|d| modules.of[d.file as usize]).chain(p.gives.values().flatten().copied()).collect()
    }

    /// Every use of one part by another, by name: user, then used.
    pub fn uses(&self, modules: &Modules) -> BTreeSet<(&str, &str)> {
        self.0.iter().flat_map(|p| p.needs.keys().map(|d| (p.name.as_str(), self.0[modules.of[d.file as usize] as usize].name.as_str()))).collect()
    }
}

/// How many lines of definitions one has to read to know what it needs.
pub fn outside(model: &Model, part: &Part) -> u32 {
    part.needs.keys().filter(|d| d.node != 0).map(|d| {
        let (first, last) = model.units[d.file as usize].nodes[d.node as usize].lines;
        last + 1 - first
    }).sum()
}
