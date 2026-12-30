//! Several people in one repository: versions read straight from git, on the
//! command line and as an agent asks for them.

mod common;

use common::{ok, scratch};
use rmcp::model::CallToolRequestParams;
use rmcp::service::{ClientLifecycleMode, ClientServiceExt};
use rmcp::transport::TokioChildProcess;
use std::path::{Path, PathBuf};
use std::process::Command;

fn git(at: &Path, args: &[&str]) {
    let set = ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false", "-c", "core.hooksPath=/dev/null"];
    let done = Command::new("git").arg("-C").arg(at).args(set).args(args).output().unwrap();
    assert!(done.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&done.stderr));
}

fn write(at: &Path, path: &str, text: &str) {
    let file = at.join(path);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, text).unwrap();
}

/// `main`; `dearer`, where `price` takes one thing more; and a second worktree
/// on `billing`, where a new file uses `price` and nothing is committed yet.
fn shop(name: &str) -> (PathBuf, PathBuf) {
    let root = scratch(name);
    let (shop, beside) = (root.join("shop"), root.join("beside"));
    std::fs::create_dir_all(&shop).unwrap();
    git(&shop, &["init", "-q", "-b", "main"]);
    write(&shop, "src/order/price.ts", "export function price(order: Order) { return order.total }\n");
    git(&shop, &["add", "-A"]);
    git(&shop, &["commit", "-qm", "start"]);
    git(&shop, &["worktree", "add", "-q", "-b", "billing", beside.to_str().unwrap()]);
    git(&shop, &["checkout", "-q", "-b", "dearer"]);
    write(&shop, "src/order/price.ts", "export function price(order: Order, tax: Tax) { return order.total }\n");
    git(&shop, &["commit", "-qam", "tax"]);
    write(&beside, "src/billing/bill.ts", "import { price } from '../order/price';\nexport function bill(order) { return price(order) }\n");
    (shop, beside)
}

#[test]
fn a_change_somebody_else_relies_on_is_found_across_worktrees_and_branches() {
    let (shop, beside) = shop("together");
    let told = |out: &str| {
        assert!(out.contains("`price` was `(Order)`, is `(Order, Tax)`, at src/order/price.ts:1"), "{out}");
        assert!(out.contains("src/billing/bill.ts:2 export function bill(order) { return price(order) }"), "{out}");
    };
    // Not committed yet, seen from either side.
    told(&ok(&["conflicts", "--repo", shop.to_str().unwrap()]));
    told(&ok(&["conflicts", "--repo", beside.to_str().unwrap()]));
    git(&beside, &["add", "-A"]);
    git(&beside, &["commit", "-qm", "bill"]);
    told(&ok(&["conflicts", "dearer", "billing", "--repo", shop.to_str().unwrap()]));
    // Every branch at once; `main` holds nothing new.
    told(&ok(&["conflicts", "--branches", "--repo", beside.to_str().unwrap()]));
    let merged = ok(&["conflicts", "main", "billing", "--repo", shop.to_str().unwrap()]);
    assert!(merged.contains("main holds nothing that billing does not have already"), "{merged}");
}

#[test]
fn a_review_takes_branches() {
    let (shop, beside) = shop("review-git");
    let at = beside.to_str().unwrap();
    // The new file is not committed; the other branch's change is not its own.
    assert!(ok(&["review", "--repo", at]).contains("1 changed files"));
    assert!(ok(&["review", "dearer", "--repo", at]).contains("1 changed files"));
    assert!(ok(&["review", "main..dearer", "--repo", shop.to_str().unwrap()]).contains("1 changed files"));
}

#[test]
fn fitness_stops_a_new_loop_and_a_core_that_reaches_outside() {
    let root = scratch("fitness");
    let run = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_lexis")).arg("fitness").args(args).arg("--repo").arg(&root).output().unwrap();
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, ".lexis.fitness", "core src/order\n");
    write(&root, "src/order/price.ts", "export function price(n: number) { return n }\n");
    for name in ["tax", "sum", "line", "rate"] {
        write(&root, &format!("src/order/{name}.ts"), &format!("export const {name} = 1\n"));
    }
    write(&root, "src/bill/bill.ts", "import { price } from '../order/price';\nexport function bill() { return price(1) }\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "start"]);
    assert!(run(&[]).status.success());
    write(&root, "src/order/tax.ts", "import { bill } from '../bill/bill';\nimport { readFileSync } from 'node:fs';\nexport const tax = bill() + readFileSync('x').length\n");
    let bad = run(&["main"]);
    let text = String::from_utf8_lossy(&bad.stdout).to_string();
    assert_eq!(bad.status.code(), Some(1), "{text}");
    assert!(text.contains("New loop: src/order now uses src/bill"), "{text}");
    assert!(text.contains("The core is no longer free of the outside: src/order"), "{text}");
    assert!(run(&["main", "--allow"]).status.success());
}

