//! The frozen truth: written before anything is measured and checked before
//! every run, so that neither the cases nor the answers can drift unnoticed.

use crate::generate::{cases, fingerprint, Case, Layout, Plant, Split, SPLITS};
use crate::render::{render, Dress};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::path::Path;

pub fn write(dir: &Path) -> Result<()> {
    std::fs::create_dir_all(dir)?;
    for split in SPLITS {
        std::fs::write(file(dir, split), text(split))?;
    }
    Ok(())
}

pub fn check(dir: &Path, split: Split) -> Result<()> {
    let path = file(dir, split);
    let frozen = std::fs::read_to_string(&path).with_context(|| format!("no frozen truth at {}", path.display()))?;
    ensure!(frozen == text(split), "the generator no longer produces the cases frozen in {}", path.display());
    Ok(())
}

fn file(dir: &Path, split: Split) -> std::path::PathBuf {
    dir.join(format!("{}.jsonl", split.name()))
}

/// One case per line.
fn text(split: Split) -> String {
    cases(split).iter().map(|c| format!("{}\n", describe(c))).collect()
}

fn describe(c: &Case) -> Value {
    let sources: String = [Layout::Native, Layout::Layered, Layout::Shuffled]
        .into_iter()
        .flat_map(|l| render(c, l, Dress::Tidy))
        .map(|(p, t)| format!("{p}\0{t}\0"))
        .collect();
    let plants: Vec<Value> = c
        .plants
        .iter()
        .map(|p| match p {
            Plant::Misplaced { doc, home } => json!({"kind": "misplaced", "doc": doc, "home": home}),
            Plant::Split { directories, home } => json!({"kind": "split", "directories": directories, "home": home}),
            Plant::Merged { directory } => json!({"kind": "merged", "directory": directory}),
            Plant::Leak { doc } => json!({"kind": "leak", "doc": doc}),
        })
        .collect();
    json!({
        "case": c.id,
        "service": c.service,
        "expect": format!("{:?}", c.expect),
        "contexts": c.contexts.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        "truth": c.truth(),
        "plants": plants,
        "sources": format!("{:016x}", fingerprint(&sources)),
    })
}
