//! Bounded contexts: the division of the directory tree that keeps most of
//! what belongs together in one part. Belonging has two witnesses of equal
//! weight, links between files and words they share; the tree only says which
//! divisions are possible. Every one of them is considered, so the result is
//! the best there is and depends on no starting point.
//!
//! A part is worth its evidence inside minus what chance would put there
//! (Newman's modularity), which is why neither the whole nor single
//! directories win by default.
//!
//! Parts of one name, `shop/order` and `api/order`, are joined when more ties
//! them than chance would.

use super::Scene;
use crate::core::audit::links::places::{ancestors, directory};
use crate::core::vocabulary::words::{parts, singular};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};

/// Words in more than this share of files belong to nobody.
const COMMON: f64 = 0.25;
/// Files a file is compared with: those most like it.
const NEAREST: usize = 8;
const ALIKE: f64 = 0.08;
/// Fewer files are a part, but too few to call it a context.
const FILES: usize = 3;
/// A division worth this much is a clear one. Real networks are said to have
/// 0.3 to 0.7; below 0.5 the parts were smaller than readers draw them.
const CLEAR: f64 = 0.5;

pub struct Context {
    pub path: String,
    /// Only the files right in it: the directories below are contexts of
    /// their own.
    pub flat: bool,
    pub files: Vec<usize>,
    /// The directories it is spread over, when it is more than one.
    pub across: Vec<String>,
    /// Words it uses more than the others do, the most telling first.
    pub about: Vec<String>,
    /// Of the links its files have, the share that stay inside.
    pub inside: Option<f32>,
    /// Other contexts it takes from, with the number of links, most first.
    pub uses: Vec<(usize, usize)>,
}

type Edges = BTreeMap<(usize, usize), f64>;

pub fn find(s: &Scene) -> Vec<Context> {
    let words = spoken(s);
    let mut evidence = Edges::new();
    for witness in [linked(s), alike(&words)] {
        let all: f64 = witness.values().sum();
        witness.into_iter().filter(|_| all > 0.0).for_each(|(pair, w)| *evidence.entry(pair).or_insert(0.0) += w / all);
    }
    if evidence.is_empty() {
        return vec![];
    }
    let paths: Vec<&str> = (0..s.corpus.files.len()).map(|f| s.path(f)).collect();
    let mut divided: Vec<Part> = joined(divide_deep(&paths, &evidence), &evidence).into_iter().filter(|p| p.files.len() >= FILES).collect();
    divided.sort_by_key(|p| (std::cmp::Reverse(p.files.len()), p.path.clone(), p.flat));
    describe(s, &words, divided)
}

/// Links between files. A file everybody uses ties nobody to anybody.
fn linked(s: &Scene) -> Edges {
    let mut users: HashMap<usize, f64> = HashMap::new();
    s.links.uses.keys().for_each(|l| *users.entry(l.1).or_insert(0.0) += 1.0);
    let mut out = Edges::new();
    for &(a, b) in s.links.uses.keys() {
        *out.entry((a.min(b), a.max(b))).or_insert(0.0) += 1.0 / users[&b].sqrt();
    }
    out
}

/// The words in the names of each file, with the number of names they are in.
/// What imports say is left out: it repeats the paths.
fn spoken(s: &Scene) -> Vec<BTreeMap<String, f64>> {
    let of = |n: &crate::core::reading::naming::Naming| {
        let mut words = BTreeMap::new();
        let names: BTreeSet<&str> = n.declared.iter().map(|d| d.name.as_str()).chain(n.mentions.iter().filter(|m| !m.1.brought).map(|m| m.0.as_str())).collect();
        names.into_iter().flat_map(parts).filter(|w| w.len() > 2).for_each(|w| *words.entry(w).or_insert(0.0) += 1.0);
        words
    };
    s.links.namings.par_iter().map(of).collect()
}

