//! Two changes made at the same time from the same start: what one of them
//! changed that the other has just begun to rely on. Merging the texts does not
//! show this, since the two never touch the same line.

use lexis_model::{Model, Place};
use lexis_tree::Kind;
use std::collections::hash_map::DefaultHasher;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{Hash, Hasher};

/// What happened to a definition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    Gone,
    /// The same thing under another name or in another file.
    Now(Place),
    /// Others could use it and now cannot.
    Closed,
    /// What it takes, gives back or is.
    Promise { before: String, after: String },
    /// Parts everybody who makes, fulfils or tells apart one must now deal with.
    Grew(Vec<String>),
    /// Only how it works.
    Inside,
}

#[derive(Debug)]
pub struct Conflict {
    pub change: Change,
    /// In the version both started from.
    pub was: Place,
    /// In the version that changed it, unless it is gone.
    pub is: Option<Place>,
    /// Lines of the other version that newly rely on it.
    pub users: Vec<Place>,
}

/// Something both added, each without knowing of the other.
#[derive(Debug)]
pub struct Twice {
    pub ours: Place,
    pub theirs: Place,
}

/// How a definition is recognised in another version: its file, and the names
/// on the way to it.
type Key = (String, String);

struct Known<'a> {
    model: &'a Model,
    at: HashMap<Key, Place>,
    keys: HashMap<Place, Key>,
}

fn is_part(kind: Kind) -> bool {
    matches!(kind, Kind::Field | Kind::Variant)
}

impl<'a> Known<'a> {
    fn of(model: &'a Model) -> Self {
        let (mut at, mut keys) = (HashMap::new(), HashMap::new());
        for (file, unit) in model.units.iter().enumerate() {
            let mut names: HashMap<u32, String> = HashMap::from([(0, String::new())]);
            for id in 1..unit.nodes.len() as u32 {
                let node = &unit.nodes[id as usize];
                let field = node.kind == Kind::Param && node.open;
                if !(node.kind.is_definition() || is_part(node.kind) || field || matches!(node.kind, Kind::Extension | Kind::Space)) || node.name.is_none() {
                    continue;
                }
                // What lies inside a function is nobody else's business.
                let Some(outer) = names.get(&node.parent) else { continue };
                let parents: String = unit.children(id).filter(|c| unit.nodes[*c as usize].kind == Kind::Parent && node.kind == Kind::Extension).map(|c| format!(":{}", unit.name(c))).collect();
                let name = format!("{outer}/{}{parents}", unit.name(id));
                if node.kind != Kind::Function {
                    names.insert(id, name.clone());
                }
                if matches!(node.kind, Kind::Extension | Kind::Space) {
                    continue;
                }
                let place = Place { file: file as u32, node: id };
                // A second one of the same name, as in overloads, says nothing certain.
                let key = (model.paths[file].clone(), name);
                at.entry(key.clone()).or_insert(place);
                keys.insert(place, key);
            }
        }
        Known { model, at, keys }
    }

    /// Everything in a definition except what it is called.
    fn body(&self, p: Place) -> u64 {
        let unit = &self.model.units[p.file as usize];
        let mut h = DefaultHasher::new();
        for id in unit.within(p.node) {
            let n = &unit.nodes[id as usize];
            (n.kind, unit.word(n.name), unit.word(n.via), n.parent - p.node, n.inside).hash(&mut h);
        }
        h.finish()
    }

    /// What it takes, one by one, and what it gives back, as written.
    fn promise(&self, p: Place) -> (Vec<&'a str>, &'a str) {
        let unit = &self.model.units[p.file as usize];
        unit.promise(p.node).map_or((vec![], ""), |w| (w.takes.iter().map(|t| unit.word(*t)).collect(), unit.word(w.gives)))
    }

    fn is_open(&self, p: Place) -> bool {
        self.model.units[p.file as usize].nodes[p.node as usize].open
    }

