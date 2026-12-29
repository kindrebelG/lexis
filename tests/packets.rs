//! A packet holds identifiers of code and nothing else. Formats that are not
//! code never get in, what is not code in a supported file never gets in, and
//! a file that cannot be told apart reliably is left out as a whole.

mod common;

use common::{lexis, ok, scratch};
use serde_json::Value;
use std::path::PathBuf;

const CONTROL: &[(&str, &str)] =
    &[("a.py", "def settle_refund(refund):\n    return refund.amount\n"), ("b.go", "func PackParcel(parcel Parcel) { weigh(parcel) }\n")];

fn directory(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = scratch(&format!("packets-{name}"));
    for (path, text) in CONTROL.iter().chain(files) {
        std::fs::write(dir.join(path), text).unwrap();
    }
    dir
}

/// The packet, after checking that no canary is in it or beside it.
#[track_caller]
fn packet(name: &str, files: &[(&str, &str)]) -> String {
    let dir = directory(name, files);
    let (stdout, stderr, fine) = lexis(&["packet", dir.to_str().unwrap()]);
    assert!(fine, "{name}: {stderr}");
    for canary in ["walrus", "pelican"] {
        assert!(!stdout.to_lowercase().contains(canary) && !stderr.to_lowercase().contains(canary), "{name}: {canary} in\n{stdout}{stderr}");
    }
    stdout
}

fn has(packet: &str, word: &str) -> bool {
    let v: Value = serde_json::from_str(packet).unwrap();
    v["units"].as_array().unwrap().iter().any(|u| u["words"].get(word).is_some())
}

const NOT_CODE: &[(&str, &str)] = &[
    ("app.yaml", "project: WalrusPelican\n"),
    ("app.yml", "walrus: pelican\n"),
    ("Cargo.toml", "[dependencies]\nWalrusPelican = '1'\n"),
    ("page.html", "<h1>Walrus Pelican</h1>\n"),
    ("App.vue", "<template><p>Walrus Pelican</p></template>\n<script>export function pelican() {}</script>\n"),
    ("App.svelte", "<p>Walrus Pelican</p>\n"),
    ("page.astro", "---\nconst walrus = 1\n---\n<p>Pelican</p>\n"),
    ("page.tsx", "export function Page() { return <h1>Walrus Pelican</h1>; }\n"),
    ("page.jsx", "export function Page() { return <h1>Walrus Pelican</h1>; }\n"),
    ("run.sh", "cp /srv/walrus/pelican.csv .\n"),
    ("main.tf", "resource walrus pelican {}\n"),
    ("query.sql", "select walrus from pelican;\n"),
    ("mail.php", "Dear Walrus Pelican, <?php echo $x; ?>\n"),
    ("walrus.rb", "def pelican; end\n"),
    ("Walrus.cs", "class Pelican {}\n"),
];

#[test]
fn formats_that_are_not_plain_code_have_no_say() {
    let clean = packet("formats", &[]);
    assert!(has(&clean, "refund") && has(&clean, "parcel"));
    assert_eq!(clean, packet("formats-added", NOT_CODE), "added");
    let changed: Vec<(&str, String)> = NOT_CODE.iter().map(|(p, t)| (*p, format!("{t}\n{t}walrus ' \" ` /* <\n"))).collect();
    let changed: Vec<(&str, &str)> = changed.iter().map(|(p, t)| (*p, t.as_str())).collect();
    assert_eq!(clean, packet("formats-changed", &changed), "changed");
    for one in NOT_CODE {
        assert_eq!(clean, packet("formats-one", &[*one]), "{}", one.0);
    }
}

#[test]
fn a_directory_without_supported_code_is_declined() {
    let dir = scratch("packets-walrus-only");
    for (path, text) in NOT_CODE {
        std::fs::write(dir.join(path), text).unwrap();
    }
    let key = scratch("packets-only-key").join("key.json");
    let (stdout, stderr, fine) = lexis(&["packet", dir.to_str().unwrap(), "--key", key.to_str().unwrap()]);
    assert!(!fine && stdout.is_empty() && !key.exists());
    assert!(stderr.contains("supported") && !stderr.to_lowercase().contains("walrus") && !stderr.to_lowercase().contains("pelican"), "{stderr}");
}

#[test]
fn the_key_says_what_was_left_out_and_the_packet_does_not() {
    let dir = directory("key", &[("app.yaml", "project: WalrusPelican\n"), ("odd.js", "const x = {} / 2 / invoice;\n")]);
    let key = scratch("packets-key-beside").join("key.json");
    let (stdout, stderr, fine) = lexis(&["packet", dir.to_str().unwrap(), "--key", key.to_str().unwrap()]);
    assert!(fine && !stdout.contains("left_out") && !stderr.contains("yaml") && !stderr.contains("odd"), "{stderr}");
    let key: Value = serde_json::from_str(&std::fs::read_to_string(key).unwrap()).unwrap();
    assert_eq!(key["files"].as_object().unwrap().len(), CONTROL.len());
    assert_eq!(key["left_out"]["app.yaml"], "not a supported language");
    assert!(key["left_out"]["odd.js"].as_str().unwrap().starts_with("ambiguous"), "{key}");
}

