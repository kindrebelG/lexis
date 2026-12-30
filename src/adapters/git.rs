//! Versions of a repository as git keeps them, read without checking them out.
//! Nothing here writes: not the index, not a lock, not the working tree.

use super::checkout::{is_rest, Shelf, LARGEST};
use super::sources::admission::SourcePolicy;
use crate::ports::{Past, SourceRepository};
use anyhow::{bail, Context, Result};
use lexis_tree::Files;
use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn git(repo: &Path) -> Command {
    let mut c = Command::new("git");
    c.arg("--no-optional-locks").arg("-C").arg(repo);
    c
}

fn ask(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = git(repo).args(args).output().context("cannot run git")?;
    if !out.status.success() {
        bail!("git {}: {}", args[0], String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(out.stdout)
}

fn line(repo: &Path, args: &[&str]) -> Result<String> {
    Ok(String::from_utf8_lossy(&ask(repo, args)?).trim().to_string())
}

/// The commit a name stands for.
pub fn commit(repo: &Path, name: &str) -> Result<String> {
    // Without this a name that starts with a dash would be an option.
    line(repo, &["rev-parse", "--verify", "--quiet", "--end-of-options", &format!("{name}^{{commit}}")])
        .map_err(|_| anyhow::anyhow!("`{name}` is neither a directory nor a commit, branch or tag here"))
}

/// Where two commits parted.
pub fn parted(repo: &Path, a: &str, b: &str) -> Result<String> {
    line(repo, &["merge-base", a, b]).context("the two versions have no commit in common")
}

pub fn top(path: &Path) -> Result<PathBuf> {
    match line(path, &["rev-parse", "--show-toplevel"]) {
        Ok(at) => Ok(at.into()),
        Err(e) if e.to_string().contains("not a git repository") => bail!("{} is not in a git repository, and this needs its commits", if path == Path::new(".") { "this directory".into() } else { path.display().to_string() }),
        Err(e) => Err(e.context("git cannot read this repository")),
    }
}

/// When the commits that touched a directory were made, newest first; of the
/// last `most` commits that did.
pub fn touched(repo: &Path, directory: &str, most: usize) -> Result<Vec<(i64, String)>> {
    let text = line(repo, &["log", "--no-merges", &format!("--max-count={most}"), "--format=%ct %cs", "--", directory])?;
    Ok(text.lines().filter_map(|l| l.split_once(' ')).filter_map(|(at, day)| Some((at.parse().ok()?, day.to_string()))).collect())
}

/// More files than this at once is a sweep, such as formatting everything, and
/// says nothing about any one of them.
const SWEEP: usize = 100;

/// The past of every file below `directory`, by its path from there, read from
/// at most `most` commits. A file that was only moved keeps its past.
pub fn pasts(directory: &Path, most: usize) -> Result<BTreeMap<String, Past>> {
    let max = format!("--max-count={most}");
    let text = ask(directory, &["log", "--no-merges", &max, "--relative", "-M100%", "--name-status", "-z", "--format=%x01%ct"])?;
    let text = String::from_utf8_lossy(&text);
    let mut out: BTreeMap<String, Past> = BTreeMap::new();
    // From new to old: what a former name stands for today.
    let mut today: BTreeMap<String, String> = BTreeMap::new();
    for commit in text.split('\x01').skip(1) {
        let mut parts = commit.split('\0').map(|p| p.trim_start_matches('\n')).filter(|p| !p.is_empty());
        let Some(at) = parts.next().and_then(|t| t.trim().parse::<i64>().ok()) else { continue };
        let mut met = vec![];
        while let (Some(what), Some(path)) = (parts.next(), parts.next()) {
            let moved = if what.starts_with(['R', 'C']) { parts.next() } else { None };
            met.push((what.as_bytes()[0], path, moved));
        }
        let sweep = met.len() > SWEEP;
        for (what, path, moved) in met {
            let name = moved.unwrap_or(path);
            let now = today.get(name).cloned().unwrap_or_else(|| name.to_string());
            let past = out.entry(now.clone()).or_insert(Past { edits: 0, since: at, last: at });
            past.since = at;
            past.edits += u32::from(what == b'M' && !sweep);
            if let (b'R', Some(_)) = (what, moved) {
                today.insert(path.to_string(), now);
            }
        }
    }
    Ok(out)
}

/// Whether old versions of files would have to be fetched one by one.
pub fn is_partial(repo: &Path) -> bool {
    line(repo, &["config", "--get-regexp", r"^remote\..*\.(promisor|partialclonefilter)$"]).is_ok_and(|l| !l.is_empty())
}

/// Which of these paths, seen from `at`, git is told to leave out. Without git
/// none is.
pub fn ignored(at: &Path, paths: &[String]) -> HashSet<String> {
    if paths.is_empty() {
        return HashSet::new();
    }
    let listed = || -> Result<Vec<u8>> {
        // A repository may name a program for git to ask about its files.
        let mut child = git(at).args(["-c", "core.fsmonitor=false", "check-ignore", "-z", "--stdin"]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn()?;
        let mut to = child.stdin.take().context("git takes no input")?;
        let asked: String = paths.iter().map(|p| format!("{p}\0")).collect();
        // Written from the side: git may answer before it has heard all.
        let writer = std::thread::spawn(move || to.write_all(asked.as_bytes()));
        let out = child.wait_with_output()?;
        let _ = writer.join();
        Ok(out.stdout)
    };
    let out = listed().unwrap_or_default();
    out.split(|b| *b == 0).filter(|p| !p.is_empty()).map(|p| String::from_utf8_lossy(p).into_owned()).collect()
}

/// What git holds for this directory and need not have put there: what a sparse
/// checkout leaves out, a directory ending in `/`, and apart from those the
/// submodules, fetched or not. Without git there is neither.
pub fn held_back(at: &Path) -> (HashSet<String>, Vec<String>) {
    let (mut out, mut submodules) = (HashSet::new(), vec![]);
    // A repository may name a program for git to ask about its files.
    let listed = ask(at, &["-c", "core.fsmonitor=false", "ls-files", "-t", "-s", "-z"]).unwrap_or_default();
    for entry in listed.split(|b| *b == 0) {
        let Some((about, path)) = std::str::from_utf8(entry).ok().and_then(|e| e.split_once('\t')) else { continue };
        let mut about = about.split(' ');
        match (about.next(), about.next()) {
            (_, Some("160000")) => submodules.push(path.to_string()),
            (Some("S"), _) => {
                out.extend(path.match_indices('/').map(|(end, _)| path[..=end].to_string()));
                out.insert(path.to_string());
            }
            _ => {}
        }
    }
    (out, submodules)
}

/// Every file and directory of a commit, a directory ending in `/`, and apart
/// from them what stands for a directory elsewhere: links and submodules.
pub fn tree(repo: &Path, commit: &str) -> Result<(HashSet<String>, Vec<String>)> {
    let listed = ask(repo, &["ls-tree", "-r", "-t", "-z", "--full-tree", commit])?;
    let (mut all, mut elsewhere) = (HashSet::new(), vec![]);
    for entry in listed.split(|b| *b == 0) {
        let Some((about, path)) = std::str::from_utf8(entry).ok().and_then(|e| e.split_once('\t')) else { continue };
        let mut about = about.split(' ');
        match (about.next(), about.next()) {
            (_, Some("tree")) => all.insert(format!("{path}/")),
            (Some("120000"), _) | (_, Some("commit")) => {
                elsewhere.push(path.to_string());
                all.insert(path.to_string())
            }
            _ => all.insert(path.to_string()),
        };
    }
    Ok((all, elsewhere))
}

/// Local branches with something in them that `commit` does not have.
pub fn unmerged(repo: &Path, commit: &str) -> Result<Vec<String>> {
    Ok(line(repo, &["for-each-ref", "--format=%(refname:short)", &format!("--no-merged={commit}"), "refs/heads"])?.lines().map(String::from).collect())
}

/// Every place this repository is checked out at, and its branch.
pub fn worktrees(repo: &Path) -> Result<Vec<(PathBuf, String)>> {
    let text = String::from_utf8_lossy(&ask(repo, &["worktree", "list", "--porcelain"])?).into_owned();
    let mut out: Vec<(PathBuf, String)> = vec![];
    for l in text.lines() {
        if let Some(at) = l.strip_prefix("worktree ") {
            out.push((at.into(), "no branch".into()));
        } else if let (Some(b), Some(last)) = (l.strip_prefix("branch refs/heads/"), out.last_mut()) {
            last.1 = b.into();
        }
    }
    out.retain(|w| w.0.is_dir());
    Ok(out)
}

/// The main line, newest first: seconds, date and commit.
pub fn commits(repo: &Path) -> Result<Vec<(i64, String, String)>> {
    let text = line(repo, &["log", "--first-parent", "--format=%ct %cI %H"])?;
    Ok(text.lines().filter_map(|l| {
        let mut parts = l.split(' ');
        Some((parts.next()?.parse().ok()?, parts.next()?.into(), parts.next()?.into()))
    }).collect())
}

/// One commit, with the text of its code and settings.
pub struct Snapshot {
    name: String,
    shelf: Shelf,
    texts: BTreeMap<String, String>,
    sources: Vec<String>,
}

/// What a language plugin may ask for besides code.
const SETTINGS: &[&str] = &["json", "jsonc", "toml", "mod", "work"];

impl Snapshot {
    pub fn read(repo: &Path, commit: &str, include_tests: bool) -> Result<Snapshot> {
        let policy = SourcePolicy { include_tests };
        let listed = ask(repo, &["ls-tree", "-r", "-l", "-z", "--full-tree", commit])?;
        let (mut paths, mut wanted, mut sources) = (vec![], vec![], vec![]);
        for entry in listed.split(|b| *b == 0) {
            // mode, type, object, size, then a tab and the path
            let Some((about, path)) = std::str::from_utf8(entry).ok().and_then(|e| e.split_once('\t')) else { continue };
            let about: Vec<&str> = about.split_whitespace().collect();
            let [mode, "blob", object, size] = about[..] else { continue };
            let small = size.parse::<u64>().is_ok_and(|s| s <= LARGEST);
            let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
            let seen = dir.split('/').filter(|d| !d.is_empty()).all(|d| policy.admits_dir(d) && !d.starts_with('.')) && !file.starts_with('.');
            if mode == "120000" || !small || !seen {
                continue;
            }
            paths.push(path.to_string());
            let source = policy.admits_file(file);
            if source {
                sources.push(path.to_string());
            }
            if source || is_rest(file) || file.rsplit('.').next().is_some_and(|e| SETTINGS.contains(&e)) {
                wanted.push((path.to_string(), object.to_string()));
            }
        }
        sources.sort();
        let texts = blobs(repo, &wanted)?;
        Ok(Snapshot { name: commit.chars().take(9).collect(), shelf: Shelf::of(paths), texts, sources })
    }

    pub fn sources(&self) -> Vec<String> {
        self.sources.clone()
    }

    /// Queries, settings and documents, sorted.
    pub fn rest(&self) -> Vec<String> {
        self.shelf.rest()
    }
}

/// The text of many files, through one git process.
fn blobs(repo: &Path, wanted: &[(String, String)]) -> Result<BTreeMap<String, String>> {
    let mut child = git(repo).args(["cat-file", "--batch"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().context("cannot run git")?;
    let mut to = child.stdin.take().context("git takes no input")?;
    let mut from = BufReader::new(child.stdout.take().context("git gives no output")?);
    let texts = std::thread::scope(|s| -> Result<BTreeMap<String, String>> {
        // Written from the side: git stops reading while its own output waits.
        s.spawn(move || wanted.iter().try_for_each(|(_, object)| writeln!(to, "{object}")));
        let mut out = BTreeMap::new();
        for (path, _) in wanted {
            let mut head = String::new();
            from.read_line(&mut head)?;
            let Some(size) = head.trim().rsplit(' ').next().and_then(|n| n.parse::<usize>().ok()) else {
                bail!("git cannot read {path}: {}", head.trim());
            };
            let mut bytes = vec![0; size + 1];
            from.read_exact(&mut bytes)?;
            bytes.pop();
            out.insert(path.clone(), String::from_utf8_lossy(&bytes).into_owned());
        }
        Ok(out)
    })?;
    child.wait()?;
    Ok(texts)
}

impl Files for Snapshot {
    fn has(&self, path: &str) -> bool {
        self.shelf.has(path)
    }

    fn read(&self, path: &str) -> Option<String> {
        self.texts.get(path).cloned()
    }

    fn named(&self, file: &str) -> Vec<String> {
        self.shelf.named(file)
    }

    fn inside(&self, dir: &str) -> Vec<String> {
        self.shelf.inside(dir)
    }

    fn ending(&self, end: &str) -> Vec<String> {
        self.shelf.ending(end)
    }
}

impl SourceRepository for Snapshot {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn location(&self) -> String {
        format!("git:{}", self.name)
    }

    fn list(&self) -> Result<Vec<String>> {
        Ok(self.sources())
    }

    fn read(&self, path: &str) -> Option<String> {
        self.texts.get(path).cloned()
    }
}