    /// The types this one extends, or is made of. What a class only says it
    /// fulfils gives it nothing.
    fn extended(&self, p: Place) -> impl Iterator<Item = Place> + '_ {
        let unit = &self.model.units[p.file as usize];
        unit.children(p.node)
            .filter(|c| unit.nodes[*c as usize].kind == Kind::Parent)
            .filter_map(move |c| self.model.meaning(p.beside(c)))
            .filter(move |of| self.model.kind(p) != Kind::Type || self.model.kind(*of) != Kind::Contract)
    }

    /// This type and all it extends, the nearest first.
    fn lineage(&self, of: Place) -> Vec<Place> {
        let mut out = vec![of];
        let mut next = 0;
        while let Some(&at) = out.get(next) {
            next += 1;
            for parent in self.extended(at) {
                if !out.contains(&parent) {
                    out.push(parent);
                }
            }
        }
        out
    }

    /// The member a type has by this name, its own or one it got.
    fn member(&self, of: Place, name: &str) -> Option<Place> {
        self.lineage(of).into_iter().find_map(|t| {
            let unit = &self.model.units[t.file as usize];
            let is_it = |c: &u32| unit.name(*c) == name;
            let own = unit.children(t.node).find(|c| is_it(c) && unit.nodes[*c as usize].kind.is_declaration());
            // `constructor(public start: number)` declares one too.
            let made = || unit.within(t.node).find(|c| is_it(c) && unit.nodes[*c as usize].kind == Kind::Param && unit.nodes[*c as usize].open);
            own.or_else(made).map(|c| t.beside(c))
        })
    }

    /// The names inside a type that everybody dealing with it must know.
    fn parts(&self, p: Place) -> BTreeSet<&'a str> {
        self.lineage(p).into_iter().flat_map(|t| self.own_parts(t)).collect()
    }

    fn own_parts(&self, p: Place) -> BTreeSet<&'a str> {
        let unit = &self.model.units[p.file as usize];
        let wanted: fn(Kind) -> bool = match self.model.kind(p) {
            Kind::Type => |k| k == Kind::Field,
            Kind::Choice => |k| k == Kind::Variant,
            Kind::Contract => |k| matches!(k, Kind::Function | Kind::Field),
            Kind::Alias => |k| k == Kind::Field,
            _ => return BTreeSet::new(),
        };
        // What can be left out is nobody's trouble.
        let spared = |c: u32| unit.promise(c).is_some_and(|w| unit.word(w.gives).ends_with('?'));
        unit.children(p.node).filter(|c| wanted(unit.nodes[*c as usize].kind) && !spared(*c)).map(|c| unit.name(c)).collect()
    }

    /// Which definition uses which, how often, and where.
    fn uses(&self) -> HashMap<(Key, Key), Vec<Place>> {
        let mut out: HashMap<(Key, Key), Vec<Place>> = HashMap::new();
        for l in &self.model.links {
            let Some(used) = self.keys.get(&l.to) else { continue };
            let by = self.model.owner(l.from);
            let user = self.keys.get(&by).cloned().unwrap_or_else(|| (self.model.paths[by.file as usize].clone(), String::new()));
            // Its own insides change together with it.
            if &user != used {
                out.entry((user, used.clone())).or_default().push(l.from);
            }
        }
        out
    }
}

/// Whether whoever relied on the first can rely on the second: the same, but
/// for more that can be left out.
fn still_holds(before: &(Vec<&str>, &str), after: &(Vec<&str>, &str)) -> bool {
    let (had, has) = (&before.0, &after.0);
    before.1 == after.1 && has.len() >= had.len() && had[..] == has[..had.len()] && has[had.len()..].iter().all(|t| t.ends_with('?'))
}

fn written(kind: Kind, (takes, gives): &(Vec<&str>, &str)) -> String {
    match (kind, gives.is_empty()) {
        (Kind::Function, true) => format!("({})", takes.join(", ")),
        (Kind::Function, false) => format!("({}) -> {gives}", takes.join(", ")),
        _ => gives.to_string(),
    }
}

/// What `new` changed of `old`.
fn changes(old: &Known, new: &Known) -> BTreeMap<Place, (Change, Option<Place>)> {
    let mut added: HashMap<(Kind, u64), Vec<Place>> = HashMap::new();
    for (key, p) in &new.at {
        if !old.at.contains_key(key) {
            added.entry((new.model.kind(*p), new.body(*p))).or_default().push(*p);
        }
    }
    let mut out = BTreeMap::new();
    for (key, was) in &old.at {
        let kind = old.model.kind(*was);
        // Where it is now, or what its type has in its place from another.
        let found = new.at.get(key).copied().or_else(|| handed_down(old, new, *was));
        let change = match found {
            None => {
                let same = added.get(&(kind, old.body(*was))).map_or(&[][..], |v| v);
                let name = old.model.name(*was);
                // An empty body is like any other; then only the name can tell.
                let telling = old.model.units[was.file as usize].nodes[was.node as usize].inside > 3 && !is_part(kind);
                let named: Vec<&Place> = same.iter().filter(|p| new.model.name(**p) == name && !is_part(kind)).collect();
                match (&named[..], same) {
                    ([one], _) => Change::Now(**one),
                    ([], [one]) if telling => Change::Now(*one),
                    _ => Change::Gone,
                }
            }
            Some(is) => {
                let (before, after) = (old.promise(*was), new.promise(is));
                let (had, has) = (old.parts(*was), new.parts(is));
                // Who makes one of a class gives nothing that its base holds.
                let gained = if kind == Kind::Type { new.own_parts(is) } else { has.clone() };
                let grew: Vec<String> = gained.difference(&had).map(|s| s.to_string()).collect();
                // `A & B` written for `{ a, b }` says the same in other words.
                let same_parts = kind == Kind::Alias && !had.is_empty() && had.is_subset(&has);
                if old.is_open(*was) && !new.is_open(is) {
                    Change::Closed
                } else if !same_parts && !still_holds(&before, &after) {
                    Change::Promise { before: written(kind, &before), after: written(kind, &after) }
                } else if !grew.is_empty() {
                    Change::Grew(grew)
                } else if kind == Kind::Function && old.body(*was) != new.body(is) {
                    Change::Inside
                } else {
                    continue;
                }
            }
        };
        let is = match change {
            Change::Now(p) => Some(p),
            _ => found,
        };
        out.insert(*was, (change, is));
    }
    out
}

