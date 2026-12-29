//! The same decision taken in several places. `order.status == "paid" &&
//! !order.refunded` is a rule about orders: written out wherever it is needed,
//! it has to be found and changed in all of them. Whatever the order goes by
//! in each place, it is the same decision when the same fields of the same
//! type are weighed the same way.

use crate::settled::is_settled;
use crate::{Modules, Note, Quality};
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

/// Functions that take a decision of two or more parts before it is worth a
/// note, and the same for one that is a single comparison.
const COMPOUND: usize = 3;
const SINGLE: usize = 6;

/// A field that says which case of a type this is: comparing it is how the
/// language tells them apart.
const CASES: &[&str] = &["type", "kind", "tag", "_tag", "__typename", "ok", "success", "name", "id"];

struct Decision {
    /// How it reads, the same wherever it is taken.
    says: String,
    /// The type it is about.
    about: Place,
    parts: usize,
}

pub fn notes(model: &Model, modules: &Modules) -> Vec<Note> {
    let found: Vec<(Decision, Place)> = (0..model.units.len() as u32).into_par_iter().flat_map_iter(|file| {
        let unit = &model.units[file as usize];
        let weighs = unit.nodes.iter().enumerate().filter(|(_, n)| n.kind == Kind::Weigh);
        weighs.filter_map(move |(node, _)| {
            let place = Place { file, node: node as u32 };
            Some((decision(model, place).filter(|_| !is_settled(model, place))?, place))
        }).collect::<Vec<_>>()
    }).collect();
    // By the type too: two may have fields of the same name.
    let mut same: BTreeMap<(Place, String), (usize, Vec<Place>)> = BTreeMap::new();
    for (d, at) in found {
        same.entry((d.about, d.says)).or_insert((d.parts, vec![])).1.push(at);
    }
    let takers = |at: &[Place]| at.iter().map(|p| model.owner(*p)).collect::<BTreeSet<_>>();
    let mut worth: Vec<(Place, String, usize, Vec<Place>, BTreeSet<Place>)> = same.into_iter().filter_map(|((about, says), (parts, at))| {
        let by = takers(&at);
        let files = by.iter().map(|p| p.file).collect::<BTreeSet<_>>().len();
        let enough = if parts > 1 { COMPOUND } else { SINGLE };
        (by.len() >= enough && files >= enough.min(4) - 1).then_some((about, says, parts, at, by))
    }).collect();
    // The whole decision, not each part of it as well.
    worth.sort_by_key(|(_, _, parts, at, _)| (std::cmp::Reverse(*parts), std::cmp::Reverse(at.len())));
    let mut told: Vec<(Place, BTreeSet<Place>)> = vec![];
    worth.into_iter().filter_map(|(about, says, parts, at, by)| {
        if told.iter().any(|(a, t)| *a == about && by.difference(t).count() * 2 <= by.len()) {
            return None;
        }
        told.push((about, by.clone()));
        let places = by.iter().map(|p| modules.of[p.file as usize]).collect::<BTreeSet<_>>().len();
        let name = model.name(about);
        let page = crate::Page {
            name: name.to_string(),
            says: format!("{says} of {name} is checked in {} functions.", by.len()),
            why: format!("Across {}. Changing the rule means finding every copy.", crate::folders(places)),
            hint: format!("Name it once, next to {name}."),
        };
        Some(Note {
            page,
            kind: "one decision in many places",
            quality: Quality::Cohesion,
            says: format!("`{says}` of `{name}` is decided in {} functions, in {}", by.len(), crate::modules(places)),
            why: "It is one rule, written out each time: change it, and every place has to be found.",
            hint: format!("Name it once, next to `{name}`, and ask for it by that name."),
            weight: by.len() as f32 * parts as f32 * (places as f32).sqrt(),
            at,
        })
    }).collect()
}

/// `None` when any part of it is not known, or it is no decision about data.
fn decision(model: &Model, at: Place) -> Option<Decision> {
    let mut about = BTreeSet::new();
    let (says, parts) = read(model, at, &mut about)?;
    let sign = model.name(at);
    let decides = matches!(sign, "&&" | "||" | "==" | "!=" | "<" | "<=" | ">" | ">=");
    (decides && parts > 0 && about.len() == 1).then(|| Decision { says, about: about.into_iter().next().unwrap_or(at), parts })
}

/// How a weighing reads, and how many questions about fields it asks.
fn read(model: &Model, at: Place, about: &mut BTreeSet<Place>) -> Option<(String, usize)> {
    let unit = &model.units[at.file as usize];
    let here = |node| at.beside(node);
    match model.kind(at) {
        Kind::Value => Some((model.name(at).to_string(), 0)),
        Kind::Access => {
            let to = model.meaning(at)?;
            let is_part = matches!(model.kind(to), Kind::Field | Kind::Variant);
            if !is_part { return None }
            if model.kind(to) == Kind::Variant {
                return Some((format!("{}.{}", model.name(model.owner(to)), model.name(to)), 0));
            }
            about.insert(model.owner(to));
            Some((model.name(to).to_string(), usize::from(!CASES.contains(&model.name(to)))))
        }
        Kind::Name => {
            let to = model.meaning(at)?;
            match model.kind(to) {
                Kind::Constant => Some((model.name(to).to_string(), 0)),
                Kind::Variant => Some((format!("{}.{}", model.name(model.owner(to)), model.name(to)), 0)),
                _ => None,
            }
        }
        Kind::Weigh => {
            let sign = model.name(at);
            let mut inside = vec![];
            for c in unit.children(at.node) {
                inside.push(read(model, here(c), about)?);
            }
            let is_logic = matches!(sign, "&&" | "||");
            let is_value = |c| model.kind(here(c)) == Kind::Value;
            // `host || ""` gives a default, `a.id == b.id` joins, and what kind
            // of value something is, is the language's business.
            let is_default = matches!(sign, "&&" | "||" | "??") && unit.children(at.node).any(is_value);
            let joins = inside.len() == 2 && inside[0].0 == inside[1].0;
            if is_default || joins || sign.starts_with(char::is_alphabetic) {
                return None;
            }
            // `x != null` and `n == 0` ask whether there is any, which says little.
            let is_there = !is_logic && inside.iter().any(|(s, _)| matches!(s.as_str(), "0" | "null" | "nil" | "None" | "undefined" | "\"\"" | ""));
            let asked = inside.iter().map(|(_, n)| n);
            let parts = if is_there { 0 } else if is_logic { asked.sum() } else { *asked.max()? };
            if matches!(sign, "&&" | "||" | "==" | "!=" | "+" | "*") {
                inside.sort_by_key(|(s, n)| (std::cmp::Reverse(*n), s.clone()));
            }
            let says: Vec<String> = inside.into_iter().map(|(s, _)| s).collect();
            Some((if says.len() == 1 { format!("{sign}{}", says[0]) } else { says.join(&format!(" {sign} ")) }, parts))
        }
        _ => None,
    }
}