/// `bill` uses `price`, committed.
fn billed(name: &str) -> PathBuf {
    let root = scratch(name);
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, "src/order/price.ts", "export function price() { return 1 }\n");
    write(&root, "src/bill/bill.ts", "import { price } from '../order/price';\nexport function bill() { return price() }\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "start"]);
    root
}

fn fit(root: &Path, args: &[&str]) -> (bool, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_lexis")).arg("fitness").args(args).arg("--repo").arg(root).output().unwrap();
    (out.status.success(), format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)))
}

#[test]
fn fitness_stops_a_file_moved_without_its_importers() {
    let root = billed("moved");
    std::fs::create_dir_all(root.join("src/money")).unwrap();
    git(&root, &["mv", "src/order/price.ts", "src/money/price.ts"]);
    let (ok, text) = fit(&root, &[]);
    assert!(!ok && text.starts_with("1 thing got worse."), "{text}");
    assert!(text.contains("1 relative import now leads nowhere"), "{text}");
    assert!(text.contains("src/bill/bill.ts:1 `../order/price`"), "{text}");
    // The same from what git holds.
    git(&root, &["commit", "-qam", "moved"]);
    let (ok, text) = fit(&root, &["HEAD~1", "HEAD"]);
    assert!(!ok && text.contains("src/bill/bill.ts:1 `../order/price`"), "{text}");
    // What led nowhere already is not news, though its file has moved since.
    std::fs::create_dir_all(root.join("src/cart")).unwrap();
    git(&root, &["mv", "src/bill/bill.ts", "src/cart/bill.ts"]);
    let (ok, text) = fit(&root, &[]);
    assert!(ok && text.starts_with("Nothing got worse."), "{text}");
}

#[test]
fn fitness_stops_a_python_file_moved_without_its_importers() {
    let root = scratch("moved-python");
    let before = scratch("moved-python-before");
    let user = "from .price import price\n\ndef bill():\n    return price()\n";
    write(&before, "shop/bill.py", user);
    write(&before, "shop/price.py", "def price():\n    return 1\n");
    write(&root, "shop/bill.py", user);
    write(&root, "shop/money/price.py", "def price():\n    return 1\n");
    let (ok, text) = fit(&root, &[before.to_str().unwrap(), root.to_str().unwrap()]);
    assert!(!ok && text.contains("shop/bill.py:1 `.price`"), "{text}");
}

#[test]
fn fitness_stops_a_move_out_of_a_module_that_stays() {
    let user = "from . import price\n\ndef bill():\n    return price.price()\n";
    let price = "def price():\n    return 1\n";
    let (before, after) = (scratch("moved-member-before"), scratch("moved-member-after"));
    for (at, to) in [(&before, "shop/price.py"), (&after, "shop/money/price.py")] {
        write(at, "shop/__init__.py", "");
        write(at, "shop/bill.py", user);
        write(at, to, price);
    }
    let (ok, text) = fit(&after, &[before.to_str().unwrap(), after.to_str().unwrap()]);
    assert!(!ok && text.contains("shop/bill.py:1 `price` from `.`"), "{text}");
    // The file stays and what was in it has gone elsewhere.
    let root = billed("moved-name");
    write(&root, "src/order/price.ts", "export const rate = 1\n");
    write(&root, "src/money/price.ts", "export function price() { return 1 }\n");
    let (ok, text) = fit(&root, &[]);
    assert!(!ok && text.contains("1 relative import now leads nowhere") && text.contains("src/bill/bill.ts:1 `price` from `../order/price`"), "{text}");
}

