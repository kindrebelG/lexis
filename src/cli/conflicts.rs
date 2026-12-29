//! `lexis conflicts`: where two changes made at the same time break each other
//! although git merges them without a word.

use super::model::code;
use super::versions::{Read, Version};
use anyhow::{bail, Result};
use lexis::adapters::git;
use lexis::adapters::presentation::leftover;
use lexis::core::leftovers::{leftovers, Text};
use lexis_insight::conflicts::{conflicts as find, twice, Change, Conflict};
use lexis_model::{Model, Place};
use std::fmt::Write;
use std::path::{Path, PathBuf};

const HERE: &str = "this directory";
const NOTHING: &str = "Neither newly uses what the other changed, as far as the code shows.\n";

#[derive(clap::Args)]
pub struct ConflictArgs {
    /// Your version: a branch, a commit or a directory. Without any, what is in
    /// this directory is held against every other worktree of the repository.
    ours: Option<String>,
    /// The other version. Default: what is in this directory.
    theirs: Option<String>,
    /// Hold this directory against every local branch that is not merged into it.
    #[arg(long, conflicts_with = "ours")]
    branches: bool,
    /// The repository.
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    /// Include tests, specs and fixtures.
    #[arg(long)]
    tests: bool,
    /// How many to show each way.
    #[arg(long, default_value_t = 20)]
    most: usize,
    /// Exit with 1 when something is found that one of the two has to change for.
    #[arg(long)]
    fail: bool,
}

pub fn conflicts(a: ConflictArgs) -> Result<()> {
    let (text, firm) = report(&a.repo, a.ours.as_deref(), a.theirs.as_deref(), a.branches, a.tests, a.most)?;
    print!("{text}");
    if a.fail && firm > 0 {
        std::process::exit(1);
    }
    Ok(())
}

/// The report, and how many of what it tells will not work as it is.
pub fn report(repo: &Path, ours: Option<&str>, theirs: Option<&str>, branches: bool, tests: bool, most: usize) -> Result<(String, usize)> {
    let here = git::top(repo)?;
    let named = |name: Option<&str>| match name {
        Some(n) => Version::named(&here, n).map(|v| (n.to_string(), v)),
        None => Ok((HERE.to_string(), Version::Directory(here.clone()))),
    };
    let pairs = match ours {
        Some(_) => vec![(named(ours)?, named(theirs)?)],
        None if branches => git::unmerged(&here, &git::commit(&here, "HEAD")?)?.into_iter()
            .map(|b| Ok((named(Some(&b))?, named(None)?))).collect::<Result<Vec<_>>>()?,
        None => {
            let own = here.canonicalize()?;
            git::worktrees(&here)?.into_iter().filter(|(at, _)| at.canonicalize().is_ok_and(|p| p != own))
                .map(|(at, branch)| Ok((named(None)?, (branch, Version::Directory(at))))).collect::<Result<Vec<_>>>()?
        }
    };
    if pairs.is_empty() {
        if branches {
            return Ok(("Every local branch is merged into this one already.\n".into(), 0));
        }
        bail!("no other worktree to hold this one against; name a branch, or use --branches for all that are not merged");
    }
    let (mut out, mut firm, mut quiet) = (String::new(), 0, vec![]);
    for (ours, theirs) in &pairs {
        let (text, n) = between(&here, ours, theirs, tests, most)?;
        firm += n;
        if pairs.len() > 1 && text.ends_with(NOTHING) {
            quiet.push(if theirs.0 == HERE { ours.0.as_str() } else { theirs.0.as_str() });
            continue;
        }
        out.push_str(&text);
        out.push('\n');
    }
    if !quiet.is_empty() {
        let _ = writeln!(out, "Nothing found between {HERE} and {}\n", quiet.join(", "));
    }
    out.push_str("This is not all there is to a merge. Not seen: lines both edited (git tells), values without a written type, calls that\ncould not be placed, and whatever is not code: queries, stored data and migrations, settings. Read what the other changed\nwith those in mind; build and test what comes of the merge.\n");
    Ok((out, firm))
}

