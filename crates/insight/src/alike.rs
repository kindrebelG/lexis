//! One type written down more than once: the same fields under another name or
//! in another place. Fields that many types have say little; a field that only
//! these two have says a lot. A type that two languages have to agree on is
//! left alone: neither can use the other's.

use crate::settled::is_settled;
use crate::{Note, Quality};
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Fields both must have.
const SHARED: usize = 6;
/// Share of all their fields, by what each says, that both must have.
const ALIKE: f32 = 0.75;
/// A field more types have than this brings no two together.
const COMMON: usize = 40;

/// With more look-alikes than this, the form is meant to be repeated.
const FAMILY: usize = 2;

struct Shape {
    at: Place,
    fields: BTreeSet<String>,
}

pub fn notes(model: &Model) -> Vec<Note> {
    let shapes = shapes(model);
    let mut having: HashMap<&str, Vec<usize>> = HashMap::new();
    for (i, s) in shapes.iter().enumerate() {
        s.fields.iter().for_each(|f| having.entry(f).or_default().push(i));
    }
    let says = |f: &str| (shapes.len() as f32 / having[f].len() as f32).ln_1p();
    let uses: BTreeSet<(Place, Place)> = model.links.iter().filter(|l| is_type(model.kind(l.to))).map(|l| (model.owner(l.from), l.to)).collect();
    let mut found = vec![];
    for (i, a) in shapes.iter().enumerate() {
        let mut shared: BTreeMap<usize, usize> = BTreeMap::new();
        for f in a.fields.iter().filter(|f| having[f.as_str()].len() <= COMMON) {
            having[f.as_str()].iter().filter(|j| **j > i).for_each(|j| *shared.entry(*j).or_default() += 1);
        }
        for (j, _) in shared {
            let b = &shapes[j];
            let both: Vec<&String> = a.fields.intersection(&b.fields).collect();
            let of_both: f32 = both.iter().map(|f| says(f)).sum();
            let alike = of_both / a.fields.union(&b.fields).map(|f| says(f)).sum::<f32>();
            let is_apart = a.at.file != b.at.file && language(&model.paths[a.at.file as usize]) == language(&model.paths[b.at.file as usize]) && !uses.contains(&(a.at, b.at)) && !uses.contains(&(b.at, a.at));
            if both.len() < SHARED || alike < ALIKE || !is_apart || is_version_of(&model.paths[a.at.file as usize], &model.paths[b.at.file as usize]) {
                continue;
            }
            found.push(Note {
                kind: "one type written twice",
                quality: Quality::Cohesion,
                says: format!("`{}` and `{}` have {} fields in common, of {} and {}", model.name(a.at), model.name(b.at), both.len(), a.fields.len(), b.fields.len()),
                why: "What is true of one has to be kept true of the other by hand.",
                hint: "If they mean the same thing, keep one and use it in both places. If one is what goes over the wire, say so where it is defined.".into(),
                weight: of_both * alike,
                at: vec![a.at, b.at],
                page: crate::Page {
                    name: model.name(a.at).to_string(),
                    says: format!("{} and {} share {} fields.", model.name(a.at), model.name(b.at), both.len()),
                    why: format!("They have {} and {} fields. A change to one may be needed in the other.", a.fields.len(), b.fields.len()),
                    hint: "If they mean one thing, keep one. If one is the wire format, say so.".into(),
                },
            });
        }
    }
    // Each other's nearest, and in no family of look-alikes.
    let mut near: HashMap<Place, (usize, f32)> = HashMap::new();
    for n in &found {
        for p in &n.at {
            let e = near.entry(*p).or_default();
            *e = (e.0 + 1, e.1.max(n.weight));
        }
    }
    let directory = |p: Place| model.paths[p.file as usize].rsplit_once('/').map_or("", |x| x.0).to_string();
    found.retain(|n| n.at.iter().all(|p| near[p].0 <= FAMILY && near[p].1 == n.weight) && directory(n.at[0]) != directory(n.at[1]));
    found.sort_by(|a, b| b.weight.total_cmp(&a.weight).then_with(|| a.at.cmp(&b.at)));
    found
}

fn shapes(model: &Model) -> Vec<Shape> {
    let mut out = vec![];
    for (file, unit) in model.units.iter().enumerate() {
        for (node, _) in unit.nodes.iter().enumerate().filter(|(_, n)| is_type(n.kind) && !n.name.is_none()) {
            let (at, node) = (Place::at(file, node), node as u32);
            // An open parameter of the function that makes it is a field too.
            let fields = unit.within(node).filter(|f| {
                let f = &unit.nodes[*f as usize];
                match f.kind {
                    Kind::Field => f.parent == node || unit.nodes[f.parent as usize].parent == node && unit.nodes[f.parent as usize].kind != Kind::Field,
                    Kind::Param => f.open,
                    _ => false,
                }
            });
            let fields: BTreeSet<String> = fields.map(|f| plain(unit.name(f))).filter(|f| !f.is_empty()).collect();
            if fields.len() >= SHARED && !is_settled(model, at) {
                out.push(Shape { at, fields });
            }
        }
    }
    out
}

/// `created_at`, `createdAt` and `CreatedAt` are one field.
fn plain(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// The language of a file, by its ending: `ts` and `tsx` are one.
fn language(path: &str) -> &str {
    match path.rsplit('.').next().unwrap_or_default() {
        "ts" | "tsx" | "js" | "jsx" | "mts" | "cts" | "mjs" | "cjs" => "ts",
        "v" | "sv" | "vh" | "svh" => "verilog",
        other => other,
    }
}

/// `v1/job.ts` and `v2/job.ts`: kept side by side on purpose.
fn is_version_of(a: &str, b: &str) -> bool {
    let version = |s: &str| s.strip_prefix('v').is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit()));
    let versions = |p: &str| p.split('/').filter(|s| version(s)).map(String::from).collect::<Vec<_>>();
    versions(a) != versions(b) && !versions(a).is_empty() && !versions(b).is_empty()
}

fn is_type(kind: Kind) -> bool {
    matches!(kind, Kind::Type | Kind::Contract | Kind::Alias)
}
