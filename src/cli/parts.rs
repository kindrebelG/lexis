//! `lexis parts`: how far each directory can be worked on by itself, and which
//! links between directories are new since they were last agreed on.

use super::model::{code, opened};
use super::output::say;
use anyhow::{bail, Context, Result};
use lexis::adapters::checkout::Checkout;
use lexis_insight::parts::{outside, Parts};
use lexis_insight::Modules;
use lexis_model::{Model, Place};
use lexis_tree::Kind;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct PartsArgs {
    path: PathBuf,
    /// One directory, as the list names it: what it needs and what it owes.
    part: Option<String>,
    /// Write down which directory uses which, as agreed.
    #[arg(long, value_name = "FILE", conflicts_with = "part")]
    save: Option<PathBuf>,
    /// Fail if a directory uses another that FILE does not have it using.
    #[arg(long, value_name = "FILE", conflicts_with_all = ["part", "save"])]
    against: Option<PathBuf>,
    /// How many entries to show in each list.
    #[arg(long, default_value_t = 20)]
    most: usize,
}

pub fn parts(a: PartsArgs) -> Result<()> {
    let (files, model) = opened(&a.path, false)?;
    let modules = Modules::of(&model);
    let parts = Parts::of(&model, &modules);
    let uses = parts.uses(&modules);
    if let Some(file) = &a.save {
        let text: String = uses.iter().map(|(user, used)| format!("{user} -> {used}\n")).collect();
        std::fs::write(file, text).with_context(|| format!("cannot write {}", file.display()))?;
        println!("{} uses between {} directories written to {}", uses.len(), parts.0.len(), file.display());
        return Ok(());
    }
    if let Some(file) = &a.against {
        let text = std::fs::read_to_string(file).with_context(|| format!("cannot read {}", file.display()))?;
        return against(&uses, &text, a.most);
    }
    print!("{}", told(&files, &model, &modules, &parts, a.part.as_deref(), a.most)?);
    Ok(())
}

/// The same for an agent.
pub fn report(path: &Path, part: Option<&str>, most: usize) -> Result<String> {
    let (files, model) = opened(path, false)?;
    let modules = Modules::of(&model);
    told(&files, &model, &modules, &Parts::of(&model, &modules), part, most)
}

fn told(files: &Checkout, model: &Model, modules: &Modules, parts: &Parts, part: Option<&str>, most: usize) -> Result<String> {
    match part {
        Some(name) => one(files, model, modules, parts, name.trim_end_matches('/'), most),
        None => Ok(all(model, modules, parts, parts.uses(modules).len(), most)),
    }
}

fn against(uses: &BTreeSet<(&str, &str)>, agreed: &str, most: usize) -> Result<()> {
    let agreed: BTreeSet<(&str, &str)> = agreed.lines().filter_map(|l| l.split_once(" -> ")).collect();
    let new: Vec<_> = uses.difference(&agreed).collect();
    let gone = agreed.difference(uses).count();
    new.iter().take(most).for_each(|(user, used)| println!("new: {user} now uses {used}"));
    if gone > 0 {
        println!("{gone} agreed uses are gone; --save again to keep them out");
    }
    if !new.is_empty() {
        bail!("{} uses between directories are new", new.len());
    }
    println!("no directory uses another it did not use before");
    Ok(())
}

fn all(model: &Model, modules: &Modules, parts: &Parts, uses: usize, most: usize) -> String {
    let mut out = String::new();
    let mut rows: Vec<_> = parts.0.iter().enumerate().map(|(i, p)| (parts.linked(i, modules).len(), outside(model, p), p)).collect();
    rows.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)).then_with(|| a.2.name.cmp(&b.2.name)));
    say!(out, "{} directories, {uses} uses of one by another\n", rows.len());
    say!(out, "Hardest to work on alone\n  linked to   needs from outside   own lines");
    for (linked, needs, p) in rows.iter().take(most) {
        say!(out, "  {linked:>5} dirs {needs:>14} lines {:>11}   {}", p.lines, p.name);
    }
    say!(out, "\nOn repositories we had not tuned on, directories linked to fewer others kept more of the next year's changes");
    say!(out, "to themselves, whatever their size. It is a tendency (rank correlation 0.23), not a verdict on one directory.");
    out
}

fn one(files: &Checkout, model: &Model, modules: &Modules, parts: &Parts, name: &str, most: usize) -> Result<String> {
    let mut out = String::new();
    let Some(at) = parts.0.iter().position(|p| p.name == name) else {
        bail!("no code directly in `{name}`; `lexis parts PATH` lists the directories");
    };
    let part = &parts.0[at];
    say!(out, "{name}: {} lines, linked to {} directories", part.lines, parts.linked(at, modules).len());
    let show = |d: &Place| {
        let path = &model.paths[d.file as usize];
        format!("{path}:{} {}", model.line(*d), if d.node == 0 { "(the file)".into() } else { code(files, path, model.line(*d)) })
    };
    let more = |out: &mut String, all: usize| if all > most { say!(out, "  ... {} more; --most {all}", all - most) };

    say!(out, "\nOthers rely on these; change what they promise only together with their users");
    let mut gives: Vec<_> = whole(model, &part.gives).into_iter().collect();
    gives.sort_by_key(|(d, by)| (std::cmp::Reverse(by.len()), *d));
    gives.iter().take(most).for_each(|(d, by)| say!(out, "  {}   [{} directories]", show(d), by.len()));
    more(&mut out, gives.len());

    say!(out, "\nIt relies on these ({} lines); somebody else's change here can break it", outside(model, part));
    let mut needs: Vec<_> = whole(model, &part.needs).into_iter().collect();
    needs.sort_by_key(|(d, by)| (std::cmp::Reverse(by.len()), *d));
    needs.iter().take(most).for_each(|(d, by)| say!(out, "  {}   [{} files here]", show(d), by.len()));
    more(&mut out, needs.len());
    say!(out, "\nEverything else in it can change without anyone outside noticing, as far as the code shows. Text, queries,");
    say!(out, "settings and calls that could not be placed are not in this.");
    Ok(out)
}

/// A field or a case counts as its type: nobody reads one without the other.
fn whole(model: &Model, by: &BTreeMap<Place, BTreeSet<u32>>) -> BTreeMap<Place, BTreeSet<u32>> {
    let mut out: BTreeMap<Place, BTreeSet<u32>> = BTreeMap::new();
    for (d, users) in by {
        let at = if matches!(model.kind(*d), Kind::Field | Kind::Variant) { model.owner(*d) } else { *d };
        out.entry(at).or_default().extend(users);
    }
    out
}