/// A module that offers `price` in one way, then in others: nothing that asks
/// for it is left without.
fn still_offered(name: &str, user: (&str, &str), module: &str, was: &str, ways: &[&str]) {
    for (i, way) in ways.iter().enumerate() {
        let (before, after) = (scratch(&format!("{name}-before-{i}")), scratch(&format!("{name}-after-{i}")));
        for (at, text) in [(&before, was), (&after, *way)] {
            write(at, user.0, user.1);
            write(at, module, text);
        }
        let (ok, text) = fit(&after, &[before.to_str().unwrap(), after.to_str().unwrap()]);
        assert!(ok && text.starts_with("Nothing got worse."), "{way}\n{text}");
    }
}

#[test]
fn a_name_taken_out_by_a_pattern_is_still_offered() {
    let user = ("src/bill.ts", "import { price } from './price';\nexport const bill = () => price();\n");
    let ways = ["export const { price } = make();\n", "export const { cost: price, ...rest } = make();\n", "export const [tax, price] = make();\n", "export const { all: { price } } = make();\n"];
    still_offered("pattern", user, "src/price.ts", "export function price() { return 1 }\n", &ways);
}

#[test]
fn a_python_name_given_in_another_way_is_still_offered() {
    let user = ("shop/bill.py", "from .price import price\n\ndef bill():\n    return price()\n");
    let ways = [
        "price, tax = make()\n",
        "(price, *rest) = make()\n",
        "import sys\nif sys.platform:\n    price = one\nelse:\n    price = two\n",
        "try:\n    def price():\n        return 1\nexcept NameError:\n    pass\n",
        "def __getattr__(name):\n    return load(name)\n",
        "for name in NAMES:\n    globals()[name] = load(name)\n",
    ];
    still_offered("given", user, "shop/price.py", "def price():\n    return 1\n", &ways);
}

#[test]
fn model_says_in_one_line_that_imports_lead_nowhere() {
    let root = billed("model-nowhere");
    let at = root.to_str().unwrap();
    assert!(!ok(&["model", at]).contains("nowhere"));
    std::fs::remove_file(root.join("src/order/price.ts")).unwrap();
    let out = ok(&["model", at]);
    assert!(out.contains("\n1 relative import leads nowhere: `../order/price` at src/bill/bill.ts:1\n"), "{out}");
    write(&root, "src/bill/list.ts", "import './gone';\n");
    let out = ok(&["model", at]);
    assert!(out.contains("\n2 relative imports lead nowhere, the first `../order/price` at src/bill/bill.ts:1\n"), "{out}");
}

#[test]
fn fitness_says_nothing_of_packages_assets_and_what_tools_make() {
    let root = billed("made");
    write(&root, ".gitignore", "src/bill/settings.ts\nshop/_version.py\n");
    for (path, text) in [("src/bill/fixtures/sample.ts", "export const sample = 1\n"), ("src/bill/list/index.ts", "export const list = 1\n"), ("src/bill/rates.json", "{}")] {
        write(&root, path, text);
    }
    let asked = [
        "react", "@shop/money", "~/money", "./logo.svg", "./gone.css", "./table.module.scss?inline", "./rates.json", "./settings", "./$types", "./+types/bill",
        "../generated/client", "./dist/index.js", "./fixtures/sample", "./list", "../order/price.js", ".",
    ];
    write(&root, "src/bill/index.ts", "export const index = 1\n");
    write(&root, "src/bill/more.ts", &asked.iter().enumerate().map(|(i, m)| format!("import a{i} from '{m}';\n")).collect::<String>());
    write(&root, "shop/about.py", "from . import nothing\nfrom ._version import version\n");
    // A bundle as a build left it: what it asks for is inside it.
    write(&root, "public/import.e3a73ef4.js", "const trees = require('./trees');\n");
    let (ok, text) = fit(&root, &[]);
    assert!(ok && text.starts_with("Nothing got worse."), "{text}");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "more"]);
    let (ok, text) = fit(&root, &["HEAD~1", "HEAD"]);
    assert!(ok && text.starts_with("Nothing got worse."), "{text}");
}

