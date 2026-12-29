//! Imports a change left leading nowhere.

use lexis_insight::loose::Loose;
use serde_json::{json, Value};
use std::fmt::Write;

const SHOWN: usize = 20;

/// Nothing, if there is nothing to tell.
pub fn text(found: &[Loose]) -> String {
    let mut out = String::new();
    if found.is_empty() {
        return out;
    }
    let _ = writeln!(out, "BROKEN by this change: {} that led somewhere before and no longer {}. Mend these first", if found.len() == 1 { "1 import".into() } else { format!("{} imports", found.len()) }, if found.len() == 1 { "does" } else { "do" });
    for l in found.iter().take(SHOWN) {
        let what = if l.names.is_empty() { format!("`{}` is not there", l.module) } else { format!("`{}` does not have `{}`", l.module, l.names.join("`, `")) };
        let now = if l.now.is_empty() { String::new() } else { format!("; now in {}", l.now.join(", ")) };
        let _ = writeln!(out, "  {}:{} {what}{now}", l.path, l.line);
    }
    if found.len() > SHOWN {
        let _ = writeln!(out, "  ... {} more, with --json", found.len() - SHOWN);
    }
    out.push('\n');
    out
}

pub fn json(found: &[Loose]) -> Value {
    found.iter().map(|l| json!({ "path": l.path, "line": l.line, "module": l.module, "names": l.names, "now": l.now })).collect()
}
