//! The report as readers see it: names instead of ids, two decimals, and a
//! stable JSON shape shared by every renderer.

use crate::core::analysis::Analysis;
use crate::core::declarations;
use crate::core::contexts::Context;
use crate::core::abstraction::{Level, Together};
use crate::core::corpus::{Corpus, FileStat, Module};
use crate::core::vocabulary::dictionary::Layer;
use serde::Serialize;
use std::collections::HashMap;

/// `[term, category, score]`
pub type TermW = (String, u16, f32);

#[derive(Serialize)]
pub struct Report {
    pub tool: &'static str,
    pub version: &'static str,
    pub name: String,
    pub root: String,
    pub stats: Stats,
    pub categories: Vec<CategoryOut>,
    pub layers: [f32; 3],
    /// Declared names: [business, both, machine, plain].
    pub names: [u32; 4],
    pub altitude: Option<f32>,
    pub modules: Vec<ModuleOut>,
    pub files: Vec<FileOut>,
    pub contexts: Vec<ContextOut>,
    pub map: Vec<MapOut>,
    /// Share of the files that keep business and machine apart.
    pub apart: Option<f32>,
    /// The files that do both, those with most of both first.
    pub mixed: Vec<usize>,
}

#[derive(Serialize)]
pub struct Stats {
    pub files: usize,
    pub skipped: usize,
    pub lines: u64,
    pub vocabulary: usize,
    pub domain_vocabulary: usize,
    pub keywords: u64,
    pub backend: String,
    pub similarity_on_gpu: bool,
    pub context_dims: usize,
    pub timings: Vec<(String, f64)>,
}

#[derive(Serialize)]
pub struct CategoryOut {
    pub name: String,
    pub layer: &'static str,
    pub weight: f32,
}

#[derive(Serialize)]
pub struct ModuleOut {
    pub path: String,
    pub depth: usize,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub files: Vec<usize>,
    pub lines: u32,
    pub layers: [f32; 3],
    /// Declared names: [business, both, machine, plain].
    pub names: [u32; 4],
    pub altitude: Option<f32>,
    pub cats: Vec<(u16, f32)>,
    pub top: Vec<TermW>,
    pub tech: Vec<TermW>,
    pub contexts: Vec<(usize, usize)>,
    pub apart: Option<f32>,
    pub mixed: usize,
}

#[derive(Serialize)]
pub struct FileOut {
    pub path: String,
    pub lang: &'static str,
    pub lines: u32,
    pub layers: [f32; 3],
    pub altitude: Option<f32>,
    pub cats: Vec<(u16, f32)>,
    pub top: Vec<TermW>,
    pub tech: Vec<TermW>,
    pub ctx: Option<usize>,
    pub module: usize,
    /// For a file that does both: its names about the subject, and what it
    /// asks of the machine.
    pub mixes: Option<[Vec<String>; 2]>,
}

#[derive(Serialize)]
pub struct ContextOut {
    pub id: usize,
    pub label: Vec<String>,
    pub files: Vec<usize>,
    pub cohesion: f32,
    pub altitude: Option<f32>,
    pub home: String,
    pub spread: usize,
}

#[derive(Serialize)]
pub struct MapOut {
    pub t: String,
    pub cat: u16,
    pub x: f32,
    pub y: f32,
    pub ctx: Option<usize>,
    pub w: f32,
}

fn round(x: f32) -> f32 {
    (x * 100.0).round() / 100.0
}

fn layer_name(l: Layer) -> &'static str {
    match l {
        Layer::Domain => "domain",
        Layer::Generic => "generic",
        Layer::Technical => "technical",
    }
}

fn weighted(c: &Corpus, terms: Vec<(u32, f32)>) -> Vec<TermW> {
    terms.into_iter().map(|(t, w)| (c.vocab.terms[t as usize].clone(), c.vocab.cat[t as usize], round(w))).collect()
}

fn technologies(c: &Corpus, cats: &[f32]) -> Vec<(u16, f32)> {
    c.technologies(cats).into_iter().map(|(i, w)| (i, round(w))).collect()
}

fn names<'a>(c: &Corpus, files: impl Iterator<Item = &'a FileStat>) -> [u32; 4] {
    let n = declarations::of_files(c, files);
    [n.business, n.both, n.machine, n.plain]
}

