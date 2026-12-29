//! `lexis background`: calibrate how common words are in library code.

use super::wiring::{library, LANGUAGES};
use anyhow::Result;
use lexis::application::calibrate;
use lexis::core::vocabulary::commonness::Census;
use std::path::{Path, PathBuf};

pub fn background(dirs: &[PathBuf], out: &Path, min_ppm: u32) -> Result<()> {
    let mut census = Census::default();
    for dir in dirs {
        let n = calibrate::survey(&library(dir), LANGUAGES, &mut census)?;
        eprintln!("{}: {n} files", dir.display());
    }
    let (text, words) = census.background(min_ppm);
    std::fs::write(out, text)?;
    eprintln!("{words} words -> {}", out.display());
    Ok(())
}
