//! From mentions to definitions, the way a compiler would go: what is declared
//! around the mention, then in the file, then what the file imports. Members
//! are found through the type of what they are read from, when it is written
//! down or can be seen from how the value was made.

use crate::{Asked, Link, Model, Names, Place};
use lexis_tree::{Import, Kind, Resolver, Unit, AROUND, MODULE};
use rayon::prelude::*;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};

/// How far to follow names that stand for names before giving up.
const DEEP: u8 = 12;
/// How many steps one mention may cost, dead ends included.
const STEPS: u32 = 300;

/// What is left of the effort one mention is worth.
#[derive(Clone, Copy)]
struct Effort<'c> {
    /// The file the mention is in.
    asker: u32,
    deep: u8,
    steps: &'c Cell<u32>,
}

impl<'c> Effort<'c> {
    fn full(asker: u32, steps: &'c Cell<u32>) -> Self {
        steps.set(STEPS);
        Effort { asker, deep: DEEP, steps }
    }

    /// One step further, if that is still worth it.
    fn step(self) -> Option<Self> {
        self.steps.set(self.steps.get().checked_sub(1)?);
        Some(Effort { deep: self.deep.checked_sub(1)?, ..self })
    }
}

struct File<'a> {
    unit: &'a Unit,
    /// Declared directly in the file or in a namespace of it.
    own: Names<'a>,
    /// What imports bring in: (import, name where it is defined).
    brought: HashMap<&'a str, (usize, &'a str)>,
    /// The files behind each import, then those behind names that are modules.
    behind: Vec<Vec<u32>>,
    /// Which of `behind` a name of an import stands for.
    inner: HashMap<(usize, &'a str), usize>,
    /// Steps left to take through `behind`, for modules that are no file.
    through: HashMap<usize, Vec<String>>,
    /// Files whose private imports this file may use.
    sees: HashSet<u32>,
    /// What is handed on by name: (import, name where it is defined). Only
    /// the first binding of a name counts.
    handed: HashMap<&'a str, (usize, &'a str)>,
    /// The same, for those who may also see what is not handed on.
    shown: HashMap<&'a str, (usize, &'a str)>,
    /// Imports of everything.
    all: Vec<usize>,
    /// Files whose names need no import.
    beside: Vec<u32>,
    /// Per function: the names given inside it, functions in it left out,
    /// each with every place it is given, in reading order.
    given: HashMap<u32, Given<'a>>,
}

type Given<'a> = HashMap<&'a str, Vec<u32>>;

struct Linker<'a> {
    files: Vec<File<'a>>,
    /// Types with parts declared elsewhere.
    more: HashMap<Place, Vec<Place>>,
}

/// What a name stands for.
#[derive(Clone, Copy)]
enum Meant {
    One(Place),
    /// A whole module, by its place in `behind` of a file.
    Module(u32, usize),
}