/// `around` gives a file for some text inside a region that is not code. All
/// texts must read alike, and the words after the region must be there.
#[track_caller]
fn hidden(name: &str, file: &str, around: impl Fn(&str) -> String, texts: &[&str]) {
    let clean = packet(name, &[(file, &around("x"))]);
    for word in ["invoice", "ledger"] {
        assert!(has(&clean, word), "{name}: {word} is lost:\n{}\n{clean}", around("x"));
    }
    for text in texts {
        assert_eq!(clean, packet(name, &[(file, &around(text))]), "{name}: {text:?} reads differently");
    }
}

const PLAIN: &[&str] = &["walrus pelican", "use walrus", "import pelican", "@generated DO NOT EDIT", "require(walrus"];

fn plus<'a>(more: &[&'a str]) -> Vec<&'a str> {
    PLAIN.iter().chain(more).copied().collect()
}

#[test]
fn rust_regions() {
    let after = "\nfn charge_invoice(invoice: &Invoice) -> Ledger { invoice.ledger() }\n";
    let file = |literal: String| format!("fn note() {{ log({literal}); }}{after}");
    hidden("rust-lines", "c.rs", |t| file(format!("\"a\n{t}\nb\"")), &plus(&["\\\" walrus", "walrus\n\npelican", "'", "/* walrus", "// walrus"]));
    hidden("rust-raw", "c.rs", |t| file(format!("r\"{t}\"")), &plus(&["walrus \\", "'", "/*"]));
    hidden("rust-hashed", "c.rs", |t| file(format!("br##\"{t}\"##")), &plus(&["\" walrus \"", "\"# walrus \"", "walrus \\", "\n\" pelican\n"]));
    hidden("rust-nested", "c.rs", |t| format!("/* outer /* inner */ {t} */{after}"), &plus(&["walrus /* pelican */ walrus", "\"", "'", "\nwalrus\n"]));
    hidden("rust-chars", "c.rs", |t| format!("fn is(c: char) -> bool {{ c == '\"' || c == '\\'' || c == '\\u{{1F}}' || is(\"{t}\") }}{after}"), PLAIN);
    hidden("rust-lifetime", "c.rs", |t| format!("fn first<'a, 'b>(x: &'a str) -> &'a str {{ log(\"{t}\"); x }}{after}"), PLAIN);
    hidden("rust-raw-name", "c.rs", |t| format!("fn r#type(r: u8) {{ log(r#\"{t}\"#) }}{after}"), PLAIN);
}

#[test]
fn java_regions() {
    let after = "\n  void chargeInvoice(Invoice invoice) { settle(invoice.ledger); }\n}\n";
    let file = |body: String| format!("class Billing {{\n  void note() {{ {body} }}{after}");
    hidden("java-block", "C.java", |t| file(format!("log(\"\"\"\n    {t}\n    \"\"\");")), &plus(&["\"walrus\"", "\"\" walrus", "\\\"\"\" walrus", "'", "/* walrus", "walrus\n\n  pelican"]));
    hidden("java-chars", "C.java", |t| file(format!("if (c == '\"' || c == '\\'') log(\"{t}\");")), PLAIN);
    hidden("java-comment", "C.java", |t| file(format!("/* /* {t} */")), &plus(&["\"", "'"]));
}

#[test]
fn go_regions() {
    let after = "\nfunc ChargeInvoice(invoice Invoice) { settle(invoice.ledger) }\n";
    hidden("go-raw", "c.go", |t| format!("func note() {{ log(`{t}`) }}{after}"), &plus(&["walrus \\", "\\", "\" walrus", "' walrus", "walrus\n\"pelican\n", "// walrus"]));
    hidden("go-tag", "c.go", |t| format!("type Item struct {{ Total int `json:\"{t}\"` }}{after}"), PLAIN);
    hidden("go-runes", "c.go", |t| format!("func is(c rune) bool {{ return c == '\"' || c == '`' || c == '\\'' || has(\"{t}\") }}{after}"), PLAIN);
}

