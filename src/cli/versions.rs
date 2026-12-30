//! What a version on the command line stands for: a directory, or anything git
//! knows by name. Nothing is checked out.

use super::model::LANGUAGES;
use super::wiring::confined;
use anyhow::Result;
use lexis::adapters::checkout::{is_rest, Checkout};
use lexis::adapters::git::{self, Snapshot};
use lexis::adapters::sources::admission::SKIP_DIRS;
use lexis::core::leftovers::Text;
use lexis::ports::SourceRepository;
use lexis_insight::loose::Lost;
use lexis_model::{Model, Nowhere};
use lexis_tree::Files;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

#[derive(Clone)]
pub enum Version {
    /// As the files are now, committed or not.
    Directory(PathBuf),
    Commit(PathBuf, String),
}

impl Version {
    /// `name` is a directory if there is one of that name, seen from here.
    pub fn named(repo: &Path, name: &str) -> Result<Version> {
        let at = Path::new(name);
        if at.is_dir() {
            return Ok(Version::Directory(at.into()));
        }
        Ok(Version::Commit(repo.into(), git::commit(repo, name)?))
    }

    /// The versions before and after a change, from what was typed: nothing, a
    /// branch, `main..mine`, or two names or directories.
    pub fn pair(repo: &Path, before: Option<&str>, after: Option<&str>) -> Result<(Version, Version)> {
        // `main..mine` is how git writes it.
        let (before, after) = match before.filter(|b| after.is_none() && !Path::new(b).is_dir()).and_then(|b| b.split_once("..")) {
            Some((b, a)) => (Some(b), Some(a.trim_start_matches('.')).filter(|a| !a.is_empty())),
            None => (before, after),
        };
        let here = || git::top(repo);
        let named = |name: &str| if Path::new(name).is_dir() { Ok(Version::Directory(name.into())) } else { Version::named(&here()?, name) };
        let new = after.map_or_else(|| Ok(Version::Directory(here()?)), named)?;
        let old = match named(before.unwrap_or("HEAD"))? {
            commit @ Version::Commit(..) => commit.parted(&here()?, &new)?,
            directory => directory,
        };
        Ok((old, new))
    }

    /// The commit it is, or was made on top of.
    pub fn commit(&self) -> Result<String> {
        match self {
            Version::Directory(at) => git::commit(at, "HEAD"),
            Version::Commit(_, c) => Ok(c.clone()),
        }
    }

    /// Where this and another parted.
    pub fn parted(&self, repo: &Path, from: &Version) -> Result<Version> {
        Ok(Version::Commit(repo.into(), git::parted(repo, &self.commit()?, &from.commit()?)?))
    }

    pub fn source(&self, tests: bool) -> Result<Box<dyn SourceRepository>> {
        Ok(match self {
            Version::Directory(at) => Box::new(confined(at, tests)),
            Version::Commit(repo, c) => Box::new(Snapshot::read(repo, c, tests)?),
        })
    }

    /// The text of the code, and of queries, settings and documents.
    pub fn texts(&self, tests: bool) -> Result<(Vec<Text>, Vec<Text>)> {
        Ok(match self {
            Version::Directory(at) => {
                let (files, sources) = Checkout::open(at, tests);
                (texts(&files, &code(&sources)), texts(&files, &files.rest()))
            }
            Version::Commit(repo, c) => {
                let files = Snapshot::read(repo, c, tests)?;
                (texts(&files, &code(&files.sources())), texts(&files, &files.rest()))
            }
        })
    }

    /// Is this file there, whether it is read or not?
    pub fn has(&self, path: &str) -> bool {
        match self {
            Version::Directory(at) => at.join(path).exists(),
            // Of a commit everything is read.
            Version::Commit(..) => false,
        }
    }