#[test]
fn fitness_does_not_miss_what_git_holds_and_has_not_checked_out() {
    let root = scratch("not-there");
    let (lib, shop, clone) = (root.join("lib"), root.join("shop"), root.join("clone"));
    write(&lib, "price.ts", "export function price() { return 1 }\n");
    write(&shop, "src/bill/bill.ts", "import { price } from '../../ext/lib/price';\nimport { rate } from '../rate/rate';\nexport function bill() { return price() * rate() }\n");
    write(&shop, "src/rate/rate.ts", "export function rate() { return 2 }\n");
    for at in [&lib, &shop] {
        git(at, &["init", "-q", "-b", "main"]);
        git(at, &["add", "-A"]);
        git(at, &["commit", "-qm", "start"]);
    }
    git(&shop, &["-c", "protocol.file.allow=always", "submodule", "add", "-q", lib.to_str().unwrap(), "ext/lib"]);
    git(&shop, &["commit", "-qm", "lib"]);
    // As a build machine has it: the submodule is not fetched, and then only
    // part of the rest is checked out.
    git(&root, &["clone", "-q", shop.to_str().unwrap(), clone.to_str().unwrap()]);
    let (ok, text) = fit(&clone, &[]);
    assert!(ok && text.starts_with("Nothing got worse."), "{text}");
    git(&clone, &["sparse-checkout", "set", "--no-cone", "src/bill/*"]);
    assert!(!clone.join("src/rate/rate.ts").exists());
    let (_, text) = fit(&clone, &[]);
    assert!(!text.contains("nowhere:") && !text.contains("now lead"), "{text}");
}

#[test]
fn a_file_renamed_with_an_import_that_led_nowhere_is_no_news() {
    let root = billed("renamed-nowhere");
    write(&root, "src/bill/list.ts", "import { gone } from './gone';\nexport const list = () => gone();\n");
    git(&root, &["add", "-A"]);
    git(&root, &["commit", "-qm", "list"]);
    git(&root, &["mv", "src/bill/list.ts", "src/bill/index.ts"]);
    let (ok, text) = fit(&root, &[]);
    assert!(ok && text.starts_with("Nothing got worse."), "{text}");
}

#[cfg(unix)]
#[test]
fn a_path_through_a_link_does_not_hide_what_git_leaves_out() {
    let root = billed("linked");
    write(&root, ".gitignore", "src/bill/settings.ts\n");
    std::os::unix::fs::symlink("order", root.join("src/linked")).unwrap();
    write(&root, "src/bill/more.ts", "import '../linked/gone';\nimport './settings';\n");
    let (ok, text) = fit(&root, &[]);
    assert!(!ok && text.contains("1 relative import now leads nowhere") && !text.contains("./settings"), "{text}");
}

#[test]
fn model_names_the_files_of_the_largest_circles() {
    let root = scratch("model-circles");
    let one = |at: &str, used: &[&str]| {
        let name = |p: &str| p.rsplit('/').next().unwrap().to_string();
        let imports: String = used.iter().map(|u| format!("import {{ {0} }} from './{0}';\n", u)).collect();
        let calls: String = used.iter().map(|u| format!("{u}(); ")).collect();
        write(&root, &format!("{at}.ts"), &format!("{imports}export function {}() {{ {calls}}}\n", name(at)));
    };
    // Each of eight uses the next, and all of them `hub`, which leads back.
    let ring = ["a", "b", "c", "d", "e", "f", "g"];
    for (i, f) in ring.iter().enumerate() {
        one(&format!("src/big/{f}"), &[ring[(i + 1) % ring.len()], "hub"]);
    }
    one("src/big/hub", &["a"]);
    one("src/post/letter", &["mail"]);
    one("src/post/mail", &["letter"]);
    one("src/post/alone", &[]);
    let out = ok(&["model", root.to_str().unwrap()]);
    // The most tied first.
    assert!(out.contains("The largest holds 8\n      8 files in src/big: hub.ts, a.ts, b.ts, c.ts, d.ts, e.ts and 2 more\n      2 files in src/post: letter.ts, mail.ts\n"), "{out}");
}

