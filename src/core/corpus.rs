//! The corpus: every document's profile interned into one vocabulary and
//! aggregated per file and per module (directory).

use crate::core::reading::profile::Profile;
use crate::core::vocabulary::dictionary::{Class, Dict, Layer};
use crate::core::vocabulary::subjects::Compounds;
use std::collections::{HashMap, HashSet};

/// Category index: 0 is `domain`, then the dictionary's.
pub type Cat = u16;
pub const DOMAIN_CAT: Cat = 0;

pub fn cat_of(class: Class) -> Cat {
    match class {
        Class::Domain => DOMAIN_CAT,
        Class::Tech(c) => c + 1,
    }
}

pub struct Vocab {
    pub terms: Vec<String>,
    pub cat: Vec<Cat>,
    pub layer: Vec<Layer>,
    pub df: Vec<u32>,
    pub total: Vec<f32>,
    pub index: HashMap<String, u32>,
}

impl Vocab {
    fn intern(&mut self, term: &str, cat: Cat, layer: Layer) -> u32 {
        if let Some(&id) = self.index.get(term) {
            return id;
        }
        let id = self.terms.len() as u32;
        self.terms.push(term.to_string());
        self.cat.push(cat);
        self.layer.push(layer);
        self.df.push(0);
        self.total.push(0.0);
        self.index.insert(term.to_string(), id);
        id
    }

    pub fn len(&self) -> usize {
        self.terms.len()
    }

    /// The layer of a word the collection uses.
    pub fn layer_of(&self, word: &str) -> Option<Layer> {
        self.index.get(word).map(|&t| self.layer[t as usize])
    }

    /// Is this a word the collection uses for its business?
    pub fn is_business(&self, word: &str) -> bool {
        self.layer_of(word) == Some(Layer::Domain)
    }

    /// Does a word the collection uses say something: is it no glue?
    pub fn is_telling(&self, word: &str) -> bool {
        self.layer_of(word).is_some_and(|l| l != Layer::Generic)
    }

    /// Inverse document frequency over `n` documents.
    pub fn idf(&self, t: u32, n: usize) -> f32 {
        ((n as f32 + 1.0) / (self.df[t as usize] as f32 + 1.0)).ln() + 1.0
    }
}

impl Corpus {
    /// The category of a word the collection uses.
    pub fn category_of(&self, word: &str) -> Option<&str> {
        self.vocab.index.get(word).map(|&t| self.cat_names[self.vocab.cat[t as usize] as usize].as_str())
    }
}

pub struct FileStat {
    pub path: String,
    pub lang: &'static str,
    pub lines: u32,
    pub keywords: u32,
    /// (term id, weight), sorted by term id.
    pub terms: Vec<(u32, f32)>,
    pub layers: [f32; 3],
    /// Weight per category.
    pub cats: Vec<f32>,
    /// Declaration-delimited units (functions, types, …) in source order.
    pub segments: Vec<Segment>,
    /// The innermost module holding this file.
    pub module: usize,
}

impl FileStat {
    pub fn uses(&self, term: u32) -> bool {
        self.terms.binary_search_by_key(&term, |t| t.0).is_ok()
    }

    /// Its words among some, the heaviest first.
    pub fn heaviest(&self, among: impl Fn(u32) -> bool) -> Vec<(u32, f32)> {
        let mut words: Vec<(u32, f32)> = self.terms.iter().copied().filter(|t| among(t.0)).collect();
        words.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        words
    }
}

/// A unit of code from one declaration to the next: a pure-text stand-in
/// for a function, method or type body.
pub struct Segment {
    /// The declared name (`fn charge_customer` -> `charge_customer`).
    pub name: String,
    /// 1-based line of the declaration.
    pub line: u32,
    /// Declared as a function.
    pub callable: bool,
    /// A value within something else.
    pub local: bool,
    pub terms: Vec<(u32, f32)>,
    pub layers: [f32; 3],
}

impl Segment {
    /// How much it says of some words.
    pub fn weight_of(&self, among: impl Fn(u32) -> bool) -> f32 {
        self.terms.iter().filter(|t| among(t.0)).map(|t| t.1).sum()
    }
}

pub struct Module {
    pub path: String,
    pub depth: usize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub files: Vec<usize>,
    pub lines: u32,
    pub layers: [f32; 3],
    pub cats: Vec<f32>,
    pub terms: HashMap<u32, f32>,
}

