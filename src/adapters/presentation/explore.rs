//! The model and what it says, as the explorer page takes it.

use crate::ports::Past;
use lexis_insight::concepts::Concept;
use lexis_insight::copies::Copy;
use lexis_insight::rings::Rings;
use lexis_insight::traffic::Traffic;
use lexis_insight::Insight;
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

/// What the map can be coloured by, besides what touches the outside.
pub struct Lenses<'a> {
    pub traffic: Traffic,
    pub copies: Vec<Copy>,
    pub pasts: &'a BTreeMap<String, Past>,
    /// How often functions ran in the tests, where that is known.
    pub runs: Option<&'a HashMap<Place, u64>>,
}

const CONCEPTS: usize = 40;
const NOTES: usize = 60;

/// The nodes of the page: directories, files, and the definitions in them.
#[derive(Default)]
struct Tree {
    nodes: Vec<Value>,
    of: HashMap<Place, usize>,
    /// Directories and files, by path.
    paths: HashMap<String, usize>,
}

#[derive(Default)]
struct Directory<'a> {
    inside: BTreeMap<&'a str, Directory<'a>>,
    files: Vec<u32>,
}

pub fn data(name: &str, version: Option<(String, String)>, model: &Model, found: &Insight, rings: &Rings, lenses: &Lenses, history: Value) -> Value {
    let mut top = Directory::default();
    for (file, path) in model.paths.iter().enumerate() {
        let mut at = &mut top;
        let mut steps = path.split('/').peekable();
        while let Some(step) = steps.next().filter(|_| steps.peek().is_some()) {
            at = at.inside.entry(step).or_default();
        }
        at.files.push(file as u32);
    }
    let mut tree = Tree::default();
    tree.add(-1, "module", name, (1, 1), true);
    tree.paths.insert(".".into(), 0);
    tree.directory(model, 0, "", &top);
    for (file, met) in rings.outside.iter().enumerate().filter(|(_, met)| !met.is_empty()) {
        let id = tree.of[&Place { file: file as u32, node: 0 }];
        tree.nodes[id]["outside"] = json!(met);
    }

    for (place, n) in &lenses.traffic.leading {
        if let Some(id) = tree.of.get(place) {
            tree.nodes[*id]["led"] = json!(n);
        }
    }
    for (place, n) in lenses.runs.into_iter().flatten() {
        if let Some(id) = tree.of.get(place) {
            tree.nodes[*id]["ran"] = json!(n);
        }
    }
    for (file, path) in model.paths.iter().enumerate() {
        if let Some(p) = lenses.pasts.get(path) {
            tree.nodes[tree.of[&Place::at(file, 0)]]["past"] = json!([p.edits, p.since, p.last]);
        }
    }

    let mut links: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    for l in &model.links {
        let (from, to) = (tree.holder(model, l.from), tree.holder(model, l.to));
        if from != to {
            *links.entry((from, to)).or_default() += 1;
        }
    }
    let mut used: HashMap<Place, u32> = HashMap::new();
    model.links.iter().for_each(|l| *used.entry(l.to).or_default() += 1);
    let notes = found.notes.iter().take(NOTES).map(|n| {
        let at: Vec<usize> = n.at.iter().map(|p| tree.holder(model, *p)).collect();
        json!({ "kind": n.kind, "name": plain(&n.page.name), "says": plain(&n.page.says), "why": plain(&n.page.why), "try": plain(&n.page.hint), "at": at, "weight": n.weight })
    });
    let concepts = found.concepts.iter().filter(|c| c.is_thing || c.home.is_some()).take(CONCEPTS).map(|c| concept(c, &tree, model, &used));
    let copies = lenses.copies.iter().map(|c| json!([c.same, c.at.iter().map(|p| tree.holder(model, *p)).collect::<Vec<_>>()]));
    let (at, commit) = version.map_or((Value::Null, Value::Null), |(a, c)| (a.into(), c.into()));
    json!({
        "name": name, "at": at, "commit": commit,
        "links": links.iter().map(|((a, b), n)| json!([a, b, n])).collect::<Vec<_>>(),
        "notes": notes.collect::<Vec<_>>(),
        "concepts": concepts.collect::<Vec<_>>(),
        "rings": lean(rings, model, &tree),
        "history": history,
        "copies": copies.collect::<Vec<_>>(),
        "nodes": tree.nodes,
    })
}