#[test]
fn script_regions() {
    let after = "\nexport function chargeInvoice(invoice) { return settle(invoice.ledger); }\n";
    for file in ["c.ts", "c.js"] {
        hidden("template", file, |t| format!("log(`{t}`);{after}"), &plus(&["\\` walrus", "' walrus", "walrus\n\"pelican", "$walrus {pelican}"]));
        hidden("template-nested", file, |t| format!("log(`a ${{ x ? `{t}` : \"}}\" }} {t} ${{ {{ a: '`' }} }}`);{after}"), &plus(&["${ `walrus` }", "${ '}' } walrus", "${ /* } ` */ 1 } walrus"]));
        hidden("regex", file, |t| format!("const p = /[/\"']{t}\\//gi; if (x) /\"{t}/.test(y); const q = (a + b) / 2;{after}"), &["walrus pelican", "\\/walrus", "[`]walrus"]);
        hidden("shebang", file, |t| format!("#!/usr/bin/env {t}\n{after}"), PLAIN);
        hidden("html-free", file, |t| format!("const less = a < b && b > c; log('{t}');{after}"), PLAIN);
        hidden("mark", file, |t| format!("\u{feff}import Walrus from './{t}';\nWalrus.note();{after}"), &["pelican"]);
    }
    // What stands in a hole of a template is not read, whatever it is.
    hidden("template-hole", "c.ts", |t| format!("log(`${{ walrus.pelican({t}) }}`);{after}"), &["1", "`${walrus}`"]);
}

#[test]
fn python_regions() {
    let after = "\ndef charge_invoice(invoice):\n    return settle(invoice.ledger)\n";
    hidden("py-long", "c.py", |t| format!("NOTE = 1\nlog('''{t}''')\nlog(r'''{t}'''){after}"), &plus(&["\"", "\" walrus \"", "\\''' walrus", "walrus\n# pelican\n"]));
    hidden("py-prefix", "c.py", |t| format!("log(rb'{t}' b\"{t}\" u'{t}'){after}"), &plus(&["\\' walrus", "\\\n walrus"]));
    hidden("py-format", "c.py", |t| format!("log(f\"a {{x['k']}} {t} {{y:'>{{w}}}} {{{{\"){after}"), &plus(&["{z!r} walrus", "{d[\"walrus\"]}", "{f\"{'walrus'}\"}", "{{walrus}}"]));
}

/// Files that are left out as a whole: the packet is that of the others, also
/// when what is hidden in them changes.
#[test]
fn what_cannot_be_told_apart_is_left_out() {
    let clean = packet("refused", &[]);
    for (file, text) in [
        // Markup in plain script files.
        ("c.js", "export function Page() { return <h1>Walrus Pelican</h1>; }\nfunction chargeInvoice(invoice) {}\n"),
        ("c.js", "const page = () => <>Walrus Pelican</>;\n"),
        ("c.mjs", "export default <b>Walrus</b>;\n"),
        ("c.js", "<!-- walrus pelican\nchargeInvoice(invoice)\n"),
        // A slash that may divide or begin a pattern.
        ("c.js", "function f() {} /walrus'/.test(x); g('pelican');\n"),
        ("c.ts", "i++ /walrus/ 2; g('pelican');\n"),
        // Never closed.
        ("c.ts", "log(`walrus ${ x );\npelican();\n"),
        ("c.ts", "log('walrus\npelican();\n"),
        ("c.go", "var x = `walrus\nfunc Pelican() {}\n"),
        ("c.rs", "/* /* walrus */ fn pelican() {}\n"),
        ("c.rs", "fn walrus() { log(r##\"pelican\"#) }\n"),
        ("c.py", "log('''walrus\ndef pelican(): pass\n"),
        ("C.java", "class Walrus { String a = \"\"\"\n pelican\"; }\n"),
        // Escapes outside strings, or that make quotes.
        ("C.java", "class A { String a = \"x\\u0022; void walrus() {} // \"; }\n"),
        ("C.java", "class \\u0057alrus {}\n"),
        ("c.ts", "const \\u0077alrus = pelican;\n"),
        ("C.java", "class A { String a = STR.\"\\{walrus(\"pelican\")}\"; }\n"),
        // Text without quotes inside a Rust macro, and a manifest in a script.
        ("c.rs", "fn page() { view! { <p>Walrus Pelican</p> } }\n"),
        ("c.rs", "#!/usr/bin/env cargo\n---\n[dependencies]\nwalrus = 1\n---\nfn pelican() {}\n"),
        ("c.py", "log(f\"{walrus # pelican\n}\")\n"),
        ("c.go", "<<<<<<< walrus-branch\nfunc Pelican() {}\n=======\n>>>>>>> pelican\n"),
    ] {
        assert_eq!(clean, packet("refused", &[(file, text)]), "{file}: {text}");
    }
    // Deep enough to exhaust the stack if it were followed.
    for (file, text) in [("c.ts", "`${".repeat(100_000)), ("c.py", format!("f'{}", "{x:".repeat(100_000)))] {
        assert_eq!(clean, packet("refused", &[(file, &text)]), "{file}: nested");
    }
}

#[test]
fn ordinary_check_still_reads_the_other_formats() {
    let dir = directory("check", NOT_CODE);
    let e: Value = serde_json::from_str(&ok(&["check", dir.to_str().unwrap(), "--json"])).unwrap();
    assert_eq!(e["reading"]["files"].as_u64().unwrap() as usize, CONTROL.len() + NOT_CODE.len());
}
