//! End-to-end tests: run the real `lexis` binary against fixture repos and
//! assert on its JSON, HTML and terminal output.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_lexis"))
}

fn shop() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/shop")
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("lexis-e2e-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn run(args: &[&str]) -> (String, String, bool) {
    let out = bin().args(args).output().expect("run lexis");
    (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned(), out.status.success())
}

fn scan_json(path: &Path, extra: &[&str]) -> Value {
    let p = path.to_str().unwrap();
    let mut args = vec!["scan", p, "--json", "-", "-q"];
    args.extend_from_slice(extra);
    let (stdout, stderr, ok) = run(&args);
    assert!(ok, "lexis failed: {stderr}");
    serde_json::from_str(&stdout).expect("valid json")
}

fn module<'a>(r: &'a Value, path: &str) -> &'a Value {
    r["modules"].as_array().unwrap().iter().find(|m| m["path"] == path).unwrap_or_else(|| panic!("no module {path}"))
}

fn file<'a>(r: &'a Value, path: &str) -> &'a Value {
    r["files"].as_array().unwrap().iter().find(|f| f["path"] == path).unwrap_or_else(|| panic!("no file {path}"))
}

fn alt(v: &Value) -> f64 {
    v["altitude"].as_f64().expect("altitude")
}

fn terms(list: &Value) -> Vec<&str> {
    list.as_array().unwrap().iter().map(|t| t[0].as_str().unwrap()).collect()
}

#[test]
fn altitude_orders_business_above_infrastructure() {
    let r = scan_json(&shop(), &[]);
    let (billing, catalog, infra) = (alt(module(&r, "billing")), alt(module(&r, "catalog")), alt(module(&r, "infra")));
    assert!(billing > infra + 0.2 && catalog > infra + 0.2, "billing {billing}, catalog {catalog}, infra {infra}");
    assert!(alt(file(&r, "billing/payment.ts")) > alt(file(&r, "billing/invoice_export.ts")));
}

#[test]
fn vocabulary_is_split_into_domain_and_machine() {
    let r = scan_json(&shop(), &[]);
    let root = &r["modules"][0];
    let domain = terms(&root["top"]);
    let machine = terms(&root["tech"]);
    for w in ["invoice", "payment", "customer"] {
        assert!(domain.contains(&w), "{w} should be domain: {domain:?}");
    }
    for w in ["s3", "bucket", "redis"] {
        assert!(machine.contains(&w), "{w} should be machine: {machine:?}");
        assert!(!domain.contains(&w), "{w} leaked into domain");
    }
    // Language keywords never show up as vocabulary.
    for w in ["fn", "def", "func", "const", "self"] {
        assert!(!domain.contains(&w) && !machine.contains(&w), "keyword {w} counted");
    }
}

#[test]
fn a_file_that_does_both_is_pointed_at_with_its_names() {
    let dir = tmp("both");
    let rules = "export function refundInvoice(invoice, customer) {\n  if (invoice.paymentOverdue) return customer.creditBalance;\n  return invoice.discountedPrice + customer.loyaltyDiscount;\n}\n";
    let work = "export function run(request, response, pool) {\n  pool.executeSql(request.queryString);\n  response.writeHeader(request.contentType);\n  request.socket.destroy();\n  pool.serialize();\n}\n";
    std::fs::write(dir.join("rules.ts"), rules).unwrap();
    std::fs::write(dir.join("work.ts"), work).unwrap();
    std::fs::write(dir.join("both.ts"), format!("{rules}{work}")).unwrap();
    let r = scan_json(&dir, &[]);
    let mixed: Vec<&str> = r["mixed"].as_array().unwrap().iter().map(|f| r["files"][f.as_u64().unwrap() as usize]["path"].as_str().unwrap()).collect();
    assert_eq!(mixed, ["both.ts"]);
    let both = file(&r, "both.ts")["mixes"].to_string();
    assert!(both.contains("paymentOverdue") && both.contains("writeHeader"), "{both}");
    assert!(alt(file(&r, "rules.ts")) > alt(file(&r, "both.ts")) && alt(file(&r, "both.ts")) > alt(file(&r, "work.ts")));
}