pub fn links<'r>(model: &Model, resolver: &(dyn (Fn(u32) -> &'r dyn Resolver) + Sync)) -> (Vec<Link>, Vec<Asked>) {
    let numbers: HashMap<&str, u32> = model.paths.iter().enumerate().map(|(i, p)| (p.as_str(), i as u32)).collect();
    let number = |found: Vec<String>| found.iter().filter_map(|p| numbers.get(p.as_str()).copied()).collect::<Vec<u32>>();
    let files = model.units.par_iter().enumerate().map(|(i, unit)| {
        let (path, resolver) = (&model.paths[i], resolver(i as u32));
        let mut behind: Vec<Vec<u32>> = unit.imports.iter().map(|m| match unit.word(m.module) {
            "" => vec![i as u32],
            module => number(resolver.files(module, path)),
        }).collect();
        let mut through = HashMap::new();
        for (m, import) in unit.imports.iter().enumerate().filter(|(_, m)| !m.module.is_none()) {
            if behind[m].is_empty()
                && let Some((found, rest)) = resolver.nearest(unit.word(import.module), path)
            {
                behind[m] = number(found);
                through.insert(m, rest);
            }
        }
        // A file sees all of itself: `use Op::*` starts at an import of its own.
        let seen = |g: &u32| *g == i as u32 || resolver.sees(path, &model.paths[*g as usize]);
        let sees = behind.iter().flatten().copied().filter(seen).collect();
        let mut inner = HashMap::new();
        for (m, import) in unit.imports.iter().enumerate().filter(|(_, m)| !m.module.is_none()) {
            for name in import.names.iter().map(|b| unit.word(b.name)).filter(|n| *n != "*") {
                let files = number(resolver.inner(unit.word(import.module), name, path));
                if !files.is_empty() {
                    inner.insert((m, name), behind.len());
                    behind.push(files);
                }
            }
        }
        File { handed: handed(unit, false), shown: handed(unit, true), all: (0..unit.imports.len()).filter(|i| brings_all(unit, &unit.imports[*i])).collect(), inner, through, sees, unit, own: own(unit), brought: brought(unit), behind, beside: number(resolver.beside(path)), given: given(unit) }
    }).collect();
    let mut linker = Linker { files, more: HashMap::new() };
    let extended: Vec<(Place, Place)> = (0..model.units.len() as u32).into_par_iter().flat_map_iter(|f| linker.extensions(f)).collect();
    for (of, by) in extended {
        linker.more.entry(of).or_default().push(by);
    }
    // What a type does of its own comes before what it does for a parent.
    for parts in linker.more.values_mut() {
        parts.sort_by_key(|p| {
            let unit = &model.units[p.file as usize];
            unit.children(p.node).any(|c| unit.nodes[c as usize].kind == Kind::Parent)
        });
    }
    let mut all: Vec<Link> = (0..model.units.len() as u32).into_par_iter().flat_map_iter(|f| linker.file(f)).collect();
    all.par_sort_unstable();
    let asked = (0..model.units.len() as u32).into_par_iter().flat_map_iter(|f| linker.asked(f)).collect();
    (all, asked)
}

fn own(unit: &Unit) -> Names<'_> {
    fn collect<'a>(unit: &'a Unit, space: u32, out: &mut Names<'a>) {
        // A name an import binds stands for what was imported.
        let brought = |name: &str| unit.imports.iter().any(|i| i.names.iter().any(|b| unit.word(b.here) == name));
        let pattern = unit.nodes[space as usize].kind == Kind::Constant;
        for c in unit.children(space) {
            let kind = unit.nodes[c as usize].kind;
            if kind.is_declaration() && !unit.name(c).is_empty() && !(pattern && brought(unit.name(c))) {
                // An overload comes before what it stands for: keep the last,
                // but never lose a type to a value of the same name.
                let first = out.get(unit.name(c)).copied();
                if first.is_none_or(|f| unit.nodes[f as usize].kind == Kind::Function || unit.nodes[f as usize].inside < 2) {
                    out.insert(unit.name(c), c);
                }
            }
            // A pattern has no name; what it takes apart has.
            if kind == Kind::Space || kind == Kind::Constant && unit.name(c).is_empty() {
                collect(unit, c, out);
            }
            if matches!(kind, Kind::Branch | Kind::Guard | Kind::Loop) {
                under(unit, c, out);
            }
            if kind == Kind::Choice && unit.bare_variants {
                for v in unit.children(c).filter(|v| unit.nodes[*v as usize].kind == Kind::Variant) {
                    out.entry(unit.name(v)).or_insert(v);
                }
            }
        }
    }
    /// What is defined under a condition is offered all the same, where
    /// nothing else has the name.
    fn under<'a>(unit: &'a Unit, at: u32, out: &mut Names<'a>) {
        for c in unit.within(at) {
            let node = &unit.nodes[c as usize];
            let name = unit.name(c);
            let brought = unit.imports.iter().any(|i| i.names.iter().any(|b| unit.word(b.here) == name));
            if node.open && node.kind.is_definition() && !name.is_empty() && !out.contains_key(name) && !brought {
                out.insert(name, c);
            }
        }
    }
    let mut out = Names::new();
    collect(unit, 0, &mut out);
    out
}