/// A member its type no longer declares and has all the same, from a type it
/// extends.
fn handed_down(old: &Known, new: &Known, was: Place) -> Option<Place> {
    let owner = old.model.owner(was);
    let parent = old.model.units[was.file as usize].nodes[was.node as usize].parent;
    if owner.node != parent || !matches!(old.model.kind(owner), Kind::Type | Kind::Contract | Kind::Alias) {
        return None;
    }
    new.member(*new.at.get(old.keys.get(&owner)?)?, old.model.name(was))
}

/// Whether a use has to do with parts that were added.
fn must_know(model: &Model, from: Place, kind: Kind) -> bool {
    let unit = &model.units[from.file as usize];
    let here = unit.nodes[from.node as usize].kind;
    let around = unit.nodes[unit.nodes[from.node as usize].parent as usize].kind;
    match kind {
        Kind::Type => here == Kind::Make || around == Kind::Make && here != Kind::Access,
        Kind::Contract => here == Kind::Parent,
        _ => false,
    }
}

/// What `ours` changed that `theirs` newly relies on. Ask again the other way
/// around for the rest. The strongest first.
pub fn conflicts(base: &Model, ours: &Model, theirs: &Model) -> Vec<Conflict> {
    let (old, new, other) = (Known::of(base), Known::of(ours), Known::of(theirs));
    let changed = changes(&old, &new);
    let before = old.uses();
    let mut users: BTreeMap<Place, Vec<Place>> = BTreeMap::new();
    for (pair, lines) in other.uses() {
        let had = before.get(&pair).map_or(0, |l| l.len());
        let Some(was) = old.at.get(&pair.1).filter(|_| lines.len() > had) else { continue };
        // A type tells its cases apart through them, not through its own name.
        let whole = (base.kind(*was) == Kind::Variant).then(|| base.owner(*was)).filter(|w| w.node != 0);
        for at in [Some(*was), whole].into_iter().flatten() {
            let Some((change, _)) = changed.get(&at) else { continue };
            let touched = match change {
                Change::Grew(_) if at != *was => lines.iter().copied().filter(|l| in_match(theirs, *l)).collect(),
                _ if at != *was => vec![],
                // Those in the same file can still use it.
                Change::Closed => lines.iter().copied().filter(|l| theirs.paths[l.file as usize] != pair.1.0).collect(),
                Change::Grew(_) => lines.iter().copied().filter(|l| must_know(theirs, *l, base.kind(at))).collect(),
                _ => lines.clone(),
            };
            users.entry(at).or_default().extend(touched);
        }
    }
    let mut out: Vec<Conflict> = users.into_iter().filter(|(_, u)| !u.is_empty()).map(|(was, mut users)| {
        users.sort();
        users.dedup_by_key(|p| (p.file, theirs.line(*p)));
        let (change, is) = changed[&was].clone();
        Conflict { change, was, is, users }
    }).collect();
    // A part that went with its type says nothing the type does not.
    let gone: HashSet<Place> = out.iter().filter(|c| matches!(c.change, Change::Gone | Change::Now(_))).map(|c| c.was).collect();
    out.retain(|c| !gone.contains(&base.owner(c.was)));
    out.sort_by_key(|c| (c.change == Change::Inside, std::cmp::Reverse(c.users.len()), c.was));
    out
}

/// Whether a case is named in telling cases apart.
fn in_match(model: &Model, from: Place) -> bool {
    model.around(from).take_while(|at| !model.kind(*at).is_definition()).any(|at| model.kind(at) == Kind::Match)
}

/// Definitions of one name that both added to one directory.
pub fn twice(base: &Model, ours: &Model, theirs: &Model) -> Vec<Twice> {
    let (old, new, other) = (Known::of(base), Known::of(ours), Known::of(theirs));
    let added = |of: &Known| -> BTreeMap<(String, String), Place> {
        of.at.iter().filter(|(k, p)| !old.at.contains_key(*k) && k.1.matches('/').count() == 1 && of.model.kind(**p).is_definition())
            .map(|((path, name), p)| ((path.rsplit_once('/').map_or("", |x| x.0).to_string(), name.clone()), *p)).collect()
    };
    let theirs = added(&other);
    added(&new).into_iter().filter_map(|(k, ours)| Some(Twice { ours, theirs: *theirs.get(&k)? })).collect()
}