#[test]
fn discovers_bounded_contexts() {
    let r = scan_json(&shop(), &[]);
    let ctxs = r["contexts"].as_array().unwrap();
    assert!(ctxs.len() >= 2, "expected at least billing and catalog contexts");
    let ctx_of = |p: &str| file(&r, p)["ctx"].as_u64();
    let billing = ctx_of("billing/payment.ts").expect("payment has a context");
    assert_eq!(ctx_of("billing/refund.ts"), Some(billing));
    let catalog = ctx_of("catalog/product.py").expect("product has a context");
    assert_ne!(billing, catalog, "billing and catalog must be different contexts");
    let label: Vec<&str> = ctxs[billing as usize]["label"].as_array().unwrap().iter().map(|t| t.as_str().unwrap()).collect();
    assert!(label.iter().any(|t| ["invoice", "payment", "customer"].contains(t)), "billing label: {label:?}");
}

#[test]
fn tests_are_excluded_unless_asked() {
    let r = scan_json(&shop(), &[]);
    assert!(r["files"].as_array().unwrap().iter().all(|f| !f["path"].as_str().unwrap().starts_with("tests/")));
    let with = scan_json(&shop(), &["--tests"]);
    assert!(with["files"].as_array().unwrap().iter().any(|f| f["path"] == "tests/billing.test.ts"));
}

#[test]
fn repo_dictionary_is_loaded() {
    // shop/.lexis.dict forces `warehouse` to domain and adds a `logistics` category.
    let r = scan_json(&shop(), &[]);
    let cats: Vec<&str> = r["categories"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap()).collect();
    assert!(cats.contains(&"logistics"));
    let inv = file(&r, "catalog/inventory.py");
    assert!(terms(&inv["top"]).contains(&"warehouse"));
}

#[test]
fn output_is_deterministic() {
    let strip = |mut v: Value| {
        v["stats"]["timings"] = Value::Null;
        v
    };
    let a = strip(scan_json(&shop(), &[]));
    let b = strip(scan_json(&shop(), &[]));
    assert_eq!(a, b);
}

#[test]
fn gpu_and_cpu_agree() {
    let cpu = scan_json(&shop(), &["--gpu", "off"]);
    let gpu = scan_json(&shop(), &["--gpu", "on"]);
    let ctx = |r: &Value| r["files"].as_array().unwrap().iter().map(|f| f["ctx"].clone()).collect::<Vec<_>>();
    assert_eq!(ctx(&cpu), ctx(&gpu), "context assignment differs (gpu backend: {})", gpu["stats"]["backend"]);
}

#[test]
fn html_report_is_self_contained() {
    let dir = tmp("html");
    let out = dir.join("report.html");
    let (_, stderr, ok) = run(&["scan", shop().to_str().unwrap(), "-q", "--html", out.to_str().unwrap()]);
    assert!(ok, "{stderr}");
    let html = std::fs::read_to_string(&out).unwrap();
    assert!(html.starts_with("<!doctype html>"));
    assert!(!html.contains("/*LEXIS_DATA*/null"), "data not injected");
    assert!(!html.contains("{{TITLE}}"));
    assert!(!html.contains("src=\"http") && !html.contains("href=\"http"), "report must not load remote assets");
    // The embedded JSON parses and carries the same files.
    let start = html.find("const R=").unwrap() + "const R=".len();
    let end = start + html[start..].find(";\n").unwrap();
    let data: Value = serde_json::from_str(&html[start..end].replace("<\\/", "</")).expect("embedded json");
    assert!(data["files"].as_array().unwrap().len() >= 15);
}

#[test]
fn terminal_output_asks_five_questions() {
    let (stdout, stderr, ok) = run(&[shop().to_str().unwrap(), "--color", "false"]);
    assert!(ok, "{stderr}");
    for quality in ["Modularity", "Cohesion", "Separation of concerns", "Consistent abstraction", "Coupling"] {
        assert!(stdout.contains(quality), "missing {quality}:\n{stdout}");
    }
    assert!(!stdout.contains("altitude") && stdout.lines().count() < 50, "short and plain:\n{stdout}");
}

#[test]
fn details_have_every_section() {
    let (stdout, stderr, ok) = run(&[shop().to_str().unwrap(), "--color", "false", "--details"]);
    assert!(ok, "{stderr}");
    for section in ["altitude", "apart", "vocabulary", "modules", "contexts", "boundaries"] {
        assert!(stdout.contains(section), "missing {section}:\n{stdout}");
    }
    assert!(!stdout.contains('\x1b'), "no ANSI codes when colour is off");
    assert!(stdout.contains("billing/invoice_export.ts"));
}