fn brought(unit: &Unit) -> HashMap<&str, (usize, &str)> {
    let mut out = HashMap::new();
    for (i, import) in unit.imports.iter().enumerate().filter(|(_, m)| !m.module.is_none()) {
        for b in import.names.iter().filter(|b| !b.here.is_none()) {
            let here = unit.word(b.here);
            let bound = (i, unit.word(b.name));
            // A module written out where it is used gives way to an import.
            if here == unit.word(import.module) {
                out.entry(here).or_insert(bound);
            } else {
                out.insert(here, bound);
            }
        }
    }
    out
}

fn handed(unit: &Unit, private_too: bool) -> HashMap<&str, (usize, &str)> {
    let mut out = HashMap::new();
    for (i, import) in unit.imports.iter().enumerate().filter(|(_, m)| m.passed_on || private_too) {
        for b in import.names.iter().filter(|b| !b.here.is_none()) {
            out.entry(unit.word(b.here)).or_insert((i, unit.word(b.name)));
        }
    }
    out
}

fn is_scope(kind: Kind) -> bool {
    matches!(kind, Kind::Function | Kind::Closure)
}

fn given(unit: &Unit) -> HashMap<u32, Given<'_>> {
    let mut out: HashMap<u32, Given> = HashMap::new();
    let mut scopes: Vec<(u32, u32)> = vec![];
    for (i, node) in unit.nodes.iter().enumerate() {
        let i = i as u32;
        while scopes.last().is_some_and(|(_, end)| *end <= i) {
            scopes.pop();
        }
        if node.kind.is_declaration() && node.kind != Kind::Field && !node.name.is_none() && let Some((scope, _)) = scopes.last() {
            out.entry(*scope).or_default().entry(unit.name(i)).or_default().push(i);
        }
        if is_scope(node.kind) {
            scopes.push((i, i + 1 + node.inside));
        }
    }
    out
}

impl<'a> Linker<'a> {
    fn at(&self, p: Place) -> (&File<'a>, Kind) {
        let file = &self.files[p.file as usize];
        (file, file.unit.nodes[p.node as usize].kind)
    }

    /// (type, extension) for the extensions in a file.
    fn extensions(&self, f: u32) -> Vec<(Place, Place)> {
        let unit = self.files[f as usize].unit;
        let steps = Cell::new(0);
        let here = unit.nodes.iter().enumerate().filter(|(_, n)| n.kind == Kind::Extension && !n.name.is_none());
        here.filter_map(|(i, _)| {
            let at = Place { file: f, node: i as u32 };
            let of = self.a_type(self.mention(at, Effort::full(f, &steps))?)?;
            Some((of, Place { file: f, node: i as u32 }))
        }).collect()
    }

    fn file(&self, f: u32) -> Vec<Link> {
        let file = &self.files[f as usize];
        let mut out = vec![];
        let steps = Cell::new(0);
        for (i, node) in file.unit.nodes.iter().enumerate().skip(1) {
            let mentions = matches!(node.kind, Kind::Call | Kind::Make | Kind::TypeUse | Kind::Parent | Kind::Access | Kind::Name);
            if !mentions || node.name.is_none() {
                continue;
            }
            let from = Place { file: f, node: i as u32 };
            if let Some(Meant::One(to)) = self.mention(from, Effort::full(f, &steps))
                && !matches!(self.at(to).1, Kind::Param | Kind::Local)
            {
                out.push(Link { from, to });
            }
        }
        out
    }

