//! Anonymous packets and their keys as JSON.

use crate::core::packet::Unit;
use serde_json::{json, Map, Value};

pub fn packet(units: &[Unit]) -> String {
    let words = |u: &Unit| u.words.iter().map(|(w, n)| (w.clone(), json!(n))).collect::<Map<String, Value>>();
    let units: Vec<Value> = units.iter().map(|u| json!({ "id": u.id, "words": words(u) })).collect();
    let about = "Each unit is one part of the same system. `words` counts the words in its identifiers, split and in singular. Nothing else is known.";
    pretty(&json!({ "schema": "lexis.packet/1", "about": about, "units": units }))
}

/// Which file each unit is, and which files are in none. Not for the reader
/// of the packet.
pub fn key(units: &[Unit], paths: &[String], left_out: &[(String, String)]) -> String {
    let files: Map<String, Value> = units.iter().map(|u| (u.id.clone(), json!(paths[u.file]))).collect();
    let left_out: Map<String, Value> = left_out.iter().map(|(path, why)| (path.clone(), json!(why))).collect();
    pretty(&json!({ "schema": "lexis.packet-key/1", "files": files, "left_out": left_out }))
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).expect("a value serializes")
}
