//! A review for whoever reads the change: what it does that was not done so
//! before.

use crate::core::audit::change::{Matter, Review};
use serde_json::{json, Value};
use std::fmt::Write;

fn heading(m: Matter) -> &'static str {
    match m {
        Matter::Direction => "COUPLING: uses against the way these directories depend on each other",
        Matter::Machine => "SEPARATION OF CONCERNS: files that now deal with a database, cache or service",
        Matter::Type => "COHESION: new types much like one there is",
        Matter::Copy => "COHESION: new files much like others there are",
    }
}

/// So many moves are named.
const NAMED: usize = 3;

pub fn text(r: &Review) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "lexis review · {} changed files · {} to look at", r.changed.len(), r.findings.len());
    if !r.moved.is_empty() {
        let named: Vec<String> = r.moved.iter().take(NAMED).map(|(from, to)| format!("{from} -> {to}")).collect();
        let more = r.moved.len().checked_sub(NAMED).filter(|n| *n > 0).map_or(String::new(), |n| format!(", and {n} more"));
        let _ = writeln!(out, "moved: {}{more}", named.join(", "));
    }
    let mut last = None;
    for f in &r.findings {
        if last.replace(f.matter) != Some(f.matter) {
            let _ = writeln!(out, "\n{}", heading(f.matter));
        }
        let _ = writeln!(out, "  {}:{} {}", f.path, f.line, f.says);
    }
    let _ = writeln!(out, "\nThese are facts about names and links, not verdicts: some are so on purpose. Not looked for: whether the code is right, rules written twice inside functions, uses put together at run time.");
    out
}

pub fn json(r: &Review) -> Value {
    let findings: Vec<Value> = r.findings.iter().map(|f| json!({ "matter": format!("{:?}", f.matter).to_lowercase(), "path": f.path, "line": f.line, "says": f.says })).collect();
    let moved: Vec<Value> = r.moved.iter().map(|(from, to)| json!({ "from": from, "to": to })).collect();
    json!({ "schema": "lexis.review/1", "changed": r.changed, "moved": moved, "findings": findings })
}