    /// What the imports of a file ask for, and whether it is there.
    fn asked(&self, f: u32) -> Vec<Asked> {
        let file = &self.files[f as usize];
        let steps = Cell::new(0);
        let mut out = vec![];
        for (i, import) in file.unit.imports.iter().enumerate().filter(|(_, m)| !m.module.is_none()) {
            // All of a module takes the module itself, not one on the way to it.
            let found = !file.behind[i].is_empty() && !file.through.contains_key(&i);
            let names = import.names.iter().map(|n| file.unit.word(n.name));
            for name in names.chain(import.names.is_empty().then_some("")) {
                let leads = match name {
                    "" | "*" => found,
                    name => self.brings(f, i, name, Effort::full(f, &steps)).is_some() || file.behind[i].iter().any(|b| self.may_offer(*b, name)),
                };
                // What is asked for may be a module of its own.
                let at = file.inner.get(&(i, name)).and_then(|b| file.behind[*b].first()).or(file.behind[i].first()).copied();
                let at = at.filter(|_| found || !matches!(name, "" | "*"));
                out.push(Asked { file: f, import: i as u32, name: name.into(), line: import.line, at, leads });
            }
        }
        out
    }

    /// It says that it hands this on, though from where cannot be seen; or not
    /// all of it could be read.
    fn may_offer(&self, f: u32, name: &str) -> bool {
        let file = &self.files[f as usize];
        file.unit.partial || file.handed.contains_key(name) || file.all.iter().any(|i| file.unit.imports[*i].passed_on && file.behind[*i].is_empty())
    }

    /// What a mention stands for.
    fn mention(&self, p: Place, far: Effort) -> Option<Meant> {
        let unit = self.files[p.file as usize].unit;
        let node = &unit.nodes[p.node as usize];
        let (name, via) = (unit.word(node.name), unit.word(node.via));
        if via == MODULE {
            let import = unit.imports.iter().position(|m| unit.word(m.module) == name)?;
            return Some(Meant::Module(p.file, import));
        }
        if via == AROUND {
            // The declaration that holds the part, then the one it is part of.
            let holder = unit.nodes[p.node as usize].parent;
            let whole = p.beside(unit.nodes[holder as usize].parent);
            if let Some(module) = self.module(whole, far) {
                return self.member(module, name, far);
            }
            return self.member(Meant::One(self.type_of(whole, far.step()?)?), name, far);
        }
        if !via.is_empty() {
            // `import a.b` is used as `a.b.c`.
            let file = &self.files[p.file as usize];
            for (cut, _) in via.match_indices('.').chain([(via.len(), "")]).filter(|(c, _)| via[..*c].contains('.')) {
                if let Some((import, "*")) = file.brought.get(&via[..cut]) {
                    let mut at = Meant::Module(p.file, *import);
                    for step in via[cut..].split('.').filter(|s| !s.is_empty()) {
                        at = self.member(at, step, far)?;
                    }
                    return self.member(at, name, far);
                }
            }
            let mut steps = via.split('.');
            let head = steps.next()?;
            let mut at = self.named(p, head, far)?;
            // A function has no members: a module of the same name is meant.
            if let Meant::One(found) = at
                && self.at(found).1 == Kind::Function
                && let Some((import, "*")) = file.brought.get(head)
            {
                at = Meant::Module(p.file, *import);
            }
            for step in steps {
                at = self.member(at, step, far)?;
            }
            return match self.member(at, name, far)? {
                Meant::One(found) if node.kind == Kind::Call && self.at(found).1 == Kind::Field => {
                    Some(Meant::One(self.method(at, name, far).unwrap_or(found)))
                }
                found => Some(found),
            };
        }
        // `find(id).total()`: through what the call gives back.
        if matches!(node.kind, Kind::Call | Kind::Access)
            && let Some(first) = unit.children(p.node).next()
            && let object = &unit.nodes[first as usize]
            && matches!(object.kind, Kind::Call | Kind::Make | Kind::Wait | Kind::Access | Kind::Name)
            && object.lines.0 <= node.lines.0
            && self.is_reached(p)
        {
            if let Some(module) = self.module(p.beside(first), far) {
                return self.member(module, name, far);
            }
            let from = self.value(p.beside(first), far.step()?)?;
            return self.member(Meant::One(from), name, far);
        }
        if self.is_reached(p) {
            return None;
        }
        self.named(p, name, far)
    }