#[test]
fn an_agent_gets_the_same_text() {
    let (shop, beside) = shop("mcp-together");
    let ask = |root: &Path, tool: &'static str, arguments: serde_json::Value| {
        let mut command = tokio::process::Command::new(env!("CARGO_BIN_EXE_lexis"));
        command.args(["mcp", "--root"]).arg(root);
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {
            let client = ().serve_with_lifecycle(TokioChildProcess::new(command).unwrap(), ClientLifecycleMode::Initialize).await.expect("handshake");
            let names: Vec<String> = client.list_all_tools().await.unwrap().iter().map(|t| t.name.to_string()).collect();
            assert_eq!(names, ["model", "audit", "about", "parts", "review", "fitness", "conflicts"]);
            let r = client.call_tool(CallToolRequestParams::new(tool).with_arguments(arguments.as_object().unwrap().clone())).await.expect("a reply");
            (r.is_error == Some(true), serde_json::to_value(&r.content[0]).unwrap()["text"].as_str().unwrap().to_string())
        })
    };
    let none = serde_json::json!({});
    let (failed, text) = ask(&shop, "conflicts", none.clone());
    assert!(!failed && text.contains("is `(Order, Tax)`"), "{text}");
    assert_eq!(ask(&shop, "about", serde_json::json!({ "subject": "price" })).1, ok(&["about", shop.to_str().unwrap(), "price", "--most", "20"]));
    assert!(ask(&beside, "review", none.clone()).1.contains("1 changed files"));
    assert_eq!(ask(&shop, "audit", none.clone()).1, ok(&["audit", shop.to_str().unwrap(), "--brief"]));
    assert!(ask(&beside, "fitness", none.clone()).1.starts_with("Nothing got worse."));
    // Neither a repository around the root nor a directory beside it is read.
    assert!(ask(&shop.join("src"), "review", none).0);
    assert!(ask(&shop, "review", serde_json::json!({ "from": beside.to_str().unwrap() })).0);
}

#[test]
fn history_tells_when_one_directory_began_to_use_another() {
    let root = scratch("history");
    let commit = |day: &str| {
        git(&root, &["add", "-A"]);
        let set = ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"];
        let done = Command::new("git").arg("-C").arg(&root).args(set).args(["commit", "-qm", day]).env("GIT_COMMITTER_DATE", format!("{day}T10:00:00Z")).output().unwrap();
        assert!(done.status.success());
    };
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, "src/order/price.ts", "export function price() { return 1 }\n");
    write(&root, "src/order/list.ts", "import { mail } from '../post/mail';\nexport function list() { return mail() }\n");
    write(&root, "src/post/mail.ts", "export function mail() { return 2 }\n");
    commit("2026-01-01");
    write(&root, "src/post/letter.ts", "import { price } from '../order/price';\nexport function letter() { return price() }\n");
    commit("2026-03-01");
    let out = ok(&["history", root.to_str().unwrap(), "--points", "2"]);
    assert!(out.contains("by 2026-03-01: 1\n      src/post -> src/order"), "{out}");
    assert!(out.contains("What got worse\n  by 2026-03-01: 1\n      new loop: src/post uses src/order (src/post/letter.ts:"), "{out}");
}

#[test]
fn the_page_knows_how_often_a_file_changed_and_what_leads_to_it() {
    let root = scratch("past");
    let commit = |day: &str| {
        git(&root, &["add", "-A"]);
        let set = ["-c", "user.name=t", "-c", "user.email=t@example.com", "-c", "commit.gpgsign=false"];
        assert!(Command::new("git").arg("-C").arg(&root).args(set).args(["commit", "-qm", day]).env("GIT_COMMITTER_DATE", format!("{day}T10:00:00Z")).output().unwrap().status.success());
    };
    git(&root, &["init", "-q", "-b", "main"]);
    write(&root, "src/order/cost.ts", "export function price() { return 1 }\n");
    write(&root, "src/order/list.ts", "import { price } from './price';\nfunction one() { return price() }\nexport function list() { return one() }\n");
    commit("2026-01-01");
    write(&root, "src/order/cost.ts", "export function price() { return 2 }\n");
    commit("2026-02-01");
    // Only moved: it is the same file as before.
    git(&root, &["mv", "src/order/cost.ts", "src/order/price.ts"]);
    commit("2026-03-01");
    let html = root.join("page.html");
    ok(&["model", root.to_str().unwrap(), "--html", html.to_str().unwrap()]);
    let page = std::fs::read_to_string(&html).unwrap();
    let data = page.split("id=\"data\">").nth(1).unwrap().split("</script>").next().unwrap();
    let data: serde_json::Value = serde_json::from_str(data).unwrap();
    let node = |name: &str| data["nodes"].as_array().unwrap().iter().find(|n| n["name"] == name).unwrap().clone();
    assert_eq!(node("price.ts")["past"][0], 1);
    assert_eq!(node("list.ts")["past"][0], 0);
    assert_eq!(node("price")["led"], 2);
    assert!(data["history"].as_array().unwrap().len() > 1);
}

