//! `lexis scan`: analyse a directory and write the requested reports.

use super::args::ScanArgs;
use super::wiring::{self, LANGUAGES};
use anyhow::Result;
use lexis::adapters::presentation::audit;
use lexis::adapters::presentation::html::HtmlRenderer;
use lexis::adapters::presentation::json::JsonRenderer;
use lexis::adapters::presentation::terminal::paint::Style;
use lexis::adapters::presentation::terminal::{TerminalRenderer, View};
use lexis::application;
use lexis::application::analyze::{Analyzer, Settings};
use lexis::core::audit::contexts::Context;
use lexis::ports::Renderer;
use std::path::{Path, PathBuf};

pub fn scan(a: ScanArgs) -> Result<()> {
    let source = wiring::chosen(&a.path, a.tests, a.hidden, a.max_kb);
    let engine = wiring::similarity(a.gpu);
    let mut settings = Settings::default();
    settings.contexts.resolution = a.resolution;
    let ports = wiring::ports(&source, engine.as_ref());
    let mut audited = application::audit::run(&source, LANGUAGES, wiring::dictionary(&a.dict)?, super::exact::exact(&a.path, a.tests), vec![], true)?;
    super::audit::name_contexts(&mut audited, a.contexts.as_deref())?;
    let paths = |c: &Context| c.files.iter().map(|&f| audited.corpus.files[f].path.clone()).collect();
    let division = audited.contexts.iter().map(paths).collect();
    let analysis = Analyzer::new(ports, wiring::dictionary(&a.dict)?, settings).with_division(division).run()?;

    let page = page_path(&a, &analysis.name);
    let claims = page.is_some().then(|| audit::json(&audited));
    if !a.quiet {
        let terminal = TerminalRenderer { style: Style::detect(a.color), view: View { depth: a.depth, rows: a.rows, details: a.details }, audit: Some(audited) };
        print!("{}", terminal.render(&analysis));
    }
    if let Some(p) = &a.json {
        let json = JsonRenderer { pretty: true }.render(&analysis);
        if p.as_os_str() == "-" {
            println!("{json}");
        } else {
            std::fs::write(p, json)?;
        }
    }
    if let Some(p) = page {
        std::fs::write(&p, HtmlRenderer { audit: claims }.render(&analysis))?;
        if !a.quiet {
            println!("  report  {}\n", p.canonicalize().unwrap_or(p.clone()).display());
        }
        if a.open {
            open(&p);
        }
    }
    Ok(())
}

/// Where the HTML report goes, if one was asked for.
fn page_path(a: &ScanArgs, name: &str) -> Option<PathBuf> {
    match &a.html {
        Some(p) if !p.as_os_str().is_empty() => Some(p.clone()),
        Some(_) => Some(default_page(name)),
        None => a.open.then(|| default_page(name)),
    }
}

fn default_page(name: &str) -> PathBuf {
    let slug: String = name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    PathBuf::from(format!("lexis-{slug}.html"))
}

fn open(p: &Path) {
    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    let _ = std::process::Command::new(opener).arg(p).status();
}