fn between(repo: &Path, ours: &(String, Version), theirs: &(String, Version), tests: bool, most: usize) -> Result<(String, usize)> {
    let base = ours.1.parted(repo, &theirs.1)?;
    // After the merge there is no telling who changed what.
    for (one, other) in [(ours, theirs), (theirs, ours)] {
        if matches!(one.1, Version::Commit(..)) && base.commit()? == one.1.commit()? {
            let before = "To see what the two did to each other, name the commit before the merge, such as HEAD~1";
            return Ok((format!("{} holds nothing that {} does not have already. {before}: `lexis conflicts {} HEAD~1`.\n", one.0, other.0, one.0), 0));
        }
    }
    let (start, (one, other)) = rayon::join(|| base.read(tests), || rayon::join(|| ours.1.read(tests), || theirs.1.read(tests)));
    let (start, one, other) = (start?, one?, other?);
    let (mut out, mut firm) = (String::new(), 0);
    let _ = writeln!(out, "{} and {}, since they parted at {}", ours.0, theirs.0, base.commit()?.chars().take(9).collect::<String>());
    for (a, b, by, user) in [(&one, &other, &ours.0, &theirs.0), (&other, &one, &theirs.0, &ours.0)] {
        let found = find(&start.model, &a.model, &b.model);
        let (inside, hard): (Vec<_>, Vec<_>) = found.iter().partition(|c| c.change == Change::Inside);
        firm += hard.len();
        if !hard.is_empty() {
            let _ = writeln!(out, "\nChanged in {by}, newly used in {user} ({})", hard.len());
        }
        hard.iter().take(most).for_each(|c| told(&mut out, &start.model, a, b, c));
        if !inside.is_empty() {
            let _ = writeln!(out, "\nWorks differently in {by}, newly used in {user}: check that the new use still fits ({})", inside.len());
        }
        inside.iter().take(most).for_each(|c| told(&mut out, &start.model, a, b, c));
        let left = hard.len().saturating_sub(most) + inside.len().saturating_sub(most);
        if left > 0 {
            let _ = writeln!(out, "  ... {left} more; --most N shows them");
        }
    }
    let both = twice(&start.model, &one.model, &other.model);
    if !both.is_empty() {
        let _ = writeln!(out, "\nAdded by both, in the same directory: one of the two is enough, or needs another name ({})", both.len());
    }
    for t in both.iter().take(most) {
        let _ = writeln!(out, "  `{}`  {} in {}, {} in {}", one.model.name(t.ours), place(&one.model, t.ours), ours.0, place(&other.model, t.theirs), theirs.0);
    }
    for (a, b, by) in [(&one, &other, &ours.0), (&other, &one, &theirs.0)] {
        // What the other wrote is there too, once the two are one.
        let rest: Vec<Text> = a.rest.iter().chain(b.rest.iter().filter(|t| !start.rest.contains(t))).cloned().collect();
        out.push_str(&leftover::text(&leftovers(&start.code, &a.code, &start.rest, &rest), by));
    }
    if found_nothing(&out) {
        out.push_str(NOTHING);
    }
    Ok((out, firm))
}

fn found_nothing(out: &str) -> bool {
    out.lines().count() == 1
}

fn place(model: &Model, p: Place) -> String {
    format!("{}:{}", model.paths[p.file as usize], model.line(p))
}

fn told(out: &mut String, base: &Model, ours: &Read, theirs: &Read, c: &Conflict) {
    let name = base.name(c.was);
    let owner = base.owner(c.was);
    let whole = if base.kind(c.was).is_definition() || owner.node == 0 { name.to_string() } else { format!("{}.{name}", base.name(owner)) };
    let at = c.is.map_or(String::new(), |p| place(&ours.model, p));
    let what = match &c.change {
        Change::Gone => format!("is gone (was {}){}", place(base, c.was), instead(base, &ours.model, c.was)),
        Change::Now(p) => format!("is now `{}` at {at}", ours.model.name(*p)),
        Change::Closed => format!("can no longer be used from other files, at {at}"),
        Change::Promise { before, after } => format!("was `{}`, is `{}`, at {at}", plain(before), plain(after)),
        Change::Grew(parts) => format!("now also has {}, at {at}", parts.iter().map(|p| format!("`{p}`")).collect::<Vec<_>>().join(", ")),
        Change::Inside => format!("at {at}{}", c.is.map_or("", |p| unsaid(&ours.model, p))),
    };
    let _ = writeln!(out, "  `{whole}` {what}");
    for u in c.users.iter().take(5) {
        let (path, line) = (&theirs.model.paths[u.file as usize], theirs.model.line(*u));
        let _ = writeln!(out, "      {path}:{line} {}", code(&*theirs.files, path, line));
    }
    if c.users.len() > 5 {
        let _ = writeln!(out, "      and {} more lines", c.users.len() - 5);
    }
}

/// Without it, what a function gives back may have changed unseen.
fn unsaid(model: &Model, p: Place) -> &'static str {
    let unit = &model.units[p.file as usize];
    match unit.promise(p.node) {
        Some(w) if unit.word(w.gives).is_empty() && !model.paths[p.file as usize].ends_with(".rs") => "; what it gives back is not written down, so look",
        _ => "",
    }
}

/// What is new where something is gone: often that is what became of it.
fn instead(base: &Model, ours: &Model, was: Place) -> String {
    let path = &base.paths[was.file as usize];
    let Ok(file) = ours.paths.binary_search(path) else { return "; so is its file".into() };
    let (old, new) = (&base.units[was.file as usize], &ours.units[file]);
    let kind = base.kind(was);
    let had: std::collections::HashSet<&str> = (1..old.nodes.len() as u32).map(|id| old.name(id)).collect();
    let mut fresh: Vec<&str> = (1..new.nodes.len() as u32).filter(|id| new.nodes[*id as usize].kind == kind && !had.contains(new.name(*id))).map(|id| new.name(id)).collect();
    fresh.dedup();
    match fresh.len() {
        0 => String::new(),
        n => format!("; new there: {}{}", fresh.iter().take(4).map(|f| format!("`{f}`")).collect::<Vec<_>>().join(", "), if n > 4 { ", ..." } else { "" }),
    }
}

fn plain(promise: &str) -> &str {
    if promise.is_empty() { "no named type" } else { promise }
}
