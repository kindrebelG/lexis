//! `lexis review`: what a change does to the boundaries.

use super::exact::known;
use super::fitness;
use super::model::Words;
use super::versions::Version;
use super::wiring::{dictionary, LANGUAGES};
use anyhow::Result;
use lexis::adapters::presentation::{leftover, loose_end, review};
use lexis::application;
use lexis::core::audit::change::{Matter, Review};
use lexis_insight::fitness::{breaks, Break, Fitness};
use lexis::core::leftovers::{leftovers, Leftover};
use lexis_insight::loose::{loose, Loose};
use std::path::{Path, PathBuf};

#[derive(clap::Args)]
pub struct ReviewArgs {
    /// What to compare with: a branch, a commit or a directory. Of a branch,
    /// only what is new since the two parted is looked at. Default: the last
    /// commit.
    before: Option<String>,
    /// The version with the change. Default: the files as they are now.
    after: Option<String>,
    /// The repository.
    #[arg(long, default_value = ".")]
    repo: PathBuf,
    #[arg(long)]
    json: bool,
    /// Include tests, specs and fixtures.
    #[arg(long)]
    tests: bool,
    /// Exit with 1 when there is something to look at.
    #[arg(long)]
    fail: bool,
}

pub fn review(a: ReviewArgs) -> Result<()> {
    let found = found(&a.repo, a.before.as_deref(), a.after.as_deref(), a.tests)?;
    if a.json {
        let mut all = review::json(&found.review);
        all["leftovers"] = leftover::json(&found.left);
        all["loose"] = loose_end::json(&found.loose);
        all["loops"] = fitness::json(&found.loops);
        println!("{}", serde_json::to_string_pretty(&all)?);
    } else {
        print!("{}", text(&found));
    }
    if a.fail && !(found.review.findings.is_empty() && found.loose.is_empty() && found.loops.is_empty()) {
        std::process::exit(1);
    }
    Ok(())
}

pub struct Found {
    review: Review,
    loops: Vec<Break>,
    left: Vec<Leftover>,
    loose: Vec<Loose>,
}

pub fn text(found: &Found) -> String {
    // What is broken comes before what is unwise.
    loose_end::text(&found.loose) + &fitness::loops(&found.loops) + &review::text(&found.review) + &leftover::text(&found.left, "this change")
}

pub fn found(repo: &Path, before: Option<&str>, after: Option<&str>, tests: bool) -> Result<Found> {
    let (old, new) = Version::pair(repo, before, after)?;
    // One reading of the trees serves both: the links the words are held
    // against, and which way the directories lean.
    let (then, now) = rayon::join(|| old.model(tests), || new.model(tests));
    let (then, now) = (then?, now?);
    let mut review = application::review::run(&*old.source(tests)?, &*new.source(tests)?, LANGUAGES, &|| dictionary(&[]), [known(&then), known(&now)])?;
    let words = Words(dictionary(&[])?);
    let loops: Vec<Break> = breaks(&Fitness::of(&then, &words), &Fitness::of(&now, &words), &[]).into_iter().filter(|b| matches!(b, Break::Loop { .. })).collect();
    // What closes a loop says more than that it goes the lesser way.
    review.findings.retain(|f| f.matter != Matter::Direction || !loops.iter().any(|b| matches!(b, Break::Loop { user, used, .. } if f.path.starts_with(&format!("{user}/")) && f.says.contains(&format!("{used}/")))));
    let ((code, rest), (new_code, new_rest)) = (old.texts(tests)?, new.texts(tests)?);
    // Tests are left behind most easily, so here they always count.
    let (was, is) = rayon::join(|| old.model(true), || new.model(true));
    Ok(Found { review, loops, left: leftovers(&code, &new_code, &rest, &new_rest), loose: loose(&was?, &is?, &|p| new.has(p)) })
}
