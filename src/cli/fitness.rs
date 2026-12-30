//! `lexis fitness`: does the architecture stay as good as it was?

use super::model::Words;
use super::output::say;
use super::versions::Version;
use super::wiring::dictionary;
use anyhow::Result;
use lexis::adapters::git;
use lexis_insight::fitness::{breaks, Break, Fitness};
use lexis_insight::loose::{left, since, Lost};
use std::path::{Path, PathBuf};

/// Of the imports that now lead nowhere, how many are named.
const LOST: usize = 10;

/// Declares the core: a line `core DIRECTORY` for each.
const RULES: &str = ".lexis.fitness";

#[derive(clap::Args)]
pub struct FitnessArgs {
    /// What to hold it against: a branch, a commit, `a..b` or a directory. Of a
    /// branch, only what is new since the two parted counts. Default: the
    /// last commit.
    before: Option<String>,
    /// The version with the change. Default: the files as they are now.
    after: Option<String>,
    /// The repository.
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    /// Do not exit with 1 when something breaks.
    #[arg(long)]
    allow: bool,
}

pub fn fitness(a: FitnessArgs) -> Result<()> {
    let (text, broken) = report(&a.repo, a.before.as_deref(), a.after.as_deref())?;
    print!("{text}");
    if broken && !a.allow {
        std::process::exit(1);
    }
    Ok(())
}

/// The outcome in words, and whether anything is broken.
pub fn report(repo: &Path, before: Option<&str>, after: Option<&str>) -> Result<(String, bool)> {
    let (old, new) = Version::pair(repo, before, after)?;
    let words = Words(dictionary(&[])?);
    let of = |v: &Version| -> Result<_> {
        let model = v.model(false)?;
        Ok((Fitness::of(&model, &words), v.lost(&model)?, model))
    };
    let (was, is) = rayon::join(|| of(&old), || of(&new));
    let ((was, lost_then, then), (is, lost_now, now)) = (was?, is?);
    let core = core(repo, &new);
    let found = breaks(&was, &is, &core);
    let mut lost = since(&then, &lost_then, &now, &lost_now);
    // What a moved file leaves in a package or a barrel that stays.
    let members = left(&then, &now, &|p| new.has(p));
    let nowhere = [lost_then.len(), lost_now.len() + members.len()];
    lost.extend(members);
    lost.sort_by(|a, b| (&a.path, a.line).cmp(&(&b.path, b.line)));
    let text = told(&was, &is, &core, &found, &lost, nowhere);
    Ok((text, !found.is_empty() || !lost.is_empty()))
}

/// One of them in a line.
pub fn short(b: &Break) -> String {
    match b {
        Break::Loop { user, used, at, .. } => format!("new loop: {user} uses {used} ({}:{})", at.path, at.line),
        Break::Outside { directory, path, with, .. } => format!("{directory} now deals with {} ({path})", with.join(", ")),
        Break::Core { directory, path, .. } => format!("core {directory} is tied to the outside ({path})"),
    }
}

/// What the files as they are declare as core.
pub fn declared(repo: &Path) -> Vec<String> {
    core(repo, &Version::Directory(git::top(repo).unwrap_or(repo.into())))
}

fn core(repo: &Path, new: &Version) -> Vec<String> {
    let at = match new {
        Version::Directory(at) => at.clone(),
        Version::Commit(..) => git::top(repo).unwrap_or(repo.into()),
    };
    let text = std::fs::read_to_string(at.join(RULES)).unwrap_or_default();
    text.lines().filter_map(|l| l.trim().strip_prefix("core ")).map(|d| d.trim().trim_end_matches('/').to_string()).collect()
}

/// The loops a change closes, for the review.
pub fn loops(found: &[Break]) -> String {
    let mut out = String::new();
    if !found.is_empty() {
        say!(out, "COUPLING: new loops between directories");
        found.iter().for_each(|b| one(&mut out, b));
        say!(out);
    }
    out
}

pub fn json(found: &[Break]) -> serde_json::Value {
    found.iter().filter_map(|b| match b {
        Break::Loop { user, used, times, at, way } => Some(serde_json::json!({ "matter": "loop", "path": at.path, "line": at.line, "name": at.what, "user": user, "used": used, "times": times, "way": way })),
        _ => None,
    }).collect()
}

fn told(was: &Fitness, is: &Fitness, core: &[String], found: &[Break], lost: &[Lost], nowhere: [usize; 2]) -> String {
    let mut out = String::new();
    match found.len() + usize::from(!lost.is_empty()) {
        0 => say!(out, "Nothing got worse."),
        1 => say!(out, "1 thing got worse."),
        n => say!(out, "{n} things got worse."),
    }
    // First: without their links the numbers look better than they are.
    if !lost.is_empty() {
        let (imports, lead, they) = match lost.len() { 1 => ("import", "leads", "it"), _ => ("imports", "lead", "they") };
        say!(out, "\n  {} relative {imports} now {lead} nowhere. What {they} linked is missing from the numbers below.", lost.len());
        for l in lost.iter().take(LOST) {
            let names: String = l.names.iter().map(|n| format!("`{n}` ")).collect();
            let from = if names.is_empty() { "" } else { "from " };
            say!(out, "    {}:{} {names}{from}`{}`", l.path, l.line, l.module);
        }
        if lost.len() > LOST {
            say!(out, "    and {} more", lost.len() - LOST);
        }
    }
    found.iter().for_each(|b| {
        say!(out);
        one(&mut out, b);
    });
    let clean = |f: &Fitness| f.directories.values().filter(|d| d.1.is_empty()).count();
    say!(out, "\n                                       before     now");
    let mut row = |name: &str, a: usize, b: usize| say!(out, "  {name:<34} {a:>8} {b:>7}");
    row("pairs of directories in a loop", was.loops().len(), is.loops().len());
    row("directories free of the outside", clean(was), clean(is));
    row("of directories", was.directories.len(), is.directories.len());
    row("relative imports leading nowhere", nowhere[0], nowhere[1]);
    if core.is_empty() {
        say!(out, "\n  No core is declared. A line `core src/domain` in {RULES} keeps that directory free of files,\n  networks, databases and other programs, through what it calls as well.");
    }
    out
}

fn one(out: &mut String, b: &Break) {
    match b {
        Break::Loop { user, used, times, at, way } => {
            say!(out, "  New loop: {user} now uses {used} ({times} times)");
            say!(out, "    {}:{} uses `{}`", at.path, at.line, at.what);
            say!(out, "    and {} already", way.windows(2).map(|w| format!("{} uses {}", w[0], w[1])).collect::<Vec<_>>().join(", "));
        }
        Break::Outside { directory, files, path, with } => {
            say!(out, "  First contact with the outside in {directory}, where none of {files} files had any");
            say!(out, "    {path} deals with {}", with.join(", "));
        }
        Break::Core { directory, path, with } => {
            say!(out, "  The core is no longer free of the outside: {directory}");
            match with.is_empty() {
                true => say!(out, "    {path} now runs something that deals with it"),
                false => say!(out, "    {path} deals with {}", with.join(", ")),
            }
        }
    }
}
