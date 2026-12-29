//! Reports of what tests ran, as different tools write them.

use lexis::adapters::checkout::Checkout;
use lexis::adapters::runs::Runs;
use lexis_model::Model;
use std::path::Path;

fn counts(name: &str, report: &str) -> Vec<(String, u64)> {
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("runs").join(name);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("src/a.ts"), "export function hot() {\n  return 1;\n}\nexport function cold() {\n  return 2;\n}\n").unwrap();
    let there = std::fs::canonicalize(&root).unwrap().to_string_lossy().replace('\\', "/");
    std::fs::write(root.join("lcov.info"), report.replace("ROOT", &there)).unwrap();
    let (files, sources) = Checkout::open(&root, false);
    let model = Model::read(sources, &files, &[&lexis_lang_typescript::TypeScript]);
    let runs = Runs::read(&root.join("lcov.info"), &root, &model).unwrap();
    let mut out: Vec<_> = runs.functions.iter().map(|(p, n)| (model.name(*p).to_string(), *n)).collect();
    out.sort();
    out
}

#[test]
fn functions_are_found_by_where_they_begin() {
    let both = vec![("cold".to_string(), 0), ("hot".to_string(), 7)];
    assert_eq!(counts("names", "SF:ROOT/src/a.ts\nFN:1,hot\nFN:4,cold\nFNDA:7,hot\nFNDA:0,cold\nend_of_record\n"), both);
    // Newer reports also say where a function ends.
    assert_eq!(counts("ends", "SF:src/a.ts\nFN:1,3,hot\nFN:4,6,cold\nFNDA:7,hot\nend_of_record\n"), both);
    // Only lines, from another computer; the first line runs when the file is loaded.
    assert_eq!(counts("lines", "SF:/build/x/src/a.ts\nDA:1,1\nDA:2,7\nDA:4,1\nDA:5,0\nend_of_record\n"), both);
}

#[test]
fn a_file_the_report_does_not_know_stays_unknown() {
    assert!(counts("other", "SF:ROOT/src/b.ts\nDA:2,7\nend_of_record\n").is_empty());
}

#[test]
fn the_text_names_what_no_test_runs_and_how_much_leads_there() {
    counts("text", "SF:ROOT/src/a.ts\nDA:2,7\nDA:5,0\nend_of_record\n");
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("runs/text");
    // Newer than the report: it cannot be told of this one.
    std::thread::sleep(std::time::Duration::from_millis(20));
    std::fs::write(root.join("src/b.ts"), "import { cold } from './a';\nexport function user() {\n  return cold();\n}\n").unwrap();
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_lexis")).args(["model", root.to_str().unwrap()]).output().unwrap();
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("No test runs 1 of 2 functions"), "{text}");
    assert!(text.contains("1 functions lead to `cold` at src/a.ts:4"), "{text}");
}
