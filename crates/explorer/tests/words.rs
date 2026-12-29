//! The side panel at rest says little: at most 60 words in every view and
//! colouring, and no sentence on hover longer than 14. Counted in a real
//! browser; without Chrome there is nothing to count with.

use lexis_explorer::page;
use serde_json::{json, Value};
use std::process::Command;

const CHROME: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";

/// Four folders in two circles, with something for every list of the panel.
fn repository() -> Value {
    let mut nodes = vec![json!({ "parent": -1, "kind": "module", "name": "shop", "lines": 1 })];
    let (mut links, mut files, mut functions) = (vec![], vec![], vec![]);
    for folder in ["orders", "billing", "shipping", "accounts"] {
        let dir = nodes.len();
        nodes.push(json!({ "parent": 0, "kind": "module", "name": folder, "lines": 1 }));
        for n in 0..6 {
            let file = nodes.len();
            files.push(file);
            nodes.push(json!({ "parent": dir, "kind": "file", "name": format!("{folder}_{n}.rs"), "lines": 90, "past": [n + 1, 1_700_000_000, 1_710_000_000], "outside": if n == 0 { json!(["files"]) } else { json!(null) } }));
            functions.push(nodes.len());
            nodes.push(json!({ "parent": file, "kind": "function", "name": format!("handle_{folder}_{n}"), "line": 1, "lines": 60, "led": n * 7, "ran": n % 3 * 1000 }));
        }
    }
    for (i, a) in functions.iter().enumerate() {
        links.push(json!([a, functions[(i + 6) % functions.len()], 3]));
        links.push(json!([a, functions[(i + 1) % functions.len()], 1]));
    }
    let parts: Vec<Value> = ["orders", "billing", "shipping", "accounts"].iter().enumerate().map(|(k, name)| json!({ "name": name, "label": name, "at": 1 + 13 * k, "lines": 540, "files": 6, "step": k, "circle": k / 2, "circled": 6, "outside": [] })).collect();
    let uses = json!([[0, 1, 90, false, "orders/a.rs:1", "Bill", false, true], [1, 0, 4, true, "billing/a.rs:2", "Order", false, true], [2, 3, 50, false, "shipping/a.rs:3", "User", false, true], [3, 2, 2, true, "accounts/a.rs:4", "Parcel", false, true]]);
    let notes: Vec<Value> = ["one type written twice", "one decision in many places", "values without a type", "one step taken by hand everywhere", "one directory kept twice", "written more than once"]
        .iter().enumerate().map(|(k, kind)| json!({ "kind": kind, "name": "ParcelLabel", "says": "ParcelLabel and ShippingLabel share 4 fields.", "why": "They drift.", "try": "Keep one.", "at": [files[k]], "weight": 6 - k })).collect();
    let concepts: Vec<Value> = (0..8).map(|k| json!({ "name": format!("parcel{k}"), "home": files[k], "places": [[files[k], 3]], "says": "Defined in orders/a.rs." })).collect();
    let point = |at: &str, n: u32| json!({ "at": at, "commit": "abc123def", "sizes": [["orders", 500 + n, 90]], "loops": [], "worsened": n, "worse": [{ "says": "New circle: orders uses billing", "at": "orders/a.rs:1" }], "news": 1, "new": [["orders", "billing"]],
        "facts": [["Lines", 900 + n], ["Directories", 4], ["Each linked to", 1.5], ["Lines each needs", 20], ["Folder loops", 2], ["Folders free of outside %", 75]] });
    let copies: Vec<Value> = (0..8).map(|k| json!([k % 2 == 0, [functions[k], functions[k + 9]]])).collect();
    json!({
        "name": "shop", "links": links, "nodes": nodes, "notes": notes, "concepts": concepts, "copies": copies,
        "rings": { "parts": parts, "uses": uses, "circles": [files], "lines": 2000, "free": 1200 },
        "history": [point("2026-01-01", 0), point("2026-02-01", 1)],
        "report": { "files": 24, "stale": 2 },
    })
}

/// Goes through every view and colouring and writes down what was too much.
const COUNT: &str = r#"<script>setTimeout(() => {
  const over = [], press = q => document.querySelector(q).click();
  const views = [...document.querySelectorAll('#as button')].filter(b => !b.hidden).map(b => b.value);
  const colours = [...document.querySelectorAll('#lens button')].map(b => b.value);
  const plain = v => v === 'time' || drawings.some(d => d.id === v);
  for (const view of views) for (const colour of plain(view) ? colours.slice(0, 1) : colours) {
    press(`#as button[value=${view}]`);
    if (!plain(view)) press(`#lens button[value=${colour}]`);
    const words = wordsAtRest();
    if (words > 60) over.push(`${view}/${colour}: ${words} words`);
    for (const hint of document.querySelectorAll('.hint')) for (const s of hint.textContent.split(/(?<=[.?!]) /)) if (s.split(/\s+/).length > 14) over.push(s);
  }
  document.body.dataset.counted = JSON.stringify([views.length * colours.length, [...new Set(over)]]).replaceAll('"', "'");
}, 300);</script>"#;

#[test]
fn the_panel_at_rest_stays_within_its_words() {
    if !std::path::Path::new(CHROME).exists() {
        eprintln!("not counted: no Chrome at {CHROME}");
        return;
    }
    let room = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("words-{}", std::process::id()));
    std::fs::create_dir_all(&room).unwrap();
    let file = room.join("page.html");
    std::fs::write(&file, page(&repository().to_string()).replace("</body>", &format!("{COUNT}</body>"))).unwrap();
    let out = Command::new(CHROME)
        .args(["--headless=new", "--disable-gpu", "--no-first-run", "--window-size=1400,850", "--virtual-time-budget=5000", "--dump-dom"])
        .arg(format!("--user-data-dir={}", room.join("profile").display()))
        .arg(format!("file://{}", file.display()))
        .output()
        .unwrap();
    let dom = String::from_utf8_lossy(&out.stdout);
    let counted = dom.split_once("data-counted=\"").expect("the page was counted").1.split('"').next().unwrap();
    // Every view with every colouring was looked at, and none said too much.
    assert!(counted.ends_with(",[]]"), "{counted}");
    assert!(!counted.starts_with("[0,"), "{counted}");
}
