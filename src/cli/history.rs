//! `lexis history`: how the division of a repository changed, read from its
//! commits without checking any of them out.

use super::fitness;
use super::model::Words;
use super::output::say;
use super::versions::Version;
use super::wiring::dictionary;
use anyhow::Result;
use lexis::adapters::git;
use lexis_insight::fitness::{breaks, Break, Fitness};
use lexis_insight::parts::{outside, Parts};
use lexis_insight::Modules;
use lexis_model::Model;
use rayon::prelude::*;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

pub struct Point {
    at: String,
    commit: String,
    lines: u32,
    directories: usize,
    /// Which directory uses which.
    uses: BTreeSet<(String, String)>,
    /// How many others a directory is linked to, on average.
    linked: f32,
    /// Lines of definitions elsewhere that a directory uses, on average.
    needs: f32,
    fitness: Fitness,
    /// Lines of every directory, and how many of them are in files that deal
    /// with the outside themselves.
    sizes: Vec<(String, u32, u32)>,
}

impl Point {
    pub fn of(at: String, commit: String, model: &Model, words: &Words) -> Point {
        let modules = Modules::of(model);
        let parts = Parts::of(model, &modules);
        let n = parts.0.len().max(1) as f32;
        let fitness = Fitness::of(model, words);
        let touching: BTreeSet<&String> = fitness.directories.values().flat_map(|d| d.1.keys()).collect();
        let mut sizes: Vec<(String, u32, u32)> = parts.0.iter().map(|p| (p.name.clone(), p.lines, 0)).collect();
        for (file, _) in model.paths.iter().enumerate().filter(|(_, p)| touching.contains(p)) {
            sizes[modules.of[file] as usize].2 += model.units[file].nodes[0].lines.1;
        }
        Point {
            at, commit,
            lines: parts.0.iter().map(|p| p.lines).sum(),
            directories: parts.0.len(),
            linked: (0..parts.0.len()).map(|p| parts.linked(p, &modules).len()).sum::<usize>() as f32 / n,
            needs: parts.0.iter().map(|p| outside(model, p)).sum::<u32>() as f32 / n,
            sizes,
            fitness,
            uses: parts.uses(&modules).into_iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
        }
    }

    /// What it is held against as it changes, by name.
    pub fn facts(&self) -> Value {
        json!([["Lines", self.lines], ["Directories", self.directories], ["Each linked to", (self.linked * 10.0).round() / 10.0], ["Lines each needs", self.needs.round()], ["Folder loops", self.fitness.loops().len()], ["Folders free of outside %", self.free()]])
    }

    /// Pairs of directories that use each other.
    pub fn loops(&self) -> BTreeSet<(String, String)> {
        self.fitness.loops().iter().map(|l| if l.0 < l.1 { (l.0.into(), l.1.into()) } else { (l.1.into(), l.0.into()) }).collect()
    }

    /// Of a hundred directories, how many deal with nothing outside.
    fn free(&self) -> usize {
        let all = &self.fitness.directories;
        100 * all.values().filter(|d| d.1.is_empty()).count() / all.len().max(1)
    }
}

/// What got worse from one point to the next, as `lexis fitness` tells it.
pub fn worse(before: &Point, after: &Point, core: &[String]) -> Vec<String> {
    let found = breaks(&before.fitness, &after.fitness, core);
    let mut out: Vec<String> = found.iter().filter(|b| !matches!(b, Break::Core { .. })).map(fitness::short).collect();
    // One wrong step into the outside ties everything that calls it: said once.
    for directory in core {
        let tied: Vec<(&String, bool)> = found.iter().filter_map(|b| match b {
            Break::Core { directory: d, path, with } if d == directory => Some((path, !with.is_empty())),
            _ => None,
        }).collect();
        if let Some((path, _)) = tied.iter().find(|t| t.1).or(tied.first()) {
            let more = if tied.len() > 1 { format!(", and {} more files through what they call", tied.len() - 1) } else { String::new() };
            out.push(format!("core {directory} is tied to the outside ({path}{more})"));
        }
    }
    out
}

/// The same for the page: a few words, and where.
pub fn worse_told(before: &Point, after: &Point, core: &[String]) -> Vec<Value> {
    let found = breaks(&before.fitness, &after.fitness, core);
    let mut out: Vec<Value> = found.iter().filter_map(|b| match b {
        Break::Loop { user, used, at, .. } => Some(json!({ "says": format!("New circle: {user} uses {used}"), "at": format!("{}:{}", at.path, at.line) })),
        Break::Outside { directory, path, with, .. } => Some(json!({ "says": format!("New I/O in {directory}"), "at": format!("First I/O in this folder: {}. {path}", with.join(", ")) })),
        Break::Core { .. } => None,
    }).collect();
    for directory in core {
        let tied: Vec<(&String, bool)> = found.iter().filter_map(|b| match b {
            Break::Core { directory: d, path, with } if d == directory => Some((path, !with.is_empty())),
            _ => None,
        }).collect();
        if let Some((path, _)) = tied.iter().find(|t| t.1).or(tied.first()) {
            let more = if tied.len() > 1 { format!(", and {} more files through calls", tied.len() - 1) } else { String::new() };
            out.push(json!({ "says": format!("Core rule broken: {directory}"), "at": format!("This declared core folder now reaches I/O. {path}{more}") }));
        }
    }
    out
}

