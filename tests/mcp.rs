//! The MCP server over real stdin and stdout, driven by the official Rust
//! SDK's client, which shares no code with it.

mod common;

use common::{garage, lexis, ok, scratch, tree, GARAGE};
use rmcp::model::{CallToolRequestParams, CallToolResult, ProtocolVersion};
use rmcp::service::{ClientLifecycleMode, ClientServiceExt, RunningService};
use rmcp::transport::TokioChildProcess;
use rmcp::RoleClient;
use serde_json::{json, Value};
use std::path::Path;

type Client = RunningService<RoleClient, ()>;

fn run<T>(f: impl Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(f)
}

async fn connect(root: &Path, lifecycle: ClientLifecycleMode) -> Client {
    connect_to(&["mcp", "--evidence", "--root"], root, lifecycle).await
}

async fn connect_to(served: &[&str], root: &Path, lifecycle: ClientLifecycleMode) -> Client {
    let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_lexis"));
    command.args(served).arg(root);
    ().serve_with_lifecycle(TokioChildProcess::new(command).unwrap(), lifecycle).await.expect("handshake")
}

async fn call(client: &Client, tool: &'static str, arguments: Value) -> CallToolResult {
    let arguments = arguments.as_object().unwrap().clone();
    client.call_tool(CallToolRequestParams::new(tool).with_arguments(arguments)).await.expect("a reply")
}

fn value(r: &CallToolResult) -> Value {
    assert_ne!(r.is_error, Some(true), "{r:?}");
    let v = r.structured_content.clone().expect("structured content");
    let text = &serde_json::to_value(&r.content[0]).unwrap()["text"];
    assert_eq!(serde_json::from_str::<Value>(text.as_str().unwrap()).unwrap(), v, "text and structure agree");
    v
}

fn complaint(r: &CallToolResult) -> String {
    assert_eq!(r.is_error, Some(true), "{r:?}");
    serde_json::to_value(&r.content[0]).unwrap()["text"].as_str().unwrap().to_string()
}

fn cli(args: &[&str]) -> Value {
    serde_json::from_str(&ok(args)).unwrap()
}