#[test]
fn handing_on_what_another_directory_has_closes_a_loop_too() {
    let root = scratch("hand-on");
    write(&root, "src/order/price.ts", "import { round } from '../math/round';\nexport function price() { return round(1) }\n");
    write(&root, "src/math/round.ts", "export function round(n: number) { return n }\n");
    let after = scratch("hand-on-after");
    write(&after, "src/order/price.ts", "import { round } from '../math/round';\nexport function price() { return round(1) }\n");
    write(&after, "src/math/round.ts", "export function round(n: number) { return n }\n");
    write(&after, "src/math/index.ts", "export { price } from '../order/price';\n");
    let out = ok(&["fitness", root.to_str().unwrap(), after.to_str().unwrap(), "--allow"]);
    assert!(out.contains("New loop: src/math now uses src/order") && out.contains("src/math/index.ts:1 uses `price`"), "{out}");
}

#[test]
fn the_page_knows_what_is_written_twice_and_whether_it_still_agrees() {
    let root = scratch("copies");
    let total = |more: &str, rate: &str| format!("export function total(items: Item[], country: string) {{\n  let sum = 0;\n  for (const item of items) {{\n    if (item.free) continue;\n    if (item.weight > limit(country)) sum += surcharge(item);\n    sum += item.price * item.count;\n  }}\n{more}  if (country === 'x') return round(sum * {rate});\n  return round(sum + shipping(items, country));\n}}\n");
    write(&root, "src/shop/total.ts", &total("", "2"));
    write(&root, "src/admin/total.ts", &total("", "3"));
    let page = |name: &str| {
        let html = root.join(name);
        ok(&["model", root.to_str().unwrap(), "--html", html.to_str().unwrap()]);
        let text = std::fs::read_to_string(html).unwrap();
        text[text.find("\"copies\":").expect("copies on the page")..].chars().take(40).collect::<String>()
    };
    assert!(page("same.html").starts_with("\"copies\":[[true,["), "{}", page("same.html"));
    write(&root, "src/admin/total.ts", &total("  if (sum > 100) sum = discount(sum);\n", "3"));
    assert!(page("near.html").starts_with("\"copies\":[[false,["), "{}", page("near.html"));
}

/// Ends the program with the test, however the test ends.
struct Running(std::process::Child);

