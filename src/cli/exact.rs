//! What the syntax trees know for certain, for the audit and the review, which
//! otherwise link by names: who uses whom, and on which line.

use super::model::{Words, LANGUAGES};
use super::wiring::dictionary;
use lexis::adapters::checkout::Checkout;
use lexis::application::audit::{Known, Trees};
use lexis::core::audit::{Claim, Exhibit, Kind};
use lexis_insight::{insight, Note};
use lexis_model::{Model, Place};
use lexis_tree::Kind as Node;
use std::collections::BTreeMap;
use std::path::Path;

pub fn exact(path: &Path, tests: bool) -> Trees {
    let (files, sources) = Checkout::open(path, tests);
    let model = Model::read(sources, &files, LANGUAGES);
    let Ok(dict) = dictionary(&[]) else { return known(&model) };
    Trees { claims: claims(&model, &insight(&model, &Words(dict)).notes), ..known(&model) }
}

/// What the trees say about the design, as claims of the audit.
fn claims(model: &Model, notes: &[Note]) -> Vec<Claim> {
    notes.iter().enumerate().map(|(i, n)| {
        let at = |p: &Place| Exhibit { text: model.name(*p).to_string(), at: Some((model.paths[p.file as usize].clone(), model.line(*p))) };
        let twice = n.kind == "one type written twice";
        Claim {
            kind: if twice { Kind::WrittenTwice } else { Kind::Repeated },
            subject: if twice { n.at.iter().map(|p| model.name(*p)).collect::<Vec<_>>().join(" and ") } else { model.paths[n.at[0].file as usize].clone() },
            says: if twice { format!("hold much the same: {}", n.says) } else { n.says.clone() },
            exhibits: n.at.iter().map(at).collect(),
            action: n.hint.clone(),
            // They come in order, and after what names tell.
            weight: 1.0 / (i + 1) as f32,
            thin: true,
        }
    }).collect()
}

pub fn known(model: &Model) -> Trees {
    let mut found: BTreeMap<(u32, u32), Known> = BTreeMap::new();
    // Reading a field of a value somebody hands over is no dependency on the
    // file its type is from: only what a file offers by itself counts.
    let offered = |p: Place| model.kind(p).is_definition() && model.around(p).all(|a| model.kind(a) == Node::Space);
    for l in model.links.iter().filter(|l| l.from.file != l.to.file && offered(l.to)) {
        let name = model.name(l.to);
        if name.is_empty() {
            continue;
        }
        let place = |file: u32| model.paths[file as usize].clone();
        let known = found.entry((l.from.file, l.to.file)).or_insert_with(|| Known { user: place(l.from.file), used: place(l.to.file), line: model.line(l.from), names: vec![], only_types: true });
        known.line = known.line.min(model.line(l.from));
        known.only_types &= matches!(model.kind(l.to), Node::Contract | Node::Alias);
        if !known.names.iter().any(|n| n == name) {
            known.names.push(name.into());
        }
    }
    let path = |file: u32| model.paths[file as usize].clone();
    let imports = model.asked.iter().filter_map(|a| Some((path(a.file), path(a.at?)))).collect();
    Trees { read: model.paths.clone(), links: found.into_values().collect(), imports, claims: vec![] }
}