pub fn present(a: &Analysis) -> Report {
    let c = &a.corpus;
    let mut layers = [0f32; 3];
    let mut cat_weight = vec![0f32; c.cat_names.len()];
    for f in &c.files {
        layers.iter_mut().zip(&f.layers).for_each(|(sum, w)| *sum += w);
        cat_weight.iter_mut().zip(&f.cats).for_each(|(sum, w)| *sum += w);
    }
    Report {
        tool: "lexis",
        version: env!("CARGO_PKG_VERSION"),
        name: a.name.clone(),
        root: a.location.clone(),
        stats: stats(a),
        categories: (0..c.cat_names.len())
            .map(|i| CategoryOut { name: c.cat_names[i].clone(), layer: layer_name(c.cat_layers[i]), weight: round(cat_weight[i]) })
            .collect(),
        layers: layers.map(round),
        names: names(c, c.files.iter()),
        altitude: a.abstraction.modules[0].altitude.map(round),
        modules: c.modules.iter().zip(&a.abstraction.modules).map(|(m, l)| module(a, m, l)).collect(),
        files: c.files.iter().enumerate().map(|(i, f)| file(a, i, f)).collect(),
        contexts: a.contexts.contexts.iter().enumerate().map(|(i, k)| context(a, i, k)).collect(),
        map: a
            .map
            .iter()
            .map(|m| MapOut {
                t: c.vocab.terms[m.term as usize].clone(),
                cat: c.vocab.cat[m.term as usize],
                x: round(m.x * 100.0) / 100.0,
                y: round(m.y * 100.0) / 100.0,
                ctx: m.ctx,
                w: round(m.weight),
            })
            .collect(),
        apart: a.abstraction.modules[0].apart().map(round),
        mixed: mixed(&a.abstraction.files),
    }
}

fn mixed(files: &[Level]) -> Vec<usize> {
    let least = |f: &usize| files[*f].subject.len().min(files[*f].machine.len());
    let mut found: Vec<usize> = (0..files.len()).filter(|&f| files[f].is_mixed()).collect();
    found.sort_by_key(|f| (std::cmp::Reverse(least(f)), *f));
    found
}

fn stats(a: &Analysis) -> Stats {
    let c = &a.corpus;
    Stats {
        files: c.files.len(),
        skipped: c.skipped,
        lines: c.files.iter().map(|f| f.lines as u64).sum(),
        vocabulary: c.vocab.len(),
        domain_vocabulary: c.vocab.layer.iter().filter(|l| **l == Layer::Domain).count(),
        keywords: c.files.iter().map(|f| f.keywords as u64).sum(),
        backend: a.engine.clone(),
        similarity_on_gpu: a.accelerated,
        context_dims: a.contexts.dims,
        timings: a.timings.clone(),
    }
}

fn module(a: &Analysis, m: &Module, level: &Together) -> ModuleOut {
    let c = &a.corpus;
    let mut contexts: HashMap<usize, usize> = HashMap::new();
    for k in m.files.iter().filter_map(|&f| a.contexts.file_ctx[f]) {
        *contexts.entry(k).or_insert(0) += 1;
    }
    let mut contexts: Vec<(usize, usize)> = contexts.into_iter().collect();
    contexts.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ModuleOut {
        path: m.path.clone(),
        depth: m.depth,
        parent: m.parent,
        children: m.children.clone(),
        files: m.files.clone(),
        lines: m.lines,
        layers: m.layers.map(round),
        names: names(c, m.files.iter().map(|&f| &c.files[f])),
        altitude: level.altitude.map(round),
        cats: technologies(c, &m.cats),
        top: weighted(c, c.module_speaks(m, Layer::Domain, 14)),
        tech: weighted(c, c.module_speaks(m, Layer::Technical, 8)),
        contexts,
        apart: level.apart().map(round),
        mixed: level.mixed,
    }
}

fn file(a: &Analysis, i: usize, f: &FileStat) -> FileOut {
    let c = &a.corpus;
    let level = &a.abstraction.files[i];
    FileOut {
        path: f.path.clone(),
        lang: f.lang,
        lines: f.lines,
        layers: f.layers.map(round),
        altitude: level.altitude().map(round),
        cats: technologies(c, &f.cats),
        top: weighted(c, c.speaks(f, Layer::Domain, 10)),
        tech: weighted(c, c.speaks(f, Layer::Technical, 6)),
        ctx: a.contexts.file_ctx[i],
        module: f.module,
        mixes: level.is_mixed().then(|| [level.subject.clone(), level.machine.clone()]),
    }
}

fn context(a: &Analysis, id: usize, k: &Context) -> ContextOut {
    let c = &a.corpus;
    ContextOut {
        id,
        label: c.names(&k.label, 8),
        files: k.files.clone(),
        cohesion: round(k.cohesion),
        altitude: a.abstraction.together(k.files.iter().copied()).altitude.map(round),
        home: c.modules[k.home].path.clone(),
        spread: k.spread,
    }
}