fn lean(r: &Rings, model: &Model, tree: &Tree) -> Value {
    let parts = r.parts.iter().map(|p| json!({ "name": p.name, "label": p.label, "at": tree.paths.get(&p.name), "lines": p.lines, "files": p.files.len(), "step": p.step, "circle": p.circle, "circled": p.circled, "outside": p.outside }));
    let uses = r.uses.iter().map(|u| {
        let at = format!("{}:{}", model.paths[u.at.file as usize], model.line(u.at));
        let what = if u.of.node == 0 { model.paths[u.of.file as usize].as_str() } else { model.name(u.of) };
        json!([u.from, u.to, u.count, u.against, at, what, u.within, r.circular(u)])
    });
    json!({ "parts": parts.collect::<Vec<_>>(), "uses": uses.collect::<Vec<_>>(), "lines": r.lines, "free": r.free,
        "inner": r.inner.iter().map(|i| json!([i.within, i.folders])).collect::<Vec<_>>(),
        "circles": r.circles.iter().map(|c| c.iter().map(|f| tree.of[&Place { file: *f, node: 0 }]).collect::<Vec<_>>()).collect::<Vec<_>>() })
}

fn concept(c: &Concept, tree: &Tree, model: &Model, used: &HashMap<Place, u32>) -> Value {
    let places: Vec<Value> = c.named.iter().map(|p| json!([tree.holder(model, *p), 1 + used.get(p).copied().unwrap_or(0)])).collect();
    let says = match c.home {
        Some(home) => format!("Defined in {}.", model.paths[home.file as usize]),
        None => "No type has this name.".into(),
    };
    json!({ "name": c.name, "home": c.home.map(|h| tree.holder(model, h)), "places": places, "says": says })
}

fn plain(text: &str) -> String {
    text.replace('`', "")
}

impl Tree {
    fn add(&mut self, parent: i64, kind: &str, name: &str, lines: (u32, u32), open: bool) -> usize {
        self.nodes.push(json!({ "parent": parent, "kind": kind, "name": name, "line": lines.0, "lines": lines.1 + 1 - lines.0, "open": open, "language": null }));
        self.nodes.len() - 1
    }

    fn directory(&mut self, model: &Model, parent: usize, path: &str, d: &Directory) {
        for (name, mut inside) in &d.inside {
            // `src` alone in `core` is one step for whoever looks.
            let mut name = name.to_string();
            let mut passed = vec![format!("{path}{name}")];
            while let (true, Some((only, next)), 1) = (inside.files.is_empty(), inside.inside.iter().next(), inside.inside.len()) {
                name = format!("{name}/{only}");
                passed.push(format!("{path}{name}"));
                inside = next;
            }
            let id = self.add(parent as i64, "module", &name, (1, 1), true);
            self.paths.extend(passed.into_iter().map(|p| (p, id)));
            self.directory(model, id, &format!("{path}{name}/"), inside);
        }
        for &file in &d.files {
            let unit = &model.units[file as usize];
            let path = &model.paths[file as usize];
            let id = self.add(parent as i64, "file", path.rsplit('/').next().unwrap_or(path), unit.nodes[0].lines, true);
            self.of.insert(Place { file, node: 0 }, id);
            self.paths.insert(path.clone(), id);
            for (i, node) in unit.nodes.iter().enumerate().skip(1) {
                let place = Place { file, node: i as u32 };
                let Some(kind) = shown(node.kind).filter(|_| !node.name.is_none()) else { continue };
                let around = self.holder(model, place);
                let id = self.add(around as i64, kind, unit.name(i as u32), node.lines, node.open);
                self.of.insert(place, id);
            }
        }
    }

    /// The innermost node of the page that holds a place.
    fn holder(&self, model: &Model, p: Place) -> usize {
        // Every file is on the page, so the way out ends at one that is.
        std::iter::once(p).chain(model.around(p)).find_map(|at| self.of.get(&at)).copied().unwrap_or_default()
    }
}

fn shown(kind: Kind) -> Option<&'static str> {
    Some(match kind {
        Kind::Type => "type",
        Kind::Contract => "contract",
        Kind::Choice => "choice",
        Kind::Alias => "alias",
        Kind::Function => "function",
        Kind::Constant => "constant",
        _ => return None,
    })
}