pub struct Corpus {
    pub dict: Dict,
    pub cat_names: Vec<String>,
    pub cat_layers: Vec<Layer>,
    /// Categories that mark an infrastructure concern.
    pub cat_infrastructure: Vec<bool>,
    pub vocab: Vocab,
    pub files: Vec<FileStat>,
    pub modules: Vec<Module>,
    pub skipped: usize,
    pub usage: Usage,
}

/// Intern all profiles into one vocabulary and aggregate them into modules.
/// `skipped` counts documents that were listed but not profiled.
pub fn assemble(profiles: Vec<Profile>, skipped: usize, dict: Dict) -> Corpus {
    let mut cat_names = vec!["domain".to_string()];
    cat_names.extend(dict.categories.iter().cloned());
    let mut cat_layers = vec![Layer::Domain];
    for i in 0..dict.categories.len() {
        cat_layers.push(dict.layer(Class::Tech(i as u16)));
    }
    let cat_infrastructure = cat_names.iter().map(|n| dict.is_infrastructure(n)).collect();
    let n_cats = cat_names.len();

    // Repo keyness: a word that is common in library code but far more
    // concentrated in this repo is this repo's business vocabulary.
    let mut rescued = rescue_concentrated(&profiles, &dict);
    let usage = Usage::read(&profiles);
    let classes = profiles.iter().flat_map(|p| &p.terms);
    rescued.extend(classes.filter(|(t, (class, _))| usage.subjects.contains(*t) && dict.is_claimable(*class)).map(|(t, _)| t.clone()));

    let mut vocab = Vocab {
        terms: vec![],
        cat: vec![],
        layer: vec![],
        df: vec![],
        total: vec![],
        index: HashMap::new(),
    };

    let mut files = Vec::with_capacity(profiles.len());
    for s in profiles {
        let mut terms: Vec<(u32, f32)> = Vec::with_capacity(s.terms.len());
        let mut layers = [0f32; 3];
        let mut cats = vec![0f32; n_cats];
        let mut entries: Vec<_> = s.terms.into_iter().collect();
        entries.sort_by(|a, b| a.0.cmp(&b.0)); // deterministic interning order
        for (term, (class, w)) in entries {
            let class = if rescued.contains(&term) { Class::Domain } else { class };
            let cat = cat_of(class);
            let layer = cat_layers[cat as usize];
            let id = vocab.intern(&term, cat, layer);
            vocab.df[id as usize] += 1;
            vocab.total[id as usize] += w;
            layers[layer.idx()] += w;
            cats[cat as usize] += w;
            terms.push((id, w));
        }
        terms.sort_by_key(|t| t.0);
        let segments = s
            .passages
            .into_iter()
            .map(|passage| {
                let mut seg_terms: Vec<(u32, f32)> = passage
                    .terms
                    .into_iter().filter_map(|(t, w)| vocab.index.get(&t).map(|&id| (id, w))).collect();
                seg_terms.sort_by_key(|t| t.0);
                let mut layers = [0f32; 3];
                for &(id, w) in &seg_terms {
                    layers[vocab.layer[id as usize].idx()] += w;
                }
                Segment { name: passage.name, line: passage.line, callable: passage.callable, local: passage.local, terms: seg_terms, layers }
            })
            .collect();
        files.push(FileStat { path: s.path, lang: s.lang, lines: s.lines, keywords: s.keywords, terms, layers, cats, segments, module: 0 });
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));

    let modules = build_modules(&mut files, n_cats);
    Corpus { dict, cat_names, cat_layers, cat_infrastructure, vocab, files, modules, skipped, usage }
}

/// How the collection uses words in the names of its types.
#[derive(Default)]
pub struct Usage {
    /// What it is about, whatever kind of word that is elsewhere.
    pub subjects: HashSet<String>,
    /// Kinds of thing (`…Registry`, `…Storage`).
    pub roles: HashSet<String>,
}

impl Usage {
    fn read(profiles: &[Profile]) -> Usage {
        let mut compounds = Compounds::default();
        let types = profiles.iter().flat_map(|p| &p.passages).filter(|p| !p.callable && p.name.starts_with(|c: char| c.is_ascii_uppercase()));
        types.for_each(|t| compounds.read(&t.name));
        let things = profiles.iter().flat_map(|p| &p.plurals).map(String::as_str).collect();
        Usage { subjects: compounds.subjects(&things), roles: compounds.roles() }
    }
}

