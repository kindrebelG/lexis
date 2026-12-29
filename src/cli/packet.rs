//! `lexis packet`: anonymous words for a blind reader, and the key that says
//! which unit is which file. Neither the packet nor an error message names a
//! path: whoever sees the output may be the one who must not know.

use super::wiring::{confined, dictionary, CODE_ONLY};
use anyhow::{bail, Result};
use lexis::adapters::presentation::packet;
use lexis::application::blind;
use lexis::ports::SourceRepository;
use std::path::Path;

pub fn packet(path: &Path, key: Option<&Path>, tests: bool) -> Result<()> {
    let source = confined(path, tests);
    let Ok(paths) = source.list() else { bail!("the directory cannot be read") };
    // The repository's own dictionary would be a hint, so it is not read.
    let code = blind::read_code(&source, &paths, CODE_ONLY, dictionary(&[])?);
    if code.units.is_empty() {
        bail!("no code in a supported language could be read; docs/words.md lists what a packet is made from");
    }
    if let Some(key) = key {
        if super::output::is_inside(key, path) {
            bail!("the key must be kept outside the directory it is about");
        }
        if super::output::write_new(key, &packet::key(&code.units, &code.blind.paths, &code.left_out)).is_err() {
            bail!("the key cannot be written: it must be a new file in an existing directory");
        }
    }
    if !code.left_out.is_empty() {
        eprintln!("lexis: some files were left out; the key says which and why");
    }
    println!("{}", packet::packet(&code.units));
    Ok(())
}