#[test]
fn explain_shows_classification() {
    let (stdout, _, ok) = run(&["explain", "getS3BucketForUser"]);
    assert!(ok);
    assert!(stdout.contains("s3") && stdout.contains("cloud"));
    assert!(stdout.contains("user") && stdout.contains("domain"));
}

#[test]
fn rejects_missing_directory() {
    let (_, stderr, ok) = run(&["scan", "/definitely/not/here"]);
    assert!(!ok);
    assert!(stderr.contains("not a directory"));
}

#[test]
fn empty_directory_is_an_error_not_a_crash() {
    let dir = tmp("empty");
    let (_, stderr, ok) = run(&["scan", dir.to_str().unwrap()]);
    assert!(!ok);
    assert!(stderr.contains("no source files"));
}

#[test]
fn scans_its_own_source() {
    let r = scan_json(Path::new(env!("CARGO_MANIFEST_DIR")), &[]);
    assert!(r["stats"]["files"].as_u64().unwrap() >= 10);
    assert!(r["files"].as_array().unwrap().iter().all(|f| !f["path"].as_str().unwrap().starts_with("tests/fixtures")));
}

#[test]
fn the_audit_finds_both_planted_leaks_and_nothing_else() {
    let (out, err, ok) = run(&["audit", shop().to_str().unwrap(), "--json"]);
    assert!(ok, "{err}");
    let audit: Value = serde_json::from_str(&out).unwrap();
    let mut found: Vec<&str> = audit["claims"].as_array().unwrap().iter().map(|c| c["subject"].as_str().unwrap()).collect();
    found.sort();
    assert_eq!(found, ["billing/invoice_export.ts", "users/avatar_upload.rs"]);
}

/// A single type taken against the direction is no claim, but it is told.
#[test]
fn uses_a_claim_passes_over_are_leads() {
    let root = tmp("leads");
    let write = |path: &str, text: String| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    for (i, name) in ["Invoice", "Parcel", "Refund", "Voucher", "Carrier", "Ledger"].iter().enumerate() {
        write(&format!("src/domain/{}.ts", name.to_lowercase()), format!("export class {name}Policy {{\n  amount = {i};\n}}\n"));
        write(&format!("src/screens/{}.ts", name.to_lowercase()), format!("import {{ {name}Policy }} from '../domain/{}';\nexport interface {name}Panel {{ policy: {name}Policy }}\n", name.to_lowercase()));
    }
    write("src/domain/quote.ts", "import { ParcelPanel } from '../screens/parcel';\nexport class QuotePolicy {\n  panel?: ParcelPanel;\n}\n".into());
    let (out, err, ok) = run(&["audit", root.to_str().unwrap(), "--brief"]);
    assert!(ok, "{err}");
    let one = out.split("A single file reaches back:").nth(1).expect("there is one");
    assert!(one.contains("[types] src/domain/quote.ts:1 uses `ParcelPanel`") && one.contains("6 times the other way"), "{out}");
    let (all, _, _) = run(&["audit", root.to_str().unwrap()]);
    assert!(all.contains("src/domain/ -> src/screens/: 1 against 6"), "{all}");
    assert!(out.contains("It does not see"));
}

/// lexis keeps to its own division: a new use between directories has to be
/// agreed on, with `lexis parts . --save .lexis.parts`.
#[test]
fn no_directory_of_lexis_uses_another_unasked() {
    let root = env!("CARGO_MANIFEST_DIR");
    let run = |agreed: &std::path::Path| std::process::Command::new(env!("CARGO_BIN_EXE_lexis")).args(["parts", root, "--against"]).arg(agreed).output().unwrap();
    let agreed = std::path::Path::new(root).join(".lexis.parts");
    let found = run(&agreed);
    assert!(found.status.success(), "{}", String::from_utf8_lossy(&found.stdout));

    let text = std::fs::read_to_string(&agreed).unwrap();
    let less = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("less.parts");
    std::fs::write(&less, text.replacen("crates/insight/src -> crates/model/src\n", "", 1)).unwrap();
    let found = run(&less);
    assert!(!found.status.success());
    assert!(String::from_utf8_lossy(&found.stdout).contains("new: crates/insight/src now uses crates/model/src"));
}
