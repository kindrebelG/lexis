//! What a change took out of the code and not out of the rest.

use crate::core::leftovers::Leftover;
use serde_json::{json, Value};
use std::fmt::Write;

const WORDS: usize = 8;
const PLACES: usize = 3;

/// Nothing, if there is nothing to tell.
pub fn text(found: &[Leftover], by: &str) -> String {
    let mut out = String::new();
    if found.is_empty() {
        return out;
    }
    let _ = writeln!(out, "\nTaken out of the code in {by}, still in queries, settings or documents ({}). If it is stored or read there, that needs its own change", found.len());
    for l in found.iter().take(WORDS) {
        let instead = l.instead.as_ref().map_or(String::new(), |i| format!(", now `{i}`"));
        let _ = writeln!(out, "  `{}` was in {} places of the code, is in {}{instead}", l.word, l.was, l.is);
        // A query fails where a document is only out of date.
        let mut at: Vec<_> = l.at.iter().collect();
        at.sort_by_key(|(path, line, _)| (path.ends_with("md") || path.ends_with("mdx"), path, *line));
        for (path, line, says) in at.iter().take(PLACES) {
            let _ = writeln!(out, "      {path}:{line} {says}");
        }
        if at.len() > PLACES {
            let _ = writeln!(out, "      and {} more lines", at.len() - PLACES);
        }
    }
    if found.len() > WORDS {
        let _ = writeln!(out, "  ... {} more", found.len() - WORDS);
    }
    out
}

pub fn json(found: &[Leftover]) -> Value {
    found.iter().map(|l| json!({ "word": l.word, "was": l.was, "is": l.is, "instead": l.instead,
        "at": l.at.iter().map(|(path, line, says)| json!({ "path": path, "line": line, "says": says })).collect::<Vec<_>>() })).collect()
}