/// Each file with those most like it in the words they use.
fn alike(words: &[BTreeMap<String, f64>]) -> Edges {
    let mut holders: BTreeMap<&str, Vec<(usize, f64)>> = BTreeMap::new();
    for (f, of) in words.iter().enumerate() {
        of.iter().for_each(|(w, n)| holders.entry(w).or_default().push((f, 1.0 + n.ln())));
    }
    let count = words.len() as f64;
    holders.retain(|_, h| h.len() >= 2 && h.len() as f64 <= (COMMON * count).max(2.0));
    let mut size = vec![0f64; words.len()];
    for h in holders.values_mut() {
        let rare = (count / h.len() as f64).ln();
        for (f, w) in h {
            *w *= rare;
            size[*f] += *w * *w;
        }
    }
    // One slot for each file, used again for the next: most files share a word
    // with most others, and a tree of them would be built for every one.
    let nearest = |(like, met): &mut (Vec<f64>, Vec<usize>), f: usize| {
        for h in words[f].keys().filter_map(|w| holders.get(w.as_str())) {
            let own = h.binary_search_by_key(&f, |x| x.0).map_or(0.0, |i| h[i].1);
            for (o, w) in h.iter().filter(|x| x.0 != f) {
                if like[*o] == 0.0 {
                    met.push(*o);
                }
                like[*o] += own * w;
            }
        }
        let most = |a: &(usize, f64), b: &(usize, f64)| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0));
        let mut found: Vec<(usize, f64)> = met.drain(..).map(|o| (o, std::mem::take(&mut like[o]) / (size[f] * size[o]).sqrt())).filter(|x| x.1 > ALIKE).collect();
        if found.len() > NEAREST {
            found.select_nth_unstable_by(NEAREST - 1, most);
            found.truncate(NEAREST);
        }
        found.sort_by(most);
        found
    };
    let nearest: Vec<Vec<(usize, f64)>> = (0..words.len()).into_par_iter().map_init(|| (vec![0.0; words.len()], vec![]), nearest).collect();
    let mut out = Edges::new();
    for (f, like) in nearest.into_iter().enumerate() {
        like.into_iter().for_each(|(o, w)| *out.entry((f.min(o), f.max(o))).or_insert(0.0) += w);
    }
    out
}

struct Part {
    path: String,
    flat: bool,
    files: Vec<usize>,
}

/// In a large collection a part has to be large as well to be worth something
/// (modularity's resolution limit). So each part is looked at again by
/// itself, and divided when that is worth as much as a clear division is.
fn divide_deep(paths: &[&str], evidence: &Edges) -> Vec<Part> {
    let mut out = vec![];
    for part in divide(paths, evidence) {
        let within: HashMap<usize, usize> = part.files.iter().enumerate().map(|(i, f)| (*f, i)).collect();
        let own: Edges = evidence.iter().filter_map(|((a, b), w)| Some(((*within.get(a)?, *within.get(b)?), *w))).collect();
        if part.flat || part.files.len() == paths.len() || own.is_empty() {
            out.push(part);
            continue;
        }
        let own_paths: Vec<&str> = part.files.iter().map(|&f| paths[f]).collect();
        let mut parts = divide(&own_paths, &own);
        if parts.len() < 2 || worth_of(&parts, &own) < CLEAR {
            out.push(part);
            continue;
        }
        parts = divide_deep(&own_paths, &own);
        parts.iter_mut().for_each(|p| p.files.iter_mut().for_each(|f| *f = part.files[*f]));
        out.extend(parts);
    }
    out
}

/// What a division is worth: evidence inside its parts, minus chance.
fn worth_of(parts: &[Part], evidence: &Edges) -> f64 {
    let all: f64 = evidence.values().sum();
    let of: HashMap<usize, usize> = parts.iter().enumerate().flat_map(|(i, p)| p.files.iter().map(move |f| (*f, i))).collect();
    let mut tied = vec![(0.0, 0.0); parts.len()];
    for ((a, b), w) in evidence {
        tied[of[a]].1 += w;
        tied[of[b]].1 += w;
        if of[a] == of[b] {
            tied[of[a]].0 += w;
        }
    }
    tied.iter().map(|(inside, touching)| inside / all - (touching / (2.0 * all)).powi(2)).sum()
}

/// What a directory is called, whatever its number and case.
fn plain(name: &str) -> String {
    singular(&name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>()).into_owned()
}

/// Parts of the same name in different places, `shop/order` and `api/order`,
/// are one when more ties them than chance would.
fn joined(mut parts: Vec<Part>, evidence: &Edges) -> Vec<Part> {
    let all: f64 = evidence.values().sum();
    let mut of: Vec<usize> = vec![0; parts.iter().map(|p| p.files.len()).sum()];
    parts.iter().enumerate().for_each(|(i, p)| p.files.iter().for_each(|&f| of[f] = i));
    let mut touching = vec![0.0; parts.len()];
    let mut between: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for ((a, b), w) in evidence {
        let (a, b) = (of[*a], of[*b]);
        touching[a] += w;
        touching[b] += w;
        *between.entry((a.min(b), a.max(b))).or_insert(0.0) += w;
    }
    // `ui/src` is called `ui`.
    let called = |path: &str| path.rsplit('/').find(|n| !["src", "lib", "main"].contains(n)).map(plain).unwrap_or_default();
    let names: Vec<String> = parts.iter().map(|p| if p.flat { String::new() } else { called(&p.path) }).collect();
    // Largest part first, so that the others come to it.
    let mut order: Vec<usize> = (0..parts.len()).filter(|&i| !names[i].is_empty()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(parts[i].files.len()), i));
    for (n, &i) in order.iter().enumerate() {
        for &j in &order[n + 1..] {
            let tie = between.get(&(i.min(j), i.max(j))).copied().unwrap_or(0.0);
            if names[i] == names[j] && !parts[i].files.is_empty() && tie / all > touching[i] * touching[j] / (2.0 * all * all) {
                let files = std::mem::take(&mut parts[j].files);
                parts[i].files.extend(files);
                parts[i].files.sort_unstable();
                touching[i] += touching[j];
            }
        }
    }
    parts.retain(|p| !p.files.is_empty());
    parts
}

