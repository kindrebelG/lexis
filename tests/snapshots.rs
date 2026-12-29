//! Snapshots of the same source made by different versions of lexis. When the
//! reading changed in between, `compare` must say so: otherwise a difference
//! between two versions looks like a change of the code.

mod common;
#[path = "../examples/study/generate.rs"]
#[allow(dead_code)]
mod generate;
#[path = "../examples/study/render.rs"]
mod render;

use common::{ok, scratch};
use generate::{cases, Layout, SPLITS};
use render::{render, Dress};
use rmcp::model::CallToolRequestParams;
use rmcp::transport::TokioChildProcess;
use rmcp::ServiceExt;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The case behind the kept snapshot. `check` of cd36434 proposed contexts in
/// it, and the reading that followed proposes none.
const CASE: &str = "one-giant-m-1";

/// Written by `lexis check scan --json` of commit cd36434, the last one that
/// read by rules 3 as they were meant.
fn kept() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/snapshots/cd36434-one-giant-m-1.json")
}

/// The same source, and the kept snapshot beside it.
fn workspace(name: &str) -> PathBuf {
    let dir = scratch(&format!("snapshots-{name}"));
    let case = SPLITS.into_iter().flat_map(cases).find(|c| c.id == CASE).unwrap();
    for (path, text) in render(&case, Layout::Native, Dress::Tidy) {
        let file = dir.join("scan").join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, text).unwrap();
    }
    std::fs::copy(kept(), dir.join("before.json")).unwrap();
    dir
}

fn cli(dir: &Path, before: &str, after: &str) -> (Value, String) {
    let (before, after) = (dir.join(before), dir.join(after));
    let args = ["compare", before.to_str().unwrap(), after.to_str().unwrap()];
    (serde_json::from_str(&ok(&[&args[..], &["--json"]].concat())).unwrap(), ok(&args))
}

/// The same question over real stdin and stdout, asked by the SDK's client.
fn mcp(dir: &Path, before: &str, after: &str) -> Value {
    let arguments = json!({ "before": before, "after": after }).as_object().unwrap().clone();
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
        let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_lexis"));
        command.args(["mcp", "--evidence", "--root"]).arg(dir);
        let client = ().serve(TokioChildProcess::new(command).unwrap()).await.expect("handshake");
        let reply = client.call_tool(CallToolRequestParams::new("compare").with_arguments(arguments)).await.expect("a reply");
        client.cancel().await.unwrap();
        assert_ne!(reply.is_error, Some(true), "{reply:?}");
        reply.structured_content.expect("structured content")
    })
}

/// The kept snapshot is of the first version, and that is said as well.
fn older() -> String {
    format!("made by different versions of lexis (0.1.0 and {})", env!("CARGO_PKG_VERSION"))
}

fn caveats(changes: &Value) -> Vec<&str> {
    changes["caveats"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect()
}

#[test]
fn a_snapshot_read_by_the_previous_rules_comes_with_a_caution() {
    let dir = workspace("previous");
    let old: Value = serde_json::from_str(&std::fs::read_to_string(kept()).unwrap()).unwrap();
    assert_eq!(old["reading"]["rules"], 3, "the kept snapshot is the old one");
    let (changes, text) = cli(&dir, "before.json", "scan");
    assert_eq!(changes["same"], false, "the source is the same and the reading is not: that is what the caution is for");
    assert_eq!(caveats(&changes), [older().as_str(), "read by different rules (3 and 4): make both snapshots again"]);
    assert!(text.contains("caution: read by different rules (3 and 4)"), "{text}");
    assert_eq!(mcp(&dir, "before.json", "scan"), changes);
}

#[test]
fn the_same_rules_raise_no_caution() {
    let dir = workspace("current");
    std::fs::write(dir.join("now.json"), ok(&["check", dir.join("scan").to_str().unwrap(), "--json"])).unwrap();
    let (changes, text) = cli(&dir, "now.json", "scan");
    assert_eq!((&changes["same"], caveats(&changes)), (&json!(true), vec![]));
    assert!(!text.contains("caution"), "{text}");
    assert_eq!(mcp(&dir, "now.json", "scan"), changes);
}

#[test]
fn two_snapshots_of_the_ambiguous_rules_do_not_pass_silently() {
    // As a build from b3ea2c9 to c967214 wrote it: this reading, and a 3.
    let dir = workspace("ambiguous");
    let mut audit: Value = serde_json::from_str(&ok(&["check", dir.join("scan").to_str().unwrap(), "--json"])).unwrap();
    audit["reading"]["rules"] = 3.into();
    std::fs::write(dir.join("audit.json"), audit.to_string()).unwrap();
    let (changes, text) = cli(&dir, "before.json", "audit.json");
    assert_eq!(changes["same"], false);
    assert_eq!(caveats(&changes), [older().as_str(), "both say rules 3, which two versions with different readings wrote: make both snapshots again"]);
    assert!(text.contains("caution: both say rules 3"), "{text}");
    assert_eq!(mcp(&dir, "before.json", "audit.json"), changes);
}
