//! `lexis live`: the page of `lexis model`, kept up to date while somebody
//! works, and what has changed since they began.

use super::fitness::declared;
use super::history::{worse, worse_told, Point};
use super::model::{explored, opened, ran, Before, Words};
use super::wiring::dictionary;
use anyhow::Result;
use lexis::adapters::git;
use lexis::adapters::live::{serve, Board, Watch};
use lexis::adapters::runs::usual;
use lexis_insight::insight;
use lexis_insight::rings::Rings;
use lexis_model::Model;
use lexis_tree::Files;
use serde_json::{json, Value};
use std::collections::hash_map::DefaultHasher;
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const USUAL: u16 = 7421;
/// How soon a click on "new session" is noticed when nothing else happens.
const GLANCE: Duration = Duration::from_millis(500);
/// Steps kept: the first, and the latest of the rest.
const STEPS: usize = 200;

/// What a file is like: a number that stands for its text, and its lines.
type Texts = BTreeMap<String, (u64, i64)>;

struct Step {
    at: u64,
    point: Point,
}

struct Session {
    began: Texts,
    now: Texts,
    steps: Vec<Step>,
}

impl Session {
    fn new(texts: Texts, step: Step) -> Session {
        Session { began: texts.clone(), now: texts, steps: vec![step] }
    }

    fn add(&mut self, texts: Texts, step: Step) {
        self.now = texts;
        self.steps.push(step);
        if self.steps.len() > STEPS {
            self.steps.remove(1);
        }
    }

    /// What the page adds to `told`: the same changes in its own words.
    fn worded(&self, core: &[String]) -> (Vec<Value>, Vec<Value>) {
        let (first, last) = (&self.steps[0].point, &self.steps[self.steps.len() - 1].point);
        let better = first.loops().difference(&last.loops()).map(|(a, b)| json!({ "says": format!("{a}, {b}: circle removed"), "at": "" })).collect();
        (worse_told(first, last, core), better)
    }

    fn files(&self) -> Vec<Value> {
        let gone = self.began.iter().filter(|(p, _)| !self.now.contains_key(*p)).map(|(p, t)| (p, "gone", -t.1));
        let here = self.now.iter().filter_map(|(p, t)| match self.began.get(p) {
            None => Some((p, "new", t.1)),
            Some(was) if was.0 != t.0 => Some((p, "changed", t.1 - was.1)),
            _ => None,
        });
        here.chain(gone).map(|(path, state, lines)| json!({ "path": path, "state": state, "lines": lines })).collect()
    }

    fn told(&self, version: u64, core: &[String]) -> Value {
        let (first, last) = (&self.steps[0].point, &self.steps[self.steps.len() - 1].point);
        let (was, is) = (first.loops(), last.loops());
        let better: Vec<String> = was.difference(&is).map(|(a, b)| format!("{a} and {b} no longer use each other")).collect();
        json!({
            "version": version,
            "steps": self.steps.iter().map(|s| json!({ "at": s.at, "facts": s.point.facts() })).collect::<Vec<_>>(),
            "worse": worse(first, last, core), "better": better, "files": self.files(),
        })
    }
}

fn texts(files: &dyn Files, model: &Model) -> Texts {
    model.paths.iter().filter_map(|p| {
        let text = files.read(p)?;
        let mut h = DefaultHasher::new();
        text.hash(&mut h);
        Some((p.clone(), (h.finish(), text.lines().count() as i64)))
    }).collect()
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

pub fn live(path: &Path, port: Option<u16>, open: bool, report: Option<&Path>) -> Result<()> {
    anyhow::ensure!(path.is_dir(), "{} is not a directory", path.display());
    let words = Words(dictionary(&[])?);
    let head = || git::commit(path, "HEAD").ok();
    // From before the first look, so that nothing falls in between.
    let watch = Watch::on(path)?;
    let (files, mut model) = opened(path, false)?;
    let mut commit = head();
    let written = || report.map(Path::to_path_buf).or_else(|| usual(path)).and_then(|r| std::fs::metadata(r).ok()?.modified().ok());
    let mut reported = written();
    let mut before = Before::of(path, None)?;
    let mut version = now();
    let step = |model: &Model| Step { at: now(), point: Point::of(String::new(), String::new(), model, &words) };
    let mut session = Session::new(texts(&files, &model), step(&model));
    let board = Board::default();
    let show = |version: u64, model: &Model, before: &Before, session: &Session| {
        let found = insight(model, &words);
        let rings = Rings::of(model, &words);
        // A report that is being written is read when it is done.
        let ran = ran(path, report, model).unwrap_or_default();
        let mut data = explored(path, model, &found, &rings, before, ran.as_ref());
        let told = session.told(version, &declared(path));
        data["session"] = told.clone();
        let (worse, better) = session.worded(&declared(path));
        data["session"]["worse_told"] = worse.into();
        data["session"]["better_told"] = better.into();
        board.show(version, lexis_explorer::live(&data.to_string()), told.to_string());
        told
    };
    show(version, &model, &before, &session);
    // Another project may be open already: then the next address will do.
    let address = match port {
        Some(port) => serve(port, board.clone())?,
        None => (USUAL..USUAL + 20).find_map(|p| serve(p, board.clone()).ok()).map_or_else(|| serve(0, board.clone()), Ok)?,
    };
    println!("{address}  is a live map of {}", path.canonicalize().unwrap_or_else(|_| path.into()).display());
    println!("It follows every save. Ctrl-C ends it. For an agent: {address}session, or `lexis agent`.");
    if open {
        super::output::browse(address.as_ref());
    }
    loop {
        let stirred = watch.wait(GLANCE);
        let anew = board.asked_anew();
        if !stirred && !anew {
            continue;
        }
        // In the middle of a checkout there may be nothing to read for a moment.
        let Ok((files, read)) = opened(path, false) else { continue };
        let (is, at) = (texts(&files, &read), head());
        let (edited, committed, tested) = (is != session.now, at != commit, written());
        if !edited && !committed && !anew && tested == reported {
            continue;
        }
        reported = tested;
        if committed {
            commit = at;
            before = Before::of(path, None)?;
        }
        model = read;
        if anew {
            session = Session::new(is, step(&model));
        } else if edited {
            session.add(is, step(&model));
        }
        version += 1;
        let told = show(version, &model, &before, &session);
        let count = |k: &str| told[k].as_array().map_or(0, Vec::len);
        let files = count("files");
        println!("{files} {} changed in this session, {} worse, {} better", if files == 1 { "file" } else { "files" }, count("worse"), count("better"));
        told["worse"].as_array().into_iter().flatten().filter_map(Value::as_str).for_each(|w| println!("  worse: {w}"));
    }
}