/// How many of these files each directory holds, at any depth.
fn holding<'a>(paths: impl Iterator<Item = &'a str>) -> HashMap<&'a str, usize> {
    let mut held = HashMap::new();
    paths.flat_map(ancestors).for_each(|p| *held.entry(p).or_insert(0) += 1);
    held
}

/// The fewest directories that hold these files and no others.
/// `held` says how many files each directory holds in all.
fn spread(files: &[usize], paths: &[&str], held: &HashMap<&str, usize>) -> Vec<String> {
    let own = holding(files.iter().map(|&f| paths[f]));
    let top = |f: &usize| ancestors(paths[*f]).filter(|p| own[p] == held[p]).min_by_key(|p| p.len()).unwrap_or(directory(paths[*f])).to_string();
    files.iter().map(top).collect::<BTreeSet<_>>().into_iter().collect()
}

/// A directory: what is right in it, and all that is below it as well.
#[derive(Default)]
struct Place<'a> {
    files: Vec<usize>,
    below: BTreeSet<&'a str>,
    /// Evidence that stays inside, and all evidence its files have.
    here: (f64, f64),
    whole: (f64, f64),
}

/// Paths are in order. The best division of the tree, from the leaves up: a
/// directory stays whole unless its parts are worth more on their own.
fn divide(paths: &[&str], evidence: &Edges) -> Vec<Part> {
    let mut places: BTreeMap<&str, Place> = BTreeMap::new();
    for (f, path) in paths.iter().enumerate() {
        places.entry(directory(path)).or_default().files.push(f);
        let mut below = None;
        for place in ancestors(path) {
            places.entry(place).or_default().below.extend(below);
            below = Some(place);
        }
    }
    for (&(a, b), w) in evidence {
        for f in [a, b] {
            places.entry(directory(paths[f])).or_default().here.1 += w;
            ancestors(paths[f]).for_each(|p| places.entry(p).or_default().whole.1 += w);
        }
        if directory(paths[a]) == directory(paths[b]) {
            places.entry(directory(paths[a])).or_default().here.0 += w;
        }
        let both: BTreeSet<&str> = ancestors(paths[a]).collect();
        ancestors(paths[b]).filter(|p| both.contains(p)).for_each(|p| places.entry(p).or_default().whole.0 += w);
    }
    let all: f64 = evidence.values().sum();
    best(&places, "", all).1
}

fn best(places: &BTreeMap<&str, Place>, path: &str, all: f64) -> (f64, Vec<Part>) {
    let worth = |(inside, touching): (f64, f64)| inside / all - (touching / (2.0 * all)).powi(2);
    let place = &places[path];
    let mut apart = 0.0;
    let mut parts = vec![];
    for below in &place.below {
        let (w, p) = best(places, below, all);
        apart += w;
        parts.extend(p);
    }
    if !place.files.is_empty() {
        apart += worth(place.here);
        parts.push(Part { path: path.to_string(), flat: !place.below.is_empty(), files: place.files.clone() });
    }
    let whole = worth(place.whole);
    if whole < apart - 1e-9 {
        return (apart, parts);
    }
    let mut files: Vec<usize> = parts.into_iter().flat_map(|p| p.files).collect();
    files.sort_unstable();
    (whole, vec![Part { path: path.to_string(), flat: false, files }])
}

