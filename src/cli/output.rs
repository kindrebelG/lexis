//! Files that lexis writes because it was asked to. They are always new: a
//! mistyped path must not cost anybody a source file.

use std::io::{Error, ErrorKind, Write};
use std::path::Path;

/// Write a file that does not exist yet. An existing name is refused whatever
/// it is, also a link that leads nowhere.
pub fn write_new(path: &Path, text: &str) -> std::io::Result<()> {
    // Windows would follow a dangling link and create its target.
    if path.symlink_metadata().is_ok() {
        return Err(Error::new(ErrorKind::AlreadyExists, "it already exists"));
    }
    std::fs::OpenOptions::new().write(true).create_new(true).open(path)?.write_all(text.as_bytes())
}

/// Would this new file lie inside a directory, links resolved?
pub fn is_inside(file: &Path, directory: &Path) -> bool {
    let parent = file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    match (parent.canonicalize(), directory.canonicalize()) {
        (Ok(parent), Ok(directory)) => parent.starts_with(directory),
        _ => false,
    }
}

/// Show a file or an address in the browser. Where that fails, whoever asked has
/// been told the address and can open it by hand.
pub fn browse(what: &std::ffi::OsStr) {
    let opener = if cfg!(target_os = "macos") { "open" } else if cfg!(windows) { "explorer" } else { "xdg-open" };
    let _ = std::process::Command::new(opener).arg(what).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
}

/// One more line of a report that is put together as text, so that the command
/// line and an agent's tool give the same.
macro_rules! say {
    ($out:expr) => { $out.push('\n') };
    ($out:expr, $($what:tt)*) => {{ $out.push_str(&format!($($what)*)); $out.push('\n'); }};
}
pub(super) use say;
