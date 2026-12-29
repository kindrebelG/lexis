//! `lexis about`: everything the repository has on one subject.

use super::model::{code, opened, Words};
use super::output::say;
use super::wiring::dictionary;
use anyhow::Result;
use lexis_insight::about::about as find;
use std::collections::BTreeMap;
use std::path::Path;

pub fn about(path: &Path, subject: &str, tests: bool, most: usize) -> Result<String> {
    let mut out = String::new();
    let (files, model) = opened(path, tests)?;
    let found = find(&model, subject, &Words(dictionary(&[])?));
    let mut defined: BTreeMap<u32, Vec<_>> = BTreeMap::new();
    found.named.iter().for_each(|n| defined.entry(n.at.file).or_default().push(n));
    let mut used: BTreeMap<u32, Vec<_>> = BTreeMap::new();
    found.users.iter().for_each(|(by, lines)| used.entry(by.file).or_default().push((by, lines)));
    let unplaced: usize = found.unplaced.values().map(|l| l.len()).sum();
    say!(out, 
        "`{subject}`: {} definitions named after it in {} files; {} others use them in {} files; {unplaced} more lines name it",
        found.named.len(), defined.len(), found.users.len(), used.len()
    );

    say!(out, "\nDefined");
    let mut left = most;
    for (file, mut at) in most_first(defined, |n| n.iter().map(|n| n.users + 1).sum()) {
        if left == 0 {
            break;
        }
        let path = &model.paths[file as usize];
        say!(out, "  {path}");
        at.sort_by_key(|n| std::cmp::Reverse(n.users));
        at.truncate(left);
        left -= at.len();
        at.sort_by_key(|n| n.at);
        for n in at {
            say!(out, "    {:>5} {}   [{} use it]", model.line(n.at), code(&files, path, model.line(n.at)), n.users);
        }
    }
    omitted(&mut out, found.named.len(), most);

    say!(out, "\nUsed by, with the lines");
    let mut left = most;
    for (file, by) in most_first(used, |by| by.iter().map(|(_, l)| l.len()).sum()) {
        if left == 0 {
            break;
        }
        let shown: Vec<String> = by.iter().take(left).map(|(p, lines)| {
            let name = if p.node == 0 { "(file)" } else { model.name(**p) };
            format!("{name} {}", some(lines.iter()))
        }).collect();
        left -= shown.len();
        say!(out, "  {}: {}", model.paths[file as usize], shown.join("; "));
    }
    omitted(&mut out, found.users.len(), most);

    if unplaced > 0 {
        say!(out, "\nNamed here too, but what it refers to is not known");
        for (file, lines) in most_first(found.unplaced, |l| l.len()).into_iter().take(most / 2) {
            say!(out, "  {}: {}", model.paths[file as usize], some(lines.iter()));
        }
    }
    let scope = if tests { "" } else { " Test files are left out; add --tests to see them." };
    say!(out, "\nRead from the syntax tree. Text, templates, queries and settings are not in it.{scope}");
    Ok(out)
}

fn most_first<T>(by: BTreeMap<u32, T>, size: impl Fn(&T) -> usize) -> Vec<(u32, T)> {
    let mut out: Vec<_> = by.into_iter().collect();
    out.sort_by_key(|(file, t)| (std::cmp::Reverse(size(t)), *file));
    out
}

/// The first lines, and how many more.
fn some<'a>(lines: impl ExactSizeIterator<Item = &'a u32>) -> String {
    let more = lines.len().saturating_sub(8);
    let shown: Vec<String> = lines.take(8).map(u32::to_string).collect();
    shown.join(",") + &if more > 0 { format!(" and {more} more") } else { String::new() }
}

fn omitted(out: &mut String, all: usize, most: usize) {
    if all > most {
        say!(out, "  ... {} more; ask for something narrower, or --most {all}", all - most);
    }
}