#[test]
fn tools_return_what_the_command_line_prints() {
    let root = scratch("mcp-parity");
    garage(&root.join("before"), |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    garage(&root.join("after"), |_| None);
    let files = tree(&root);
    run(async {
        let client = connect(&root, ClientLifecycleMode::Initialize).await;
        let server = client.peer_info().expect("server info").clone();
        assert!(server.instructions.as_deref().unwrap_or("").contains("candidates"));
        let tools = client.list_all_tools().await.unwrap();
        let names: Vec<&str> = tools.iter().map(|t| t.name.as_ref()).collect();
        assert_eq!(names, ["overview", "contexts", "detail", "mismatches", "compare"]);
        assert!(tools.iter().all(|t| t.annotations.as_ref().and_then(|a| a.read_only_hint) == Some(true)));

        let at = root.join("before");
        let at = at.to_str().unwrap();
        for view in ["overview", "contexts", "mismatches"] {
            let got = value(&call(&client, view, json!({ "path": "before", "limit": 2 })).await);
            assert_eq!(got, cli(&["check", at, "--view", view, "--limit", "2"]), "{view}");
        }
        let overview = value(&call(&client, "overview", json!({ "path": "before" })).await);
        assert_eq!(overview["contexts"].as_array().unwrap().len(), GARAGE.len());
        for id in ["C1", overview["checks"][0]["id"].as_str().unwrap(), "src/parking/brake_1.py"] {
            let got = value(&call(&client, "detail", json!({ "path": "before", "id": id })).await);
            assert_eq!(got, cli(&["check", at, "--detail", id]), "{id}");
        }

        std::fs::write(root.join("snapshot.json"), ok(&["check", at, "--json"])).unwrap();
        let after = root.join("after");
        let expected = cli(&["compare", root.join("snapshot.json").to_str().unwrap(), after.to_str().unwrap(), "--json"]);
        assert_eq!(value(&call(&client, "compare", json!({ "before": "snapshot.json", "after": "after" })).await), expected);
        // A check that only changed its level is a difference here, too.
        let mut milder = serde_json::from_str::<Value>(&std::fs::read_to_string(root.join("snapshot.json")).unwrap()).unwrap();
        milder["checks"][0]["level"] = "note".into();
        std::fs::write(root.join("milder.json"), milder.to_string()).unwrap();
        let shift = value(&call(&client, "compare", json!({ "before": "snapshot.json", "after": "milder.json" })).await);
        assert_eq!((&shift["same"], &shift["reassessed"][0]["level"]), (&json!(false), &json!(["review", "note"])));
        std::fs::remove_file(root.join("milder.json")).unwrap();
        assert_eq!(expected["resolved"].as_array().unwrap().len(), 1);
        client.cancel().await.unwrap();
    });
    std::fs::remove_file(root.join("snapshot.json")).unwrap();
    assert_eq!(tree(&root), files, "the server only reads");
}

#[test]
fn clients_of_the_newest_revision_fall_back_to_the_handshake() {
    let root = scratch("mcp-auto");
    garage(&root, |_| None);
    run(async {
        let modern = ClientLifecycleMode::Auto { preferred_versions: vec![ProtocolVersion::V_2026_07_28], legacy_version: Some(ProtocolVersion::V_2025_11_25) };
        let client = connect(&root, modern).await;
        let overview = value(&call(&client, "overview", json!({})).await);
        assert_eq!(overview["answer"], "candidates");
        client.cancel().await.unwrap();
    });
}

#[test]
fn nothing_outside_the_root_can_be_read() {
    let outside = scratch("mcp-outside");
    garage(&outside.join("secret"), |_| None);
    std::fs::write(outside.join("snapshot.json"), ok(&["check", outside.join("secret").to_str().unwrap(), "--json"])).unwrap();
    let root = outside.join("root");
    garage(&root.join("repo"), |_| None);
    run(async {
        let client = connect(&root, ClientLifecycleMode::Initialize).await;
        let absolute = outside.join("secret");
        for path in ["../secret", "repo/../../secret", absolute.to_str().unwrap(), "missing", ".."] {
            let why = complaint(&call(&client, "overview", json!({ "path": path })).await);
            assert!(why.contains("inside the server's root"), "{path}: {why}");
        }
        let why = complaint(&call(&client, "compare", json!({ "before": "../snapshot.json", "after": "repo" })).await);
        assert!(why.contains("inside the server's root"), "{why}");
        // A link inside the root that leads out is outside.
        if common::junction(&root.join("linked"), &outside.join("secret")) {
            for path in ["linked", "linked/src"] {
                let why = complaint(&call(&client, "overview", json!({ "path": path })).await);
                assert!(why.contains("inside the server's root"), "{path}: {why}");
            }
            common::unlink(&root.join("linked"));
        }
        // So is a dictionary, which is read by name.
        let hints = |v: Value| v["reading"]["dictionary"].clone();
        std::fs::write(outside.join("outside.dict"), "[stop]\ngearbox\n").unwrap();
        if common::link(&root.join("repo/.lexis.dict"), &outside.join("outside.dict")) {
            assert_eq!(hints(value(&call(&client, "overview", json!({ "path": "repo" })).await)), false);
            std::fs::remove_file(root.join("repo/.lexis.dict")).unwrap();
        }
        // The conversation survives, and complaints do not name the host.
        assert_eq!(value(&call(&client, "overview", json!({ "path": "repo" })).await)["answer"], "candidates");
        std::fs::create_dir_all(root.join("hollow")).unwrap();
        let why = complaint(&call(&client, "overview", json!({ "path": "hollow" })).await);
        assert!(why.contains("no source files") && !why.contains("mcp-outside"), "{why}");
        client.cancel().await.unwrap();
    });
}

#[test]
fn bad_arguments_are_explained_and_sizes_are_capped() {
    let root = scratch("mcp-arguments");
    garage(&root, |_| None);
    run(async {
        let client = connect(&root, ClientLifecycleMode::Initialize).await;
        for (tool, arguments, why) in [
            ("overview", json!({ "limit": "many" }), "limit must be"),
            ("overview", json!({ "limit": -1 }), "limit must be"),
            ("overview", json!({ "path": 3 }), "path must be"),
            ("overview", json!({ "shell": "ls" }), "unknown argument"),
            ("detail", json!({}), "id is required"),
            ("detail", json!({ "id": "C99" }), "C99"),
            ("compare", json!({ "before": "." }), "after is required"),
        ] {
            let got = complaint(&call(&client, tool, arguments.clone()).await);
            assert!(got.contains(why), "{tool} {arguments}: {got}");
        }
        assert!(client.call_tool(CallToolRequestParams::new("write_file")).await.is_err(), "no such tool");
        // Errors do not repeat whatever they are given.
        let long = "x".repeat(300_000);
        for (tool, arguments) in [("detail", json!({ "id": long })), ("overview", json!({ "path": long })), ("overview", json!({ long.clone(): 1 }))] {
            let why = complaint(&call(&client, tool, arguments).await);
            assert!(why.len() < 1000, "{tool}: {} bytes", why.len());
        }
        let all = value(&call(&client, "detail", json!({ "id": "C1", "limit": 1_000_000 })).await);
        assert!(all["context"]["files"].as_array().unwrap().len() <= 100);
        client.cancel().await.unwrap();
    });
}

#[test]
fn a_missing_root_is_refused() {
    let (_, stderr, fine) = lexis(&["mcp", "--root", "/definitely/not/here"]);
    assert!(!fine && stderr.contains("not a directory"));
}
