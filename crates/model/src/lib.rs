//! A repository as one model: the units of all its files, and links from every
//! mention to the definition it stands for. A mention that cannot be placed
//! gets no link; nothing here is guessed from a name alone.

mod link;

use lexis_tree::{Files, Kind, Language, Unit, Wanted};
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap, HashSet};

/// A node of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Place {
    pub file: u32,
    pub node: u32,
}

impl Place {
    /// By its numbers in the lists of files and nodes.
    pub fn at(file: usize, node: usize) -> Place {
        Place { file: file as u32, node: node as u32 }
    }

    /// Another node of the same file.
    pub fn beside(self, node: u32) -> Place {
        Place { node, ..self }
    }
}

/// Somewhere, something is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Link {
    /// The mention.
    pub from: Place,
    /// The definition.
    pub to: Place,
}

/// One name an import asks a module for.
#[derive(Clone, Debug)]
pub struct Asked {
    pub file: u32,
    /// Which of the file's imports.
    pub import: u32,
    /// `*` for all of it, empty when it is only run.
    pub name: String,
    pub line: u32,
    /// The file behind the module, if it is in the repository.
    pub at: Option<u32>,
    /// It is there and has what is asked for, as far as can be told.
    pub leads: bool,
}

/// A relative import that names no file of the code.
#[derive(Clone, Debug)]
pub struct Nowhere {
    pub file: u32,
    pub line: u32,
    /// The module as it is written there.
    pub module: String,
    /// What would have to be there, for whoever can tell whether it is.
    pub wanted: Wanted,
}

pub struct Model {
    /// Sorted.
    pub paths: Vec<String>,
    pub units: Vec<Unit>,
    /// In order of `from`.
    pub links: Vec<Link>,
    pub asked: Vec<Asked>,
    /// In order of file and import.
    pub nowhere: Vec<Nowhere>,
    /// For each file, what of its language's ways to the outside it uses.
    pub outside: Vec<BTreeSet<String>>,
}

impl Model {
    pub fn read(paths: Vec<String>, files: &dyn Files, languages: &[&dyn Language]) -> Model {
        let speaks = |path: &str| {
            let end = path.rsplit_once('.')?.1;
            languages.iter().position(|l| l.extensions().contains(&end))
        };
        let mut read: Vec<(String, usize, Unit)> = paths.into_par_iter().filter_map(|path| {
            let language = speaks(&path)?;
            let source = files.read(&path)?;
            let mut unit = languages[language].read(&path, &source)?;
            unit.generated = is_generated(&source);
            Some((path, language, unit))
        }).collect();
        read.sort_by(|a, b| a.0.cmp(&b.0));
        let (mut paths, mut spoken, mut units) = (vec![], vec![], vec![]);
        for (path, language, unit) in read {
            paths.push(path);
            spoken.push(language);
            units.push(unit);
        }
        let outside = units.par_iter().zip(&spoken).map(|(u, l)| languages[*l].outside().used_by(u)).collect();
        let mut model = Model { paths, units, links: vec![], asked: vec![], nowhere: vec![], outside };
        let resolvers: Vec<_> = languages.iter().map(|l| l.resolver(files)).collect();
        (model.links, model.asked) = link::links(&model, &|file| &*resolvers[spoken[file as usize]]);
        model.nowhere = nowhere(&model, &|file| &*resolvers[spoken[file as usize]]);
        model
    }

    /// The definition a mention stands for, if it is known.
    pub fn meaning(&self, mention: Place) -> Option<Place> {
        self.links.binary_search_by_key(&mention, |l| l.from).ok().map(|i| self.links[i].to)
    }

    pub fn kind(&self, p: Place) -> Kind {
        self.units[p.file as usize].nodes[p.node as usize].kind
    }

    pub fn name(&self, p: Place) -> &str {
        self.units[p.file as usize].name(p.node)
    }

    pub fn line(&self, p: Place) -> u32 {
        self.units[p.file as usize].nodes[p.node as usize].lines.0
    }

    /// What a node lies in, from the inside out; the file comes last.
    pub fn around(&self, p: Place) -> impl Iterator<Item = Place> + '_ {
        let nodes = &self.units[p.file as usize].nodes;
        let out = move |at: Place| (at.node != 0).then(|| at.beside(nodes[at.node as usize].parent));
        std::iter::successors(out(p), move |at| out(*at))
    }

    /// The innermost named definition around a node, or the file.
    pub fn owner(&self, p: Place) -> Place {
        self.around(p).find(|at| self.kind(*at).is_definition() && !self.name(*at).is_empty()).unwrap_or(p.beside(0))
    }
}

/// The imports of which nothing leads to a file of the code.
fn nowhere<'r>(model: &Model, resolver: &dyn Fn(u32) -> &'r dyn lexis_tree::Resolver) -> Vec<Nowhere> {
    let found: HashSet<(u32, u32)> = model.asked.iter().filter(|a| a.at.is_some() || a.leads).map(|a| (a.file, a.import)).collect();
    let mut seen = HashSet::new();
    model.asked.iter().filter(|a| !found.contains(&(a.file, a.import)) && seen.insert((a.file, a.import))).filter_map(|a| {
        let unit = &model.units[a.file as usize];
        let module = unit.word(unit.imports[a.import as usize].module);
        let wanted = resolver(a.file).wanted(module, &model.paths[a.file as usize])?;
        Some(Nowhere { file: a.file, line: a.line, module: module.into(), wanted })
    }).collect()
}

/// Whether the first lines say that nobody should edit the rest.
fn is_generated(source: &str) -> bool {
    const SIGNS: &[&str] = &["auto-generated", "autogenerated", "automatically generated", "@generated", "code generated", "do not edit", "do not modify", "generated by"];
    source.lines().take(20).filter(|l| l.len() < 300 && !l.contains(['=', '{'])).any(|l| {
        let l = l.to_lowercase();
        SIGNS.iter().any(|s| l.contains(s))
    })
}

pub(crate) type Names<'a> = HashMap<&'a str, u32>;
