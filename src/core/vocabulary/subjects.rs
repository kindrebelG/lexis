//! What a collection is about, read from how it builds names. In a compound
//! the last word says what kind of thing it is and the first what it is
//! about: `EntityId`, `EntityStore` and `EntityQuery` are about entities,
//! while `RenderOptions` and `AudioOptions` are not about options. A word
//! that leads many different compounds is a subject here, whatever it is
//! elsewhere; one that mostly ends them is a role.

use crate::core::vocabulary::words::{singular, split_ident};
use std::collections::{BTreeSet, HashMap, HashSet};

/// A subject leads at least this many different kinds of compound...
const KINDS: usize = 5;
/// ...and this share of all compounds it leads or ends.
const LEADS: f32 = 0.7;

#[derive(Default)]
pub struct Compounds {
    /// Word -> what the compounds it leads are, and what those it ends are about.
    uses: HashMap<String, (BTreeSet<String>, BTreeSet<String>)>,
}

impl Compounds {
    /// `name` is the name of a declared type.
    pub fn read(&mut self, name: &str) {
        let mut parts = vec![];
        split_ident(name, &mut parts);
        let words: Vec<String> = parts.iter().map(|p| singular(&p.to_ascii_lowercase()).into_owned()).collect();
        let [first, .., last] = words.as_slice() else { return };
        self.uses.entry(first.clone()).or_default().0.insert(last.clone());
        self.uses.entry(last.clone()).or_default().1.insert(first.clone());
    }

    /// Words that mostly end compounds: `MeshStorage` and `ShadowStorage` say
    /// nothing about a disk.
    pub fn roles(&self) -> HashSet<String> {
        let ends = |(led, ended): &(BTreeSet<String>, BTreeSet<String>)| ended.len() >= KINDS && ended.len() > led.len();
        self.uses.iter().filter(|(_, uses)| ends(uses)).map(|(w, _)| w.clone()).collect()
    }

    /// Words that lead compounds. `things` are words that also occur in the
    /// plural, so they name something that can be counted: `pending` and
    /// `typed` lead compounds too.
    pub fn subjects(&self, things: &HashSet<&str>) -> HashSet<String> {
        let leads = |(led, ended): &(BTreeSet<String>, BTreeSet<String>)| led.len() >= KINDS && led.len() as f32 >= LEADS * (led.len() + ended.len()) as f32;
        self.uses.iter().filter(|(w, uses)| things.contains(w.as_str()) && leads(uses)).map(|(w, _)| w.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_leads_is_a_subject_and_what_ends_is_a_role() {
        let mut c = Compounds::default();
        for role in ["Id", "Store", "Query", "Handle", "Options", "Registry"] {
            for subject in ["Entity", "Typed", "World", "Camera", "Asset", "Mesh"] {
                c.read(&format!("{subject}{role}"));
            }
        }
        c.read("Plain");
        let found = c.subjects(&["entity", "world", "option", "plain"].into());
        assert!(c.roles().contains("option") && !c.roles().contains("entity"));
        assert_eq!(found, ["entity", "world"].map(String::from).into());
    }
}
