//! Contexts that somebody named. Names, paths and links do not give the
//! contexts of code that is laid out by layers (`eval/field/LEVELS.md`); told
//! what they are, in a line each, they do say where most files belong.
//!
//! A file is drawn to a context by the words of its path, by what its code
//! speaks of, and then by where its neighbours and those it is linked to go.

use crate::core::corpus::Corpus;
use crate::core::audit::links::graph::Links;
use crate::core::audit::links::places::directory;
use crate::core::vocabulary::words::parts;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// A word of the description counts this much of a word of the name.
const DESCRIBED: f64 = 0.3;
/// Shorter words of a description are its grammar.
const LETTERS: usize = 4;
/// What the code speaks of counts this much of what the path says.
const SPOKEN: f64 = 0.5;
/// A word in more than this share of the paths says nothing.
const COMMON: f64 = 0.5;
/// How often files ask their neighbours.
const ROUNDS: usize = 5;
const GRAMMAR: &[&str] = &["and", "or", "of", "the", "to", "in", "for", "with", "other", "own", "app", "general"];

pub struct Wanted {
    pub name: String,
    pub about: String,
}

/// `billing: invoices, payments and refunds`, one context a line.
pub fn parse(text: &str) -> Result<Vec<Wanted>, String> {
    let mut found: Vec<Wanted> = vec![];
    for (n, line) in text.lines().enumerate().map(|(n, l)| (n + 1, l.trim())).filter(|l| !l.1.is_empty() && !l.1.starts_with('#')) {
        let (name, about) = line.split_once(':').unwrap_or((line, ""));
        let name = name.trim();
        if telling(name).is_empty() {
            return Err(format!("line {n}: a context needs a name with a word in it"));
        }
        if found.iter().any(|w| w.name == name) {
            return Err(format!("line {n}: `{name}` is there twice"));
        }
        found.push(Wanted { name: name.to_string(), about: about.trim().to_string() });
    }
    if found.len() < 2 { Err("name at least two contexts, one a line: `billing: invoices, payments and refunds`".into()) } else { Ok(found) }
}

pub struct Named {
    pub name: String,
    pub files: Vec<usize>,
    /// The directories its files lie in, with how many, most first.
    pub across: Vec<(String, usize)>,
    /// Other contexts it takes from: index, links. Most first.
    pub uses: Vec<(usize, usize)>,
}

#[derive(Default)]
pub struct Placed {
    pub contexts: Vec<Named>,
    /// Files that nothing draws anywhere.
    pub unplaced: usize,
}

fn telling(text: &str) -> BTreeSet<String> {
    parts(text).into_iter().filter(|w| w.chars().count() > 1 && !GRAMMAR.contains(&w.as_str())).collect()
}

pub fn place(corpus: &Corpus, links: &Links, wanted: &[Wanted]) -> Placed {
    let all = corpus.files.len();
    let path = |f: usize| corpus.files[f].path.as_str();
    let (pull, near) = (pulls(corpus, links, wanted), neighbours(links, all));
    let mut beside: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    (0..all).for_each(|f| beside.entry(directory(path(f))).or_default().push(f));
    let mut now = pull.clone();
    for _ in 0..ROUNDS {
        let mut usual: HashMap<&str, Vec<f64>> = HashMap::new();
        for (place, files) in &beside {
            let mut sum = vec![0.0; wanted.len()];
            files.iter().for_each(|&f| add(&mut sum, &now[f], 1.0 / files.len() as f64));
            usual.insert(place, sum);
        }
        now = (0..all)
            .map(|f| {
                let mut next = pull[f].clone();
                near[f].iter().for_each(|(other, weight)| add(&mut next, &now[*other], *weight));
                add(&mut next, &usual[directory(path(f))], 1.0);
                whole(next)
            })
            .collect();
    }
    let home: Vec<Option<usize>> = now.iter().map(|pull| (0..pull.len()).filter(|&c| pull[c] > 0.0).max_by(|&a, &b| pull[a].total_cmp(&pull[b]).then(b.cmp(&a)))).collect();
    let mut taken: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (user, used) in links.uses.keys() {
        if let (Some(a), Some(b)) = (home[*user], home[*used]) {
            if a != b {
                *taken.entry((a, b)).or_insert(0) += 1;
            }
        }
    }
    let context = |(c, w): (usize, &Wanted)| {
        let files: Vec<usize> = (0..all).filter(|&f| home[f] == Some(c)).collect();
        let mut places: BTreeMap<&str, usize> = BTreeMap::new();
        files.iter().for_each(|&f| *places.entry(directory(path(f))).or_insert(0) += 1);
        let mut across: Vec<(String, usize)> = places.into_iter().map(|(p, n)| (p.to_string(), n)).collect();
        across.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        let mut uses: Vec<(usize, usize)> = taken.range((c, 0)..(c + 1, 0)).map(|(l, n)| (l.1, *n)).collect();
        uses.sort_by_key(|u| (std::cmp::Reverse(u.1), u.0));
        Named { name: w.name.clone(), files, across, uses }
    };
    Placed { contexts: wanted.iter().enumerate().map(context).collect(), unplaced: home.iter().filter(|h| h.is_none()).count() }
}

