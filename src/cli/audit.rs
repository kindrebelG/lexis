//! `lexis audit`: claims about boundaries, with the lines they rest on.

use super::args::AuditArgs;
use super::exact::exact;
use super::wiring::{confined, dictionary, read, LANGUAGES};
use anyhow::{Context, Result};
use lexis::adapters::presentation::audit;
use lexis::application;
use lexis::application::audit::Known;
use lexis::core::audit::Audit;
use lexis::ports::SourceRepository;
use std::path::Path;

pub fn audit(a: AuditArgs) -> Result<()> {
    let known = a.links.as_deref().map(links).transpose()?.unwrap_or_default();

    let source = confined(&a.path, a.tests);
    let mut found = application::audit::run(&source, LANGUAGES, dictionary(&a.dict)?, exact(&a.path, a.tests), known, !a.brief)?;
    name_contexts(&mut found, a.contexts.as_deref())?;
    if a.json {
        println!("{}", serde_json::to_string_pretty(&audit::json(&found))?);
    } else if a.brief {
        // The file first: whoever reads the page may ask for it at once.
        if let Some(file) = &a.rest {
            std::fs::write(file, audit::brief(&found, false, a.page + 1, &|path| source.read(path)))?;
        }
        let (text, items) = audit::numbered(&found, a.all, a.page, &|path| source.read(path));
        if let Some(file) = &a.numbers {
            std::fs::write(file, audit::list(&items))?;
        }
        print!("{text}");
    } else {
        print!("{}", audit::text(&found, if a.all { usize::MAX } else { a.most }));
    }
    Ok(())
}

/// A page of the brief for an agent.
pub fn report(path: &Path, page: usize) -> Result<String> {
    let source = confined(path, false);
    let found = application::audit::run(&source, LANGUAGES, dictionary(&[])?, exact(path, false), vec![], false)?;
    Ok(audit::brief(&found, false, page, &|path| source.read(path)))
}

/// A file named on the command line goes before the one in the directory.
pub fn name_contexts(found: &mut Audit, file: Option<&Path>) -> Result<()> {
    if let Some(file) = file {
        found.name_contexts(&application::audit::named(&read(file)?, &file.display().to_string())?);
    }
    Ok(())
}

/// `user<TAB>used<TAB>line<TAB>name,name`, one link a line. The last two may
/// be missing. Any tool that knows a language better can write this.
fn links(file: &Path) -> Result<Vec<Known>> {
    let text = read(file)?;
    let rows = text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#'));
    rows.map(|(n, row)| {
        let mut cells = row.split('\t');
        let (Some(user), Some(used)) = (cells.next(), cells.next()) else {
            anyhow::bail!("{}:{}: expected `user<TAB>used`", file.display(), n + 1);
        };
        let line = cells.next().filter(|c| !c.is_empty()).map_or(Ok(1), str::parse).with_context(|| format!("{}:{}: the line is not a number", file.display(), n + 1))?;
        let names = cells.next().filter(|c| !c.is_empty()).map_or(vec!["it".into()], |c| c.split(',').map(String::from).collect());
        Ok(Known { user: user.into(), used: used.into(), line, names, only_types: false })
    })
    .collect()
}