    /// The plugin knows it was reached through something that has no name.
    fn is_reached(&self, p: Place) -> bool {
        let (file, kind) = self.at(p);
        kind == Kind::Access || file.unit.nodes[p.node as usize].reached
    }

    /// What a name means at a place in a file.
    fn named(&self, p: Place, name: &str, far: Effort) -> Option<Meant> {
        let file = &self.files[p.file as usize];
        let mut at = p.node;
        while at != 0 {
            at = file.unit.nodes[at as usize].parent;
            let kind = file.unit.nodes[at as usize].kind;
            if is_scope(kind)
                && let Some(places) = file.given.get(&at).and_then(|g| g.get(name))
                && let Some(node) = latest(file.unit, places, p.node)
            {
                return Some(self.taken(p.beside(node), far));
            }
            if matches!(kind, Kind::Type | Kind::Contract | Kind::Choice) && matches!(name, "this" | "super") {
                return Some(Meant::One(p.beside(at)));
            }
            if kind == Kind::Extension && name == "this" {
                return self.in_file(p.file, file.unit.name(at), far);
            }
        }
        self.in_file(p.file, name, far)
    }

    /// A name taken out of a module stands for what the module offers by it.
    fn taken(&self, p: Place, far: Effort) -> Meant {
        let unit = self.files[p.file as usize].unit;
        let part = unit.children(p.node).find(|c| unit.word(unit.nodes[*c as usize].via) == AROUND);
        let whole = p.beside(unit.nodes[p.node as usize].parent);
        let offered = part.filter(|_| self.module(whole, far).is_some()).and_then(|c| self.mention(p.beside(c), far.step()?));
        offered.unwrap_or(Meant::One(p))
    }

    /// The module a value is, when it is one: written there, waited for, or
    /// handed to a parameter by what waited for it.
    fn module(&self, p: Place, far: Effort) -> Option<Meant> {
        let far = far.step()?;
        let (file, kind) = self.at(p);
        let node = &file.unit.nodes[p.node as usize];
        match kind {
            Kind::Name if file.unit.word(node.via) == MODULE => self.mention(p, far),
            Kind::Wait => self.module(p.beside(file.unit.children(p.node).next()?), far),
            Kind::Local | Kind::Constant | Kind::Param if node.like > 0 => self.module(p.beside(node.like), far),
            Kind::Local | Kind::Constant => {
                let value = |c: &u32| matches!(file.unit.nodes[*c as usize].kind, Kind::Wait | Kind::Name);
                file.unit.children(p.node).filter(value).find_map(|c| self.module(p.beside(c), far))
            }
            _ => None,
        }
    }

    /// What a name means in a file outside any function.
    fn in_file(&self, f: u32, name: &str, far: Effort) -> Option<Meant> {
        let file = &self.files[f as usize];
        if let Some(node) = file.own.get(name) {
            return Some(Meant::One(Place { file: f, node: *node }));
        }
        if let Some((import, original)) = file.brought.get(name) {
            return match *original {
                "*" => Some(Meant::Module(f, *import)),
                original => self.brings(f, *import, original, far),
            };
        }
        let everything = file.all.iter().find_map(|i| self.out_of(f, *i, name, far));
        everything.or_else(|| self.offered_by(&file.beside, name, far))
    }

    /// What an import of a file brings in under a name.
    fn brings(&self, f: u32, import: usize, name: &str, far: Effort) -> Option<Meant> {
        let file = &self.files[f as usize];
        let inner = || file.inner.get(&(import, name)).map(|i| Meant::Module(f, *i));
        self.out_of(f, import, name, far).or_else(inner)
    }

    /// A name out of the module an import of a file names.
    fn out_of(&self, f: u32, import: usize, name: &str, far: Effort) -> Option<Meant> {
        let file = &self.files[f as usize];
        let behind = &file.behind[import];
        let Some(rest) = file.through.get(&import) else { return self.offered_by(behind, name, far) };
        let mut steps = rest.iter();
        let mut at = self.offered_by(behind, steps.next()?, far)?;
        for step in steps {
            at = self.member(at, step, far)?;
        }
        self.member(at, name, far)
    }

