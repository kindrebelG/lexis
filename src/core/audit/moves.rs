//! Files a change moved or renamed: one is gone, and another holds nearly the
//! same. The lines that bring names in are left out, since a move changes them,
//! and comments, which many files share.

use crate::core::reading::imports::Imports;
use crate::core::reading::language::Lang;
use crate::core::reading::scanner;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

/// Of the lines of two files, this share is in both.
const SAME: f32 = 0.8;
/// With fewer lines of their own, they must have the very same ones.
const FEW: usize = 5;

pub struct Document<'a> {
    pub path: &'a str,
    pub text: &'a str,
    pub lang: &'a Lang,
}

/// What a file says of its own, sorted: what holds a word, is no comment and
/// brings no name in.
fn own_lines<'a>(d: &Document<'a>) -> Vec<&'a str> {
    let bare = scanner::bare(d.text, d.lang);
    let code = bare.without_comments.clone();
    let imports = Imports::among(bare);
    let mut at = 0;
    let mut out = vec![];
    for line in code.split_inclusive('\n') {
        let begins = at + line.len() - line.trim_start().len();
        at += line.len();
        let line = line.trim();
        if line.contains(char::is_alphanumeric) && !imports.contains(begins) {
            out.push(&d.text[begins..begins + line.len()]);
        }
    }
    out.sort_unstable();
    out
}

/// Nothing is left of its own: at most a way to where things are now.
pub fn holds_nothing(d: &Document) -> bool {
    own_lines(d).is_empty()
}

fn in_both(a: &[&str], b: &[&str]) -> usize {
    let (mut i, mut j, mut both) = (0, 0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => (i, j, both) = (i + 1, j + 1, both + 1),
        }
    }
    both
}

/// How much two files are the same one, when they are.
fn likeness(a: (&Document, &[&str]), b: (&Document, &[&str])) -> Option<f32> {
    if a.0.text == b.0.text {
        return (!a.0.text.trim().is_empty()).then_some(2.0);
    }
    let (x, y) = (a.1, b.1);
    if x == y {
        // One line, such as `'use client'`, is said by many.
        return (x.len() > 1 || !x.is_empty() && name(a.0.path) == name(b.0.path)).then_some(1.0);
    }
    if x.len().min(y.len()) < FEW {
        return None;
    }
    let share = 2.0 * in_both(x, y) as f32 / (x.len() + y.len()) as f32;
    (share >= SAME).then_some(share)
}

fn name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

/// How many steps two paths share, from their ends.
fn ending(a: &str, b: &str) -> usize {
    a.rsplit('/').zip(b.rsplit('/')).take_while(|(x, y)| x == y).count()
}

/// New path -> the path it had. Each file that is gone went to one place.
pub fn moved(gone: &[Document], new: &[Document]) -> BTreeMap<String, String> {
    let were: Vec<Vec<&str>> = gone.par_iter().map(own_lines).collect();
    let mut pairs: Vec<(f32, bool, usize, &str, &str)> = new
        .par_iter()
        .flat_map_iter(|n| {
            let lines = own_lines(n);
            let found: Vec<_> = gone.iter().zip(&were).filter_map(|(g, w)| Some((likeness((g, w), (n, &lines))?, name(g.path) == name(n.path), ending(g.path, n.path), g.path, n.path))).collect();
            found
        })
        .collect();
    // The likest first; of equals, the one that kept its name and its place.
    pairs.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| (b.1, b.2).cmp(&(a.1, a.2))).then_with(|| (a.3, a.4).cmp(&(b.3, b.4))));
    let mut left: BTreeSet<&str> = BTreeSet::new();
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for (_, _, _, from, to) in pairs {
        if !out.contains_key(to) && left.insert(from) {
            out.insert(to.to_string(), from.to_string());
        }
    }
    out
}