    /// The relative imports of a model of this version that lead nowhere: what
    /// they name is not there, read or not, and is not made by a tool.
    pub fn lost(&self, model: &Model) -> Result<Vec<Lost>> {
        if model.nowhere.is_empty() {
            return Ok(vec![]);
        }
        let through = |links: &[String], p: &str| links.iter().any(|e| p.strip_prefix(e.as_str()).is_some_and(|r| r.starts_with('/')));
        let (there, at): (Box<dyn Fn(&str) -> bool + '_>, &Path) = match self {
            Version::Directory(at) => {
                let (held, submodules) = git::held_back(at);
                (Box::new(move |p| (if p.ends_with('/') { at.join(p).is_dir() } else { at.join(p).is_file() }) || held.contains(p) || through(&submodules, p)), at)
            }
            Version::Commit(repo, c) => {
                let (all, elsewhere) = git::tree(repo, c)?;
                // Of what lies outside the repository a commit says nothing.
                (Box::new(move |p| p == ".." || p.starts_with("../") || all.contains(p) || through(&elsewhere, p)), repo)
            }
        };
        // Where lexis does not read, no link was lost, and a bundle asks for
        // what a build put inside it.
        let unread = |n: &Nowhere| n.wanted.source.first().is_some_and(|p| p.split('/').rev().skip(1).any(|d| SKIP_DIRS.contains(&d)));
        let gone: Vec<&Nowhere> = model.nowhere.iter().filter(|n| !is_bundle(&model.paths[n.file as usize]) && !unread(n) && !n.wanted.source.iter().chain(&n.wanted.other).any(|p| there(p))).collect();
        // git answers nothing at all once asked about what lies beyond a link.
        let linked = |p: &str| Path::new(p).ancestors().skip(1).any(|d| at.join(d).is_symlink());
        let inside: Vec<String> = gone.iter().flat_map(|n| &n.wanted.source).filter(|p| !p.starts_with("../") && !linked(p)).cloned().collect();
        let made = git::ignored(at, &inside);
        Ok(gone.into_iter().filter(|n| !n.wanted.source.iter().any(|p| made.contains(p)))
            .map(|n| Lost { path: model.paths[n.file as usize].clone(), line: n.line, module: n.module.clone(), names: vec![] }).collect())
    }

    pub fn model(&self, tests: bool) -> Result<Model> {
        Ok(match self {
            Version::Directory(at) => {
                let (files, sources) = Checkout::open(at, tests);
                Model::read(sources, &files, LANGUAGES)
            }
            Version::Commit(repo, c) => {
                let files = Snapshot::read(repo, c, tests)?;
                Model::read(files.sources(), &files, LANGUAGES)
            }
        })
    }

    pub fn read(&self, tests: bool) -> Result<Read> {
        Ok(match self {
            Version::Directory(at) => {
                let (files, sources) = Checkout::open(at, tests);
                let rest = files.rest();
                Read::of(files, sources, rest)
            }
            Version::Commit(repo, c) => {
                let files = Snapshot::read(repo, c, tests)?;
                let (sources, rest) = (files.sources(), files.rest());
                Read::of(files, sources, rest)
            }
        })
    }
}

/// `import.e3a73ef4.js`: a build names what it writes by what is in it.
fn is_bundle(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    name.split('.').skip(1).any(|part| part.len() >= 8 && part.bytes().all(|b| b.is_ascii_hexdigit()) && part.bytes().any(|b| b.is_ascii_digit()))
}

/// Queries are read as code for their words; here they are not.
fn code(sources: &[String]) -> Vec<String> {
    sources.iter().filter(|p| !is_rest(p)).cloned().collect()
}

fn texts(files: &dyn Files, paths: &[String]) -> Vec<Text> {
    paths.par_iter().filter_map(|p| Some((p.clone(), files.read(p)?))).collect()
}

/// A version, read.
pub struct Read {
    pub files: Box<dyn Files + Send>,
    pub model: Model,
    /// The text of the code, and of queries, settings and documents.
    pub code: Vec<Text>,
    pub rest: Vec<Text>,
}

impl Read {
    fn of(files: impl Files + Send + 'static, sources: Vec<String>, rest: Vec<String>) -> Read {
        let (code, rest) = (texts(&files, &code(&sources)), texts(&files, &rest));
        Read { model: Model::read(sources, &files, LANGUAGES), code, rest, files: Box::new(files) }
    }
}