    fn offered_by(&self, files: &[u32], name: &str, far: Effort) -> Option<Meant> {
        let far = far.step()?;
        files.iter().find_map(|f| self.offers(*f, name, far))
    }

    /// What others get when they ask a file for a name.
    fn offers(&self, f: u32, name: &str, far: Effort) -> Option<Meant> {
        let file = &self.files[f as usize];
        if name == "default" && let Some(main) = file.unit.main {
            let place = Place { file: f, node: main };
            return match self.at(place).1 {
                Kind::Name => self.in_file(f, file.unit.name(main), far.step()?),
                _ => Some(Meant::One(place)),
            };
        }
        if let Some(node) = file.own.get(name) {
            return Some(Meant::One(Place { file: f, node: *node }));
        }
        let all = self.files[far.asker as usize].sees.contains(&f);
        let names = if all { &file.shown } else { &file.handed };
        if let Some(&(i, original)) = names.get(name) {
            return match original {
                "*" => Some(Meant::Module(f, i)),
                original if file.unit.imports[i].module.is_none() => self.in_file(f, original, far.step()?),
                original => self.brings(f, i, original, far.step()?),
            };
        }
        let mut globs = file.all.iter().filter(|i| all || file.unit.imports[**i].passed_on);
        globs.find_map(|i| self.out_of(f, *i, name, far.step()?))
    }

    fn member(&self, of: Meant, name: &str, far: Effort) -> Option<Meant> {
        let far = far.step()?;
        let place = match of {
            Meant::Module(f, import) => return self.out_of(f, import, name, far),
            Meant::One(place) => place,
        };
        let (file, kind) = self.at(place);
        match kind {
            Kind::Type | Kind::Contract | Kind::Choice | Kind::Alias | Kind::Space => {
                let unit = file.unit;
                let here = |node| Some(Meant::One(place.beside(node)));
                if let Some(found) = unit.children(place.node).find(|c| unit.nodes[*c as usize].kind.is_declaration() && unit.name(*c) == name) {
                    return here(found);
                }
                if file.unit.bare_variants && kind == Kind::Space && let Some(v) = file.own.get(name).filter(|v| unit.nodes[**v as usize].kind == Kind::Variant) {
                    return here(*v);
                }
                // Fields declared where the instance is made.
                let made = unit.within(place.node).find(|c| {
                    let n = &unit.nodes[*c as usize];
                    (n.kind == Kind::Field || n.kind == Kind::Param && n.open) && unit.name(*c) == name
                });
                if let Some(found) = made {
                    return here(found);
                }
                let more = self.more.get(&place).into_iter().flatten().find_map(|e| {
                    let unit = self.files[e.file as usize].unit;
                    let found = unit.children(e.node).find(|c| unit.nodes[*c as usize].kind.is_declaration() && unit.name(*c) == name)?;
                    Some(Meant::One(e.beside(found)))
                });
                if more.is_some() {
                    return more;
                }
                if kind == Kind::Alias {
                    if let Some(found) = self.inherited(place, name, far) {
                        return Some(found);
                    }
                    return unit.children(place.node).filter(|c| unit.nodes[*c as usize].kind == Kind::TypeUse).find_map(|c| {
                        self.member(self.mention(place.beside(c), far)?, name, far)
                    });
                }
                let extensions = self.more.get(&place).into_iter().flatten();
                self.inherited(place, name, far).or_else(|| extensions.into_iter().find_map(|e| self.inherited(*e, name, far)))
            }
            _ => {
                if let Some(module) = self.module(place, far) {
                    return self.member(module, name, far);
                }
                // A case that carries named fields.
                let field = |c: &u32| file.unit.nodes[*c as usize].kind == Kind::Field && file.unit.name(*c) == name;
                match file.unit.children(place.node).find(field).filter(|_| kind == Kind::Variant) {
                    Some(node) => Some(Meant::One(place.beside(node))),
                    None => self.member(Meant::One(self.type_of(place, far)?), name, far),
                }
            }
        }
    }