impl Drop for Running {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn a_live_page_follows_what_is_saved_and_answers_this_computer_only() {
    use std::io::{BufRead, Read, Write};
    let root = scratch("live");
    write(&root, "src/order/price.ts", "export function price() { return 1 }\n");
    write(&root, "src/order/list.ts", "import { mail } from '../post/mail';\nexport function list() { return mail() }\n");
    write(&root, "src/post/mail.ts", "export function mail() { return 2 }\n");
    let mut program = Running(Command::new(env!("CARGO_BIN_EXE_lexis")).args(["live", root.to_str().unwrap(), "--port", "0"]).stdout(std::process::Stdio::piped()).spawn().unwrap());
    let mut first = String::new();
    // Kept to the end: a program whose words nobody takes may stop.
    let mut says = std::io::BufReader::new(program.0.stdout.take().unwrap());
    says.read_line(&mut first).unwrap();
    let place = first.strip_prefix("http://").unwrap().split('/').next().unwrap().to_string();
    let ask = |head: &str| {
        let mut s = std::net::TcpStream::connect(&place).unwrap();
        write!(s, "{head}\r\n\r\n").unwrap();
        let mut all = String::new();
        s.read_to_string(&mut all).unwrap();
        all
    };
    let here = format!("Host: {place}");
    let session = || -> serde_json::Value { serde_json::from_str(ask(&format!("GET /session HTTP/1.1\r\n{here}")).split("\r\n\r\n").nth(1).unwrap()).unwrap() };
    let until = |done: &dyn Fn(&serde_json::Value) -> bool| {
        for _ in 0..100 {
            let now = session();
            if done(&now) {
                return now;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        panic!("the page did not follow: {}", session());
    };
    assert!(ask("GET / HTTP/1.1\r\nHost: elsewhere.example").starts_with("HTTP/1.1 403"));
    assert!(ask(&format!("POST /session HTTP/1.1\r\n{here}")).starts_with("HTTP/1.1 404"));
    assert!(ask(&format!("GET / HTTP/1.1\r\n{here}")).contains("connect-src 'self'"));
    assert_eq!(session()["files"].as_array().unwrap().len(), 0);

    write(&root, "src/post/letter.ts", "import { price } from '../order/price';\nexport function letter() { return price() }\n");
    let now = until(&|s| s["files"][0]["state"] == "new");
    assert!(now["worse"][0].as_str().unwrap().starts_with("new loop: src/post uses src/order"), "{now}");
    std::fs::remove_file(root.join("src/post/letter.ts")).unwrap();
    let now = until(&|s| s["files"].as_array().unwrap().is_empty());
    assert_eq!(now["worse"].as_array().unwrap().len(), 0);
    assert!(ask(&format!("POST /session HTTP/1.1\r\n{here}\r\nX-Lexis: 1")).starts_with("HTTP/1.1 202"));
    until(&|s| s["steps"].as_array().unwrap().len() == 1);
}

#[test]
fn a_wrong_path_does_not_look_like_code_with_nothing_wrong() {
    let root = scratch("wrong-path");
    write(&root, "a.php", "<?php echo 1;\n");
    let (there, gone) = (root.to_str().unwrap().to_string(), root.join("gone").to_str().unwrap().to_string());
    let says = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_lexis")).args(args).output().unwrap();
        assert!(!out.status.success() && out.stdout.is_empty(), "{args:?}");
        String::from_utf8_lossy(&out.stderr).to_string()
    };
    for args in [vec!["model", &gone], vec!["parts", &gone], vec!["about", &gone, "x"], vec!["audit", &gone, "--brief"]] {
        assert!(says(&args).contains("is not a directory"), "{args:?}");
    }
    for args in [vec!["model", &there], vec!["parts", &there], vec!["about", &there, "x"]] {
        assert!(says(&args).contains("no TypeScript, JavaScript, Rust, Python or Go in"), "{args:?}");
    }
}

#[test]
fn the_first_things_somebody_may_type_are_answered_plainly() {
    let root = scratch("first-run");
    write(&root, "src/a.ts", "export const a = 1\n");
    let run = |args: &[&str]| {
        let out = Command::new(env!("CARGO_BIN_EXE_lexis")).args(args).current_dir(&root).env("GIT_CEILING_DIRECTORIES", root.parent().unwrap()).output().unwrap();
        (out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned())
    };
    let (ok, out, _) = run(&[]);
    // Whoever reads through a pipe gets text that ends, not a server.
    assert!(ok && out.find("opens a live map").unwrap() < out.find("lexis agent").unwrap() && out.find("lexis agent").unwrap() < out.find("lexis audit").unwrap(), "{out}");
    let (ok, help, _) = run(&["--help"]);
    assert!(ok && help == out);
    for command in ["model", "live", "about", "parts", "history", "review", "fitness", "conflicts", "scan", "audit", "mcp", "agent"] {
        assert!(help.contains(&format!("lexis {command}")), "the manual lacks {command}");
        assert!(run(&[command, "--help"]).0, "{command}");
    }
    let (ok, out, _) = run(&["agent"]);
    assert!(ok && out.contains("claude mcp add lexis -- lexis mcp"), "{out}");
    let (ok, out, _) = run(&["."]);
    assert!(ok && !out.contains("Live map"), "{out}");
    let (ok, _, err) = run(&["modle"]);
    assert!(!ok && err.contains("neither a command nor a directory"), "{err}");
    let (ok, _, err) = run(&["live", "gone", "--port", "0"]);
    assert!(!ok && err.contains("gone is not a directory"), "{err}");
    let (ok, _, err) = run(&["review"]);
    assert!(!ok && err.contains("this directory is not in a git repository") && !err.contains("rev-parse"), "{err}");
    let (ok, out, err) = run(&["model", "--html", "map.html"]);
    assert!(ok && err.contains("page written to map.html"), "{err}");
    assert!(out.contains("No repeated or scattered rules found") && !out.contains("0 of 0"), "{out}");
}