fn rescue_concentrated(profiles: &[Profile], dict: &Dict) -> HashSet<String> {
    let n = profiles.len().max(1) as f64;
    let mut df: HashMap<&str, u32> = HashMap::new();
    for p in profiles {
        for (term, (class, _)) in &p.terms {
            if dict.is_common(*class) {
                *df.entry(term.as_str()).or_insert(0) += 1;
            }
        }
    }
    df.into_iter()
        .filter(|(t, d)| {
            let repo = *d as f64 / n;
            let lib = dict.background_rate(t).max(1e-6);
            *d >= dict.keyness_min_files && repo / lib >= dict.keyness as f64
        })
        .map(|(t, _)| t.to_string())
        .collect()
}

fn build_modules(files: &mut [FileStat], n_cats: usize) -> Vec<Module> {
    let mut modules: Vec<Module> = vec![new_module(String::new(), 0, None, n_cats)];
    let mut by_path: HashMap<String, usize> = HashMap::from([(String::new(), 0)]);

    for (fi, f) in files.iter_mut().enumerate() {
        let mut chain = vec![0usize];
        let dirs: Vec<&str> = f.path.split('/').collect();
        let mut acc = String::new();
        for d in &dirs[..dirs.len() - 1] {
            if !acc.is_empty() {
                acc.push('/');
            }
            acc.push_str(d);
            let parent = *chain.last().unwrap();
            let id = match by_path.get(&acc) {
                Some(&id) => id,
                None => {
                    let id = modules.len();
                    let depth = modules[parent].depth + 1;
                    modules.push(new_module(acc.clone(), depth, Some(parent), n_cats));
                    modules[parent].children.push(id);
                    by_path.insert(acc.clone(), id);
                    id
                }
            };
            chain.push(id);
        }
        f.module = *chain.last().unwrap();
        for &m in &chain {
            let module = &mut modules[m];
            module.files.push(fi);
            module.lines += f.lines;
            for l in 0..3 {
                module.layers[l] += f.layers[l];
            }
            for (c, w) in f.cats.iter().enumerate() {
                module.cats[c] += w;
            }
            for &(t, w) in &f.terms {
                *module.terms.entry(t).or_insert(0.0) += w;
            }
        }
    }
    modules
}

fn new_module(path: String, depth: usize, parent: Option<usize>, n_cats: usize) -> Module {
    Module {
        path,
        depth,
        parent,
        children: vec![],
        files: vec![],
        lines: 0,
        layers: [0.0; 3],
        cats: vec![0.0; n_cats],
        terms: HashMap::new(),
    }
}

impl Corpus {
    pub fn is_infrastructure(&self, term: u32) -> bool {
        self.cat_infrastructure[self.vocab.cat[term as usize] as usize]
    }

    /// The technical categories in a per-category tally, heaviest first.
    pub fn technologies(&self, cats: &[f32]) -> Vec<(Cat, f32)> {
        let mut v: Vec<(Cat, f32)> = cats
            .iter()
            .enumerate()
            .filter(|(i, w)| **w > 0.0 && self.cat_layers[*i] == Layer::Technical)
            .map(|(i, w)| (i as Cat, *w))
            .collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v
    }

    /// The most telling terms of one file on one layer.
    pub fn speaks(&self, f: &FileStat, layer: Layer, n: usize) -> Vec<(u32, f32)> {
        self.top_terms(f.terms.iter().map(|(t, w)| (t, w)), |l| l == layer, n)
    }

    /// The most telling terms of one module on one layer.
    pub fn module_speaks(&self, m: &Module, layer: Layer, n: usize) -> Vec<(u32, f32)> {
        self.top_terms(m.terms.iter(), |l| l == layer, n)
    }

    pub fn names(&self, terms: &[(u32, f32)], n: usize) -> Vec<String> {
        terms.iter().take(n).map(|(t, _)| self.vocab.terms[*t as usize].clone()).collect()
    }

    /// Highest-scoring terms of a weighted bag, scored by weight × idf.
    pub fn top_terms<'a>(
        &self,
        terms: impl IntoIterator<Item = (&'a u32, &'a f32)>,
        keep: impl Fn(Layer) -> bool,
        n: usize,
    ) -> Vec<(u32, f32)> {
        let nf = self.files.len();
        let mut v: Vec<(u32, f32)> = terms
            .into_iter()
            .filter(|(t, _)| keep(self.vocab.layer[**t as usize]))
            .map(|(&t, &w)| (t, w * self.vocab.idf(t, nf)))
            .collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        v.truncate(n);
        v
    }
}