    /// The function of a type that shares its name with a field: a call means
    /// the function.
    fn method(&self, of: Meant, name: &str, far: Effort) -> Option<Place> {
        let Meant::One(place) = of else { return None };
        let of = match self.a_type(of) {
            Some(it) => it,
            None => self.type_of(place, far.step()?)?,
        };
        self.more.get(&of)?.iter().find_map(|e| {
            let unit = self.files[e.file as usize].unit;
            let is_it = |c: &u32| unit.nodes[*c as usize].kind == Kind::Function && unit.name(*c) == name;
            Some(e.beside(unit.children(e.node).find(is_it)?))
        })
    }

    /// What the types named as parents here offer.
    fn inherited(&self, p: Place, name: &str, far: Effort) -> Option<Meant> {
        let unit = self.files[p.file as usize].unit;
        unit.children(p.node).filter(|c| unit.nodes[*c as usize].kind == Kind::Parent).find_map(|c| {
            let parent = self.mention(p.beside(c), far)?;
            self.member(parent, name, far)
        })
    }

    /// The type of a named value: as written, or as made.
    fn type_of(&self, p: Place, far: Effort) -> Option<Place> {
        let far = far.step()?;
        let unit = self.files[p.file as usize].unit;
        let here = |node| p.beside(node);
        let written = unit.children(p.node)
            .filter(|c| unit.nodes[*c as usize].kind == Kind::TypeUse)
            // `Promise<Order>` and `Order[]`: the first that is ours.
            .find_map(|c| self.a_type(self.mention(here(c), far)?));
        if written.is_some() || self.at(p).1 == Kind::Function {
            return written;
        }
        let like = unit.nodes[p.node as usize].like;
        let from = if like > 0 { Some(like) } else { unit.children(p.node).next() };
        from.and_then(|c| self.value(here(c), far))
    }

    fn a_type(&self, m: Meant) -> Option<Place> {
        match m {
            Meant::One(p) if matches!(self.at(p).1, Kind::Type | Kind::Contract | Kind::Choice | Kind::Alias) => Some(p),
            _ => None,
        }
    }

    /// The type of what a piece of code gives.
    fn value(&self, p: Place, far: Effort) -> Option<Place> {
        let far = far.step()?;
        let (file, kind) = self.at(p);
        match kind {
            Kind::Wait => file.unit.children(p.node).next().and_then(|c| self.value(p.beside(c), far)),
            Kind::Make => self.a_type(self.mention(p, far)?),
            // `given || made()`: either will do.
            Kind::Weigh if matches!(file.unit.name(p.node), "||" | "??") => {
                file.unit.children(p.node).find_map(|c| self.value(p.beside(c), far))
            }
            Kind::Call | Kind::Name | Kind::Access => {
                let known = self.mention(p, far).and_then(|m| match m {
                    Meant::One(q) if self.a_type(m).is_some() => (kind != Kind::Access).then_some(q),
                    Meant::One(q) => self.type_of(q, far),
                    Meant::Module(..) => None,
                });
                let like = file.unit.nodes[p.node as usize].like;
                known.or_else(|| (like > 0).then(|| self.value(p.beside(like), far))?)
            }
            _ => None,
        }
    }
}

/// Which of the places a name is given in holds at `at`: the last one done
/// before it, else one given further on. A value is not there yet while it is
/// being made: in `let disk = disk()` the second is someone else.
fn latest(unit: &Unit, places: &[u32], at: u32) -> Option<u32> {
    let node = |d: u32| &unit.nodes[d as usize];
    let done = |d: &&u32| **d + node(**d).inside < at;
    let making = |d: u32| node(d).kind == Kind::Local && d < at && at <= d + node(d).inside;
    places.iter().rev().find(done).or_else(|| places.iter().find(|d| !making(**d))).copied()
}

fn brings_all(unit: &Unit, import: &Import) -> bool {
    import.names.iter().any(|b| b.here.is_none() && unit.word(b.name) == "*")
}