fn add(to: &mut [f64], from: &[f64], weight: f64) {
    to.iter_mut().zip(from).for_each(|(t, f)| *t += f * weight);
}

fn whole(mut pull: Vec<f64>) -> Vec<f64> {
    let sum: f64 = pull.iter().sum();
    if sum > 0.0 {
        pull.iter_mut().for_each(|p| *p /= sum);
    }
    pull
}

/// How much each file is drawn to each context by itself.
fn pulls(corpus: &Corpus, links: &Links, wanted: &[Wanted]) -> Vec<Vec<f64>> {
    let all = corpus.files.len();
    // word -> the contexts it stands for, and how much. Shared by many, it says less.
    let mut stands: BTreeMap<String, Vec<(usize, f64)>> = BTreeMap::new();
    for (c, w) in wanted.iter().enumerate() {
        let name = telling(&w.name);
        let about = telling(&w.about).into_iter().filter(|x| x.chars().count() >= LETTERS && !name.contains(x)).map(|x| (x, DESCRIBED));
        name.iter().map(|x| (x.clone(), 1.0)).chain(about).for_each(|(x, much)| stands.entry(x).or_default().push((c, much)));
    }
    let segments: Vec<Vec<BTreeSet<String>>> = (0..all).map(|f| segments(&corpus.files[f].path)).collect();
    let mut named: HashMap<&str, usize> = HashMap::new();
    for path in &segments {
        path.iter().flatten().collect::<BTreeSet<_>>().into_iter().for_each(|w| *named.entry(w).or_insert(0) += 1);
    }
    let spoken: Vec<BTreeMap<String, f64>> = links.namings.iter().map(|n| {
        let mut words = BTreeMap::new();
        let names = n.mentions.keys().map(|m| (m, 1.0)).chain(n.declared.iter().map(|d| (&d.name, 2.0)));
        names.for_each(|(name, much)| parts(name).into_iter().collect::<BTreeSet<_>>().into_iter().for_each(|w| *words.entry(w).or_insert(0.0) += much));
        words
    }).collect();
    let mut speak: HashMap<&str, usize> = HashMap::new();
    spoken.iter().flat_map(BTreeMap::keys).for_each(|w| *speak.entry(w).or_insert(0) += 1);
    let draw = |to: &mut [f64], word: &str, much: f64| {
        if let Some(contexts) = stands.get(word) {
            contexts.iter().for_each(|(c, x)| to[*c] += x / contexts.len() as f64 * much);
        }
    };
    (0..all)
        .map(|f| {
            let (mut path, mut code) = (vec![0.0; wanted.len()], vec![0.0; wanted.len()]);
            for word in segments[f].iter().flatten().filter(|w| named[w.as_str()] as f64 <= COMMON * all as f64) {
                draw(&mut path, word, (all as f64 / named[word.as_str()] as f64).ln());
            }
            for (word, times) in &spoken[f] {
                draw(&mut code, word, times * ((all + 1) as f64 / (1 + speak[word.as_str()]) as f64).ln());
            }
            add(&mut path, &whole(code), SPOKEN);
            whole(path)
        })
        .collect()
}

/// The words of each directory on the way, and those of the file's name.
fn segments(path: &str) -> Vec<BTreeSet<String>> {
    let name = path.rsplit('/').next().unwrap_or(path);
    directory(path).split('/').chain([name.split('.').next().unwrap_or(name)]).map(|s| parts(s).into_iter().collect()).collect()
}

/// The files each is linked to, with weights that make one together. What
/// everybody uses says little about any of them.
fn neighbours(links: &Links, all: usize) -> Vec<Vec<(usize, f64)>> {
    let (mut takes, mut taken) = (vec![0usize; all], vec![0usize; all]);
    for (user, used) in links.uses.keys() {
        takes[*user] += 1;
        taken[*used] += 1;
    }
    let mut near: Vec<Vec<(usize, f64)>> = vec![vec![]; all];
    for &(user, used) in links.uses.keys() {
        let weight = 1.0 / ((takes[user] * taken[used]) as f64).sqrt();
        near[user].push((used, weight));
        near[used].push((user, weight));
    }
    for n in &mut near {
        let sum: f64 = n.iter().map(|x| x.1).sum();
        n.iter_mut().for_each(|x| x.1 /= sum);
    }
    near
}