fn describe(s: &Scene, words: &[BTreeMap<String, f64>], divided: Vec<Part>) -> Vec<Context> {
    let of: HashMap<usize, usize> = divided.iter().enumerate().flat_map(|(i, p)| p.files.iter().map(move |f| (*f, i))).collect();
    let mut uses: Vec<BTreeMap<usize, usize>> = vec![BTreeMap::new(); divided.len()];
    let mut links = vec![(0usize, 0usize); divided.len()];
    for (user, used) in s.links.uses.keys() {
        let (a, b) = (of.get(user), of.get(used));
        a.into_iter().chain(b.filter(|_| a != b)).for_each(|&i| links[i].1 += 1);
        match (a, b) {
            (Some(&a), Some(&b)) if a == b => links[a].0 += 1,
            (Some(&a), Some(&b)) => *uses[a].entry(b).or_insert(0) += 1,
            _ => {}
        }
    }
    // The share of a context's files that say a word.
    let mut say: Vec<BTreeMap<&str, f64>> = vec![BTreeMap::new(); divided.len()];
    for (f, i) in &of {
        words[*f].keys().for_each(|w| *say[*i].entry(w).or_insert(0.0) += 1.0 / divided[*i].files.len() as f64);
    }
    let mut anywhere: BTreeMap<&str, f64> = BTreeMap::new();
    say.iter().flatten().for_each(|(w, n)| *anywhere.entry(w).or_insert(0.0) += (n * 1e6).round() / 1e6);
    let paths: Vec<&str> = (0..s.corpus.files.len()).map(|f| s.path(f)).collect();
    let about = |i: usize| {
        let others = (divided.len() - 1).max(1) as f64;
        let mut own: Vec<(&str, f64)> = say[i].iter().filter(|x| s.corpus.vocab.is_telling(x.0)).map(|(w, n)| (*w, n - (anywhere[w] - n) / others)).filter(|x| x.1 > 0.0).collect();
        own.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(b.0)));
        own.into_iter().take(5).map(|x| x.0.to_string()).collect()
    };
    let about: Vec<Vec<String>> = (0..divided.len()).map(about).collect();
    let held = holding(paths.iter().copied());
    let mut out = vec![];
    for (i, (part, about)) in divided.into_iter().zip(about).enumerate() {
        let mut uses: Vec<(usize, usize)> = std::mem::take(&mut uses[i]).into_iter().collect();
        uses.sort_by_key(|u| (std::cmp::Reverse(u.1), u.0));
        let inside = (links[i].1 > 0).then(|| links[i].0 as f32 / links[i].1 as f32);
        let mut across = if part.flat { vec![] } else { spread(&part.files, &paths, &held) };
        if across.len() < 2 {
            across.clear();
        }
        let path = if across.is_empty() && !part.flat { spread(&part.files, &paths, &held).pop().unwrap_or(part.path) } else { part.path };
        out.push(Context { path, flat: part.flat, files: part.files, across, about, inside, uses });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_directory_is_divided_where_the_evidence_parts() {
        let paths = ["app/billing/a", "app/billing/b", "app/billing/sub/c", "app/stock/d", "app/stock/e", "app/stock/f"];
        let tied = |pairs: &[(usize, usize)]| pairs.iter().map(|p| (*p, 1.0)).collect::<Edges>();
        let named = |e: Edges| divide(&paths, &e).into_iter().map(|p| (p.path, p.files.len())).collect::<Vec<_>>();
        let two = tied(&[(0, 1), (0, 2), (1, 2), (3, 4), (3, 5), (4, 5), (2, 3)]);
        assert_eq!(named(two), [("app/billing".to_string(), 3), ("app/stock".to_string(), 3)]);
        // All tied to all: one context, whatever the directories say.
        let one = tied(&(0..6).flat_map(|a| (a + 1..6).map(move |b| (a, b))).collect::<Vec<_>>());
        assert_eq!(named(one), [(String::new(), 6)]);
    }

    #[test]
    fn parts_of_one_name_join_when_something_ties_them() {
        let part = |path: &str, files: &[usize]| Part { path: path.into(), flat: false, files: files.to_vec() };
        let parts = || vec![part("shop/order", &[0, 1]), part("api/orders", &[2, 3]), part("api/user", &[4, 5])];
        let tied = |pairs: &[(usize, usize)]| pairs.iter().map(|p| (*p, 1.0)).collect::<Edges>();
        let sizes = |e: Edges| joined(parts(), &e).iter().map(|p| p.files.len()).collect::<Vec<_>>();
        assert_eq!(sizes(tied(&[(0, 1), (2, 3), (4, 5), (0, 2), (1, 3)])), [4, 2]);
        assert_eq!(sizes(tied(&[(0, 1), (2, 3), (4, 5), (0, 4), (2, 5)])), [2, 2, 2]);
        let packages = vec![part("ui/src", &[0, 1]), part("kernel/src", &[2, 3])];
        assert_eq!(joined(packages, &tied(&[(0, 1), (2, 3), (0, 2), (1, 3)])).len(), 2);
    }
}
