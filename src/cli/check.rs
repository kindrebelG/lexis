//! `lexis check` and `lexis compare`: evidence for people and programs.

use super::args::{CheckArgs, View};
use super::output::write_new;
use super::wiring::{self, confined, dictionary, processor, TECHNICAL_ROLES};
use anyhow::{anyhow, bail, Context, Result};
use lexis::adapters::presentation::evidence::{compare as changes, comparison, html, publish, text, view, Evidence, SCHEMA};
use lexis::application::examine;
use lexis::core::diagnosis::grouping::Rules;
use lexis::core::vocabulary::dictionary::Dict;
use serde_json::Value;
use std::path::Path;

/// Snapshots above this size are not something lexis wrote.
const MAX_SNAPSHOT: u64 = 64 * 1024 * 1024;

pub fn check(a: CheckArgs) -> Result<()> {
    let e = evidence(&a.path, a.tests, dictionary(&a.dict)?)?;
    let again = format!("lexis check {}", a.path.display());
    if let Some(file) = &a.html {
        write_new(file, &html::page(&e, &again)).with_context(|| format!("not writing {}", file.display()))?;
        println!("wrote {}", file.display());
        return Ok(());
    }
    let page = view::Page::new(a.limit, a.offset);
    let part = match (a.view, &a.detail) {
        (Some(View::Overview), _) => Some(view::overview(&e, page)),
        (Some(View::Contexts), _) => Some(view::contexts(&e, page)),
        (Some(View::Mismatches), _) => Some(view::mismatches(&e, page)),
        (None, Some(id)) => Some(view::detail(&e, id, page).map_err(|e| anyhow!(e))?),
        (None, None) => None,
    };
    match part {
        Some(v) => print(&v),
        None if a.json => print(&serde_json::to_value(&e)?),
        None => {
            print!("{}", text::report(&e, &again));
            Ok(())
        }
    }
}

pub fn compare(before: &Path, after: &Path, json: bool, limit: Option<usize>, tests: bool) -> Result<()> {
    let c = changes::compare(&load(before, tests)?, &load(after, tests)?);
    if json {
        return print(&view::changes(&c, view::Page::new(limit, None)));
    }
    print!("{}", comparison::text(&c));
    Ok(())
}

fn print(v: &Value) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(v)?);
    Ok(())
}

pub fn evidence(path: &Path, tests: bool, dict: Dict) -> Result<Evidence> {
    let source = confined(path, tests);
    Ok(publish(&examine::examine(wiring::ports(&source, processor()), dict, &Rules::default(), TECHNICAL_ROLES)?))
}

/// Evidence from a directory, or from a snapshot file.
pub fn load(path: &Path, tests: bool) -> Result<Evidence> {
    if !path.is_file() {
        return evidence(path, tests, dictionary(&[])?);
    }
    let shown = path.file_name().unwrap_or_default().to_string_lossy();
    if std::fs::metadata(path)?.len() > MAX_SNAPSHOT {
        bail!("{shown} is too large to be a snapshot");
    }
    let value: Value = serde_json::from_str(&wiring::read(path)?).with_context(|| format!("{shown} is not JSON"))?;
    if value["schema"] != SCHEMA {
        bail!("{shown} is not a {SCHEMA} snapshot; write one with: lexis check PATH --json > {shown}");
    }
    serde_json::from_value(value).with_context(|| format!("{shown} is damaged"))
}