/// Commits of the main line, evenly spread over the time they took.
pub fn points(repo: &Path, most: usize) -> Result<Vec<Point>> {
    let words = Words(dictionary(&[])?);
    let here = git::top(repo)?;
    let mut all = git::commits(&here)?;
    all.reverse();
    let (Some(first), Some(last)) = (all.first().map(|c| c.0), all.last().map(|c| c.0)) else { return Ok(vec![]) };
    let steps = most.max(2) as i64 - 1;
    let mut chosen: Vec<usize> = (0..=steps).map(|i| {
        let until = first + (last - first) * i / steps;
        all.partition_point(|c| c.0 <= until).saturating_sub(1)
    }).collect();
    // The newest is what is there now, whatever the clocks said.
    chosen.push(all.len() - 1);
    chosen.dedup();
    let read = |at: usize| -> Result<Point> {
        let (_, day, commit) = &all[at];
        let model = Version::Commit(here.clone(), commit.clone()).read(false)?.model;
        Ok(Point::of(day.clone(), commit.chars().take(9).collect(), &model, &words))
    };
    chosen.into_par_iter().map(read).collect()
}

/// New uses between directories that were both there before: those are the ones
/// somebody could have done without.
fn fresh<'a>(before: &'a Point, after: &'a Point) -> Vec<&'a (String, String)> {
    let there: BTreeSet<&String> = before.uses.iter().flat_map(|(a, b)| [a, b]).collect();
    after.uses.difference(&before.uses).filter(|(a, b)| there.contains(a) && there.contains(b)).collect()
}

/// `core` is what is declared today.
pub fn report(points: &[Point], core: &[String], most: usize) -> String {
    let mut out = String::new();
    say!(out, "  date        commit        lines   directories   linked to   needs from outside   loops   free");
    for p in points {
        say!(out, "  {}  {:<9} {:>9} {:>13} {:>7.1} dirs {:>14.0} lines {:>7} {:>5}%", &p.at[..10], p.commit, p.lines, p.directories, p.linked, p.needs, p.fitness.loops().len(), p.free());
    }
    say!(out, "\nFor an average directory. The more others it is linked to, the more often a change in it reaches further.");
    say!(out, "loops: pairs of directories side by side that use each other. free: directories that deal with no files, networks, databases or other programs.");
    let worse: Vec<(&Point, Vec<String>)> = points.windows(2).map(|p| (&p[1], worse(&p[0], &p[1], core))).filter(|w| !w.1.is_empty()).collect();
    if !worse.is_empty() {
        say!(out, "\nWhat got worse");
    }
    for (p, what) in worse {
        say!(out, "  by {}: {}", &p.at[..10], what.len());
        what.iter().take(most).for_each(|w| say!(out, "      {w}"));
        if what.len() > most {
            say!(out, "      ... {} more", what.len() - most);
        }
    }
    say!(out, "\nNew uses between directories that were there already");
    for pair in points.windows(2) {
        let new = fresh(&pair[0], &pair[1]);
        if new.is_empty() {
            continue;
        }
        say!(out, "  by {}: {}", &pair[1].at[..10], new.len());
        new.iter().take(most).for_each(|(a, b)| say!(out, "      {a} -> {b}"));
        if new.len() > most {
            say!(out, "      ... {} more", new.len() - most);
        }
    }
    out
}

/// The same for the page.
pub fn data(points: &[Point], core: &[String]) -> Value {
    let got_worse = |i: usize| if i == 0 { vec![] } else { worse_told(&points[i - 1], &points[i], core) };
    let new = |i: usize| if i == 0 { vec![] } else { fresh(&points[i - 1], &points[i]) };
    points.iter().enumerate().map(|(i, p)| json!({
        "at": p.at, "commit": p.commit, "sizes": p.sizes,
        "loops": p.fitness.loops().iter().map(|(a, b, n, m, _)| json!([a, b, n, m])).collect::<Vec<_>>(),
        "facts": p.facts(),
        "worse": got_worse(i).iter().take(8).collect::<Vec<_>>(), "worsened": got_worse(i).len(),
        "new": new(i).iter().take(8).map(|(a, b)| json!([a, b])).collect::<Vec<_>>(), "news": new(i).len(),
    })).collect()
}
