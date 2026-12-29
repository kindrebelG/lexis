//! The study behind `eval/study`: synthetic services with known contexts,
//! partitioned by every arm and scored against the truth.
//!
//! ```sh
//! cargo run --release --example study -- freeze          # write the truth
//! cargo run --release --example study -- run dev LABEL   # measure
//! cargo run --release --example study -- delta LABEL DIR   # against the published tables
//! cargo run --release --example study -- pilot           # blind packets
//! cargo run --release --example study -- score FILE      # score an answer
//! cargo run --release --example study -- scores          # score all answers
//! cargo run --release --example study -- emit CASE DIR [shuffled]   # look at one case
//! ```

mod arms;
mod checks;
mod delta;
mod freeze;
mod generate;
mod measure;
mod pilot;
mod render;
mod report;
mod responses;

use anyhow::{bail, Context, Result};
use generate::SPLITS;
use rayon::prelude::*;
use std::path::{Path, PathBuf};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["freeze"] => freeze::write(&home().join("truth")),
        ["run", split, label] => run(split, label),
        ["delta", label, dir] => {
            print!("{}", delta::report(Path::new(dir), label)?);
            Ok(())
        }
        ["pilot"] => pilot::write(&pilot_home()),
        ["scores"] => responses::write(&pilot_home()),
        ["score", response] => pilot::score_response(&pilot_home(), Path::new(response)),
        ["emit", case, dir] => emit(case, Path::new(dir), generate::Layout::Native),
        ["emit", case, dir, "shuffled"] => emit(case, Path::new(dir), generate::Layout::Shuffled),
        _ => bail!("usage: study freeze | pilot | score RESPONSE | scores | run dev|held|recheck LABEL | delta LABEL DIR | emit CASE DIR [shuffled]"),
    }
}

fn home() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("eval/study")
}

fn pilot_home() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("eval/pilot")
}

fn run(name: &str, label: &str) -> Result<()> {
    let split = SPLITS.into_iter().find(|s| s.name() == name).with_context(|| format!("no such split: {name}"))?;
    freeze::check(&home().join("truth"), split)?;
    let cases = generate::cases(split);
    let split = name;
    let jobs: Vec<_> = cases.iter().flat_map(|c| arms::ALL.iter().map(move |a| (c, *a))).collect();
    let mut rows: Vec<measure::Row> = jobs.into_par_iter().map(|(c, a)| measure::measure(c, a)).collect();
    // By arm, then by case.
    let order = |r: &measure::Row| arms::ALL.iter().position(|a| a.name() == r.arm);
    rows.sort_by_key(order);
    let results = home().join("results");
    std::fs::create_dir_all(&results)?;
    std::fs::write(results.join(format!("{split}-{label}.tsv")), report::raw(&rows))?;
    let text = format!("# {split} split, {label}\n\n{} cases.\n\n{}", cases.len(), report::summary(&rows));
    std::fs::write(results.join(format!("{split}-{label}.md")), &text)?;
    println!("{text}");
    let rows: Vec<checks::Row> = cases.par_iter().map(checks::measure).collect();
    let text = format!("# {split} split, {label}: checks of the proposed arm\n\n{}", checks::summary(&rows));
    std::fs::write(results.join(format!("{split}-{label}-checks.tsv")), checks::raw(&rows))?;
    std::fs::write(results.join(format!("{split}-{label}-checks.md")), &text)?;
    println!("{text}");
    Ok(())
}

/// Write a case to disk: sources under `DIR/scan`, the truth beside them.
fn emit(id: &str, dir: &Path, layout: generate::Layout) -> Result<()> {
    let case = SPLITS.into_iter().flat_map(generate::cases).find(|c| c.id == id).with_context(|| format!("no case {id}"))?;
    let texts = render::render(&case, layout, render::Dress::Tidy);
    let mut truth = String::new();
    for ((path, text), doc) in texts.iter().zip(&case.docs) {
        let file = dir.join("scan").join(path);
        std::fs::create_dir_all(file.parent().expect("inside dir"))?;
        std::fs::write(file, text)?;
        truth.push_str(&format!("{path}\tcontext-{}\n", doc.context));
    }
    std::fs::write(dir.join("truth.tsv"), truth)?;
    Ok(())
}
