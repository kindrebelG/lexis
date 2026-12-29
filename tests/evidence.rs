//! `lexis check` and `lexis compare` end to end: one read-only command on an
//! unfamiliar repository, the snapshot it leaves, and the recheck after a
//! change.

mod common;

use common::{garage, lexis, ok, scratch, tree, GARAGE};
use serde_json::Value;
use std::path::Path;

fn json(args: &[&str]) -> Value {
    serde_json::from_str(&ok(args)).expect("json")
}

fn list<'a>(v: &'a Value, name: &str) -> &'a Vec<Value> {
    v[name].as_array().unwrap_or_else(|| panic!("no list {name} in {v}"))
}

fn check<'a>(e: &'a Value, kind: &str) -> Vec<&'a Value> {
    list(e, "checks").iter().filter(|c| c["kind"] == kind && c["level"] == "review").collect()
}

#[test]
fn one_command_without_setup_finds_contexts_and_changes_nothing() {
    let dir = scratch("plain");
    garage(&dir, |_| None);
    let before = tree(&dir);
    let e = json(&["check", dir.to_str().unwrap(), "--json"]);
    assert_eq!(tree(&dir), before, "the repository must not be touched");
    assert_eq!(e["schema"], "lexis.evidence/1");
    assert_eq!(e["verdict"]["answer"], "candidates");
    let contexts = list(&e, "contexts");
    assert_eq!(contexts.len(), GARAGE.len());
    for k in contexts {
        let places = list(k, "directories");
        assert_eq!(places.len(), 1, "{k}");
        assert!(!list(k, "counterevidence").is_empty() && !list(k, "responsibilities").is_empty());
        let example = k["responsibilities"][0]["example"].as_str().unwrap();
        let (path, line) = example.rsplit_once(':').unwrap();
        let text = std::fs::read_to_string(dir.join(path)).unwrap();
        assert!(text.lines().nth(line.parse::<usize>().unwrap() - 1).unwrap().contains("def "), "{example} is where it says");
    }
    assert!(list(&e, "checks").is_empty(), "nothing is wrong: {}", e["checks"]);
    assert_eq!(e["layout"]["follows"], "contexts");
}

#[test]
fn the_same_source_gives_the_same_bytes_wherever_it_is() {
    let (a, b) = (scratch("same-a").join("garage"), scratch("same-b").join("garage"));
    garage(&a, |_| None);
    garage(&b, |_| None);
    let out = ok(&["check", a.to_str().unwrap(), "--json"]);
    assert_eq!(out, ok(&["check", b.to_str().unwrap(), "--json"]));
    assert_eq!(out, ok(&["check", a.to_str().unwrap(), "--json"]));
    assert!(!out.contains("same-a"), "no trace of the host's directories");
}

#[test]
fn a_misplaced_file_is_found_moved_and_gone() {
    let dir = scratch("misplaced");
    garage(&dir, |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    let before = dir.join("before.json");
    std::fs::write(&before, ok(&["check", dir.to_str().unwrap(), "--json"])).unwrap();
    let e: Value = serde_json::from_str(&std::fs::read_to_string(&before).unwrap()).unwrap();
    let found = check(&e, "misplaced-file");
    assert_eq!(found.len(), 1, "{}", e["checks"]);
    let c = found[0];
    assert_eq!(c["subject"][0], "src/parking/brake_1.py");
    for part in ["evidence", "counterevidence", "alternatives"] {
        assert!(!list(c, part).is_empty(), "{part}");
    }
    assert!(c["action"].as_str().unwrap().contains("src/repairs/") && c["disconfirm"].as_str().unwrap().contains("callers"));

    // Do what it says, then ask again.
    std::fs::rename(dir.join("src/parking/brake_1.py"), dir.join("src/repairs/brake_1.py")).unwrap();
    let d = json(&["compare", before.to_str().unwrap(), dir.to_str().unwrap(), "--json"]);
    assert_eq!(list(&d, "resolved").len(), 1);
    assert_eq!(d["resolved"][0]["id"], c["id"]);
    assert!(list(&d, "introduced").is_empty() && list(&d, "regrouped").is_empty());
    assert_eq!(d["moved"][0], serde_json::json!(["src/parking/brake_1.py", "src/repairs/brake_1.py"]));
    assert_eq!(d["same"], false);
}

#[test]
fn a_change_without_meaning_changes_nothing() {
    let dir = scratch("cosmetic");
    garage(&dir, |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    let before = scratch("cosmetic-snapshot").join("before.json");
    std::fs::write(&before, ok(&["check", dir.to_str().unwrap(), "--json"])).unwrap();
    for file in common::files(&dir) {
        let text = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, format!("# parking invoice remark\n\n{}\n", text.replace("    ", "  "))).unwrap();
    }
    let d = json(&["compare", before.to_str().unwrap(), dir.to_str().unwrap(), "--json"]);
    assert_eq!(d["same"], true, "{d}");
    assert_eq!(list(&d, "remaining").len(), 1);
}

#[test]
fn split_and_mixed_directories_are_found() {
    let dir = scratch("split");
    garage(&dir, |name| {
        let (home, file) = name.split_once('/')?;
        match home {
            "repairs" if file.contains("_1") || file.contains("_2") || file.contains("_3") => Some(format!("repairs_new/{file}")),
            "parking" | "invoicing" => Some(format!("office/{file}")),
            _ => None,
        }
    });
    let e = json(&["check", dir.to_str().unwrap(), "--json"]);
    let split = check(&e, "split-context");
    assert_eq!(split.len(), 1, "{}", e["checks"]);
    assert_eq!(split[0]["subject"], serde_json::json!(["src/repairs/", "src/repairs_new/"]));
    assert!(split[0]["alternatives"][0].as_str().unwrap().contains("same words"), "homonyms are offered as an explanation");
    let mixed = check(&e, "mixed-directory");
    assert_eq!(mixed.len(), 1);
    assert_eq!(mixed[0]["subject"][0], "src/office/");
}

#[test]
fn adapters_are_noted_and_leaks_are_reviewed() {
    let dir = scratch("adapter");
    garage(&dir, |_| None);
    let machine = |name: &str, type_name: &str| {
        let body: String = ["gearbox", "brake", "mechanic"]
            .iter()
            .map(|w| format!("def send_{w}({w}):\n    s3_bucket = redis_socket({w})\n    kafka_topic = upload_bucket({w}, s3_bucket)\n"))
            .collect();
        std::fs::write(dir.join("src/repairs").join(name), format!("class {type_name}:\n    pass\n{body}")).unwrap();
    };
    machine("gearbox_rules.py", "GearboxRules");
    machine("gearbox_adapter.py", "GearboxAdapter");
    let e = json(&["check", dir.to_str().unwrap(), "--json"]);
    let level = |file: &str| list(&e, "checks").iter().find(|c| c["subject"][0] == file && c["kind"] == "mixed-concerns").map(|c| c["level"].clone());
    assert_eq!(level("src/repairs/gearbox_rules.py"), Some("review".into()), "{}", e["checks"]);
    assert_eq!(level("src/repairs/gearbox_adapter.py"), Some("note".into()));
}

#[test]
fn a_layered_layout_is_a_choice_not_a_fault() {
    let dir = scratch("layered");
    garage(&dir, |name| {
        let (_, file) = name.split_once('/')?;
        let n: usize = file.trim_end_matches(".py").rsplit_once('_')?.1.parse().ok()?;
        Some(format!("{}/{file}", ["models", "services", "views"][n % 3]))
    });
    let e = json(&["check", dir.to_str().unwrap(), "--json"]);
    assert_eq!((list(&e, "contexts").len(), &e["layout"]["follows"]), (GARAGE.len(), &Value::from("something-else")));
    assert!(list(&e, "checks").is_empty(), "{}", e["checks"]);
}

#[test]
fn one_vocabulary_is_not_cut_in_two() {
    // Two contexts with the same words in two directories, and one context in
    // one directory, read exactly the same: neither may be called two.
    let write = |dir: &Path, homes: [&str; 2]| {
        for n in 0..12 {
            // Any word may meet any other: a pattern would be a structure.
            let word = |k: u64| GARAGE[0].1[(lexis::core::diagnosis::sampling::Stream::new(n as u64 * 100 + k).draw() % 6) as usize];
            let [a, b, c] = [word(1), word(2), word(3)];
            let at = dir.join(homes[n % 2]);
            std::fs::create_dir_all(&at).unwrap();
            std::fs::write(at.join(format!("part_{n}.py")), format!("def change_{a}({b}):\n    return {b}.{c}\ndef test_{c}({a}): pass\n")).unwrap();
        }
    };
    let (twins, single) = (scratch("twins").join("x"), scratch("single").join("x"));
    write(&twins, ["sales", "workshop"]);
    write(&single, ["all", "all"]);
    let (a, b) = (json(&["check", twins.to_str().unwrap(), "--json"]), json(&["check", single.to_str().unwrap(), "--json"]));
    assert_eq!(a["verdict"]["answer"], "one-vocabulary");
    assert_eq!((&a["verdict"]["support"], &a["vocabulary"]), (&b["verdict"]["support"], &b["vocabulary"]));
    assert!(a["verdict"]["reason"].as_str().unwrap().contains("words cannot tell"));
    assert!(list(&a, "contexts").is_empty() && list(&a, "checks").is_empty());
}

#[test]
fn views_are_bounded_and_say_what_they_left_out() {
    let dir = scratch("views");
    garage(&dir, |_| None);
    let at = dir.to_str().unwrap();
    let v = json(&["check", at, "--view", "contexts", "--limit", "1"]);
    assert_eq!((list(&v, "contexts").len(), &v["more"]), (1, &Value::from(GARAGE.len() - 1)));
    let next = json(&["check", at, "--view", "contexts", "--limit", "1", "--offset", "1"]);
    assert_ne!(v["contexts"][0]["id"], next["contexts"][0]["id"]);
    let detail = json(&["check", at, "--detail", "C1", "--limit", "2"]);
    assert_eq!(list(&detail["context"], "files").len(), 2);
    let file = detail["context"]["files"][0]["path"].as_str().unwrap();
    assert_eq!(json(&["check", at, "--detail", file])["context"]["id"], "C1");
    let (_, stderr, fine) = lexis(&["check", at, "--detail", "C99"]);
    assert!(!fine && stderr.contains("C99"));
}

#[test]
fn text_report_shows_doubts_next_to_claims() {
    let dir = scratch("text");
    garage(&dir, |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    let out = ok(&["check", dir.to_str().unwrap()]);
    for part in ["CONTEXTS", "LAYOUT", "TO REVIEW (1)", "LIMITS", "NEXT", "misplaced-file", "       do     Move it to src/repairs/", "       unless ", "actual dependencies"] {
        assert!(out.contains(part), "missing {part}:\n{out}");
    }
}

#[test]
fn damaged_and_foreign_snapshots_are_refused() {
    let dir = scratch("damaged");
    garage(&dir, |_| None);
    let bad = dir.join("bad.json");
    for (text, why) in [("{", "not JSON"), ("{\"schema\":\"other/1\"}", "not a lexis.evidence/1"), ("{\"schema\":\"lexis.evidence/1\"}", "damaged")] {
        std::fs::write(&bad, text).unwrap();
        let (_, stderr, fine) = lexis(&["compare", bad.to_str().unwrap(), dir.to_str().unwrap()]);
        assert!(!fine && stderr.contains(why), "{text}: {stderr}");
    }
}

#[test]
fn packets_hold_no_canary_and_do_not_follow_folders() {
    let canaries = ["walrus", "pelican", "giraffe", "ocelot"];
    let plant = |dir: &Path, order: usize| {
        garage(dir, |name| Some(format!("walrus{}/{name}", (name.len() * order) % 3)));
        std::fs::write(dir.join(".lexis.dict"), "[domain]\nocelot\n[stop]\ngearbox\n").unwrap();
        for file in common::files(dir).into_iter().filter(|f| f.extension().is_some_and(|x| x == "py")) {
            let text = std::fs::read_to_string(&file).unwrap();
            std::fs::write(&file, format!("from walrus.pelican import Pelican\n# giraffe\n{text}\nx = 'giraffe'\n")).unwrap();
        }
    };
    let (a, b) = (scratch("walrus-a"), scratch("ocelot-b"));
    plant(&a, 1);
    plant(&b, 2);
    let key = scratch("key").join("key.json");
    let (packet, stderr, fine) = lexis(&["packet", a.to_str().unwrap(), "--key", key.to_str().unwrap()]);
    assert!(fine, "{stderr}");
    assert!(canaries.iter().all(|c| !packet.to_lowercase().contains(c) && !stderr.to_lowercase().contains(c)));
    assert!(packet.contains("gearbox"), "the repository's own dictionary is a hint and must not be read");
    assert_eq!(packet, ok(&["packet", b.to_str().unwrap()]), "other folders, same packet");
    let units: Value = serde_json::from_str(&packet).unwrap();
    assert!(list(&units, "units").iter().all(|u| u.as_object().unwrap().len() == 2), "an id and words, nothing else");
    assert!(std::fs::read_to_string(&key).unwrap().contains("walrus"), "the key does know");
}

#[test]
fn packet_errors_do_not_name_the_place() {
    let empty = scratch("walrus-empty");
    let gone = empty.join("pelican");
    for place in [&empty, &gone] {
        let (stdout, stderr, fine) = lexis(&["packet", place.to_str().unwrap(), "--key", gone.join("giraffe").to_str().unwrap()]);
        assert!(!fine && stdout.is_empty());
        assert!(["walrus", "pelican", "giraffe"].iter().all(|c| !stderr.contains(c)), "{stderr}");
    }
    garage(&empty, |_| None);
    let (stdout, stderr, fine) = lexis(&["packet", empty.to_str().unwrap(), "--key", gone.join("giraffe").to_str().unwrap()]);
    assert!(!fine && stdout.is_empty() && !stderr.contains("giraffe"), "{stderr}");
}

/// Two snapshots of the same repository, the second changed as JSON.
fn changed(name: &str, change: impl Fn(&mut Value)) -> (Value, String) {
    let dir = scratch(name);
    garage(&dir, |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    let out = scratch(&format!("{name}-snapshots"));
    let mut e = json(&["check", dir.to_str().unwrap(), "--json"]);
    std::fs::write(out.join("a.json"), e.to_string()).unwrap();
    change(&mut e);
    std::fs::write(out.join("b.json"), e.to_string()).unwrap();
    let (a, b) = (out.join("a.json"), out.join("b.json"));
    let args = ["compare", a.to_str().unwrap(), b.to_str().unwrap()];
    (json(&[&args[..], &["--json"]].concat()), ok(&args))
}

#[test]
fn one_file_among_many_is_a_difference() {
    // 101 of 102 files rounds to 1.00.
    let many = |e: &mut Value, n: usize| {
        let file = |i: usize| serde_json::json!({ "path": format!("src/x/{i:03}.py"), "settled": 1.0, "words": format!("{i:016x}") });
        e["contexts"][0]["files"] = (0..n).map(file).collect();
    };
    let dir = scratch("many");
    garage(&dir, |_| None);
    let mut e = json(&["check", dir.to_str().unwrap(), "--json"]);
    let (a, b) = (dir.join("a.json"), dir.join("b.json"));
    many(&mut e, 101);
    std::fs::write(&a, e.to_string()).unwrap();
    many(&mut e, 102);
    std::fs::write(&b, e.to_string()).unwrap();
    for (from, to, side) in [(&a, &b, "gained"), (&b, &a, "lost")] {
        let args = ["compare", from.to_str().unwrap(), to.to_str().unwrap()];
        let d = json(&[&args[..], &["--json"]].concat());
        let changed: Vec<&Value> = list(&d, "contexts").iter().filter(|m| m[side] != serde_json::json!([])).collect();
        assert_eq!(d["same"], false);
        assert_eq!((changed.len(), &changed[0][side]), (1, &serde_json::json!(["src/x/101.py"])));
        assert!(changed[0]["overlap"].as_f64().unwrap() < 1.0);
        assert!(ok(&args).contains(&format!("1 {side}")));
    }
}

#[test]
fn a_changed_level_or_confidence_is_a_difference() {
    let (d, text) = changed("level", |_| {});
    assert_eq!((&d["same"], list(&d, "reassessed").len()), (&Value::Bool(true), 0), "{text}");
    for (field, value) in [("level", "note"), ("confidence", "moderate")] {
        let (d, text) = changed(&format!("level-{field}"), |e| e["checks"][0][field] = value.into());
        assert_eq!(d["same"], false, "{field}");
        assert_eq!(list(&d, "remaining").len(), 1);
        assert_eq!(d["reassessed"][0][field][1], value);
        assert!(text.contains("reassessed: misplaced-file-") && text.contains(value), "{text}");
    }
    let (d, text) = changed("context-confidence", |e| e["contexts"][0]["confidence"] = "weak".into());
    assert!(d["same"] == false && text.contains("confidence strong → weak"), "{text}");
}

#[test]
fn files_that_fall_out_of_every_context_are_a_difference() {
    let (d, text) = changed("ungrouped", |e| e["ungrouped"] = serde_json::json!(["src/new.py"]));
    assert_eq!((&d["same"], &d["now_ungrouped"]), (&Value::Bool(false), &serde_json::json!(["src/new.py"])));
    assert!(text.contains("now in no context: src/new.py"));
}

#[test]
fn snapshots_read_by_other_rules_are_not_compared_silently() {
    let (d, text) = changed("rules", |e| {
        e["reading"].as_object_mut().unwrap().remove("rules");
    });
    assert!(d["caveats"][0].as_str().unwrap().contains("different rules") && text.contains("caution"), "{text}");
}

#[test]
fn answers_stay_small_whatever_the_source_says() {
    let dir = scratch("huge");
    garage(&dir, |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    let mut e = json(&["check", dir.to_str().unwrap(), "--json"]);
    let evidence: lexis::adapters::presentation::evidence::Evidence = {
        let long = "long name ".repeat(5000);
        let many = |v: &Value, n: usize| Value::Array(vec![v.clone(); n]);
        let mut check = e["checks"][0].clone();
        check["claim"] = long.clone().into();
        for list in ["evidence", "counterevidence", "alternatives", "subject", "contexts"] {
            check[list] = many(&check[list][0], 500);
        }
        check["counterevidence"][0] = long.clone().into();
        e["checks"] = many(&check, 300);
        let mut context = e["contexts"][0].clone();
        context["name"] = long.into();
        for list in ["files", "directories", "words", "responsibilities"] {
            context[list] = many(&context[list][0], 500);
        }
        e["contexts"] = many(&context, 300);
        serde_json::from_value(e.clone()).unwrap()
    };
    use lexis::adapters::presentation::evidence::{compare::compare, view};
    let page = view::Page::new(Some(100), None);
    let check = evidence.checks[0].id.clone();
    let fewer = lexis::adapters::presentation::evidence::Evidence { checks: vec![], contexts: vec![], ..evidence.clone() };
    for (name, v) in [
        ("overview", view::overview(&evidence, page)),
        ("contexts", view::contexts(&evidence, page)),
        ("mismatches", view::mismatches(&evidence, page)),
        ("context", view::detail(&evidence, "C1", page).unwrap()),
        ("check", view::detail(&evidence, &check, page).unwrap()),
        ("changes", view::changes(&compare(&evidence, &fewer), page)),
    ] {
        let size = v.to_string().len();
        assert!(size <= 200_000, "{name} has {size} bytes");
        assert!(name == "changes" || v["shortened"].as_u64().unwrap() > 0, "{name} does not say that it was cut");
    }
    let v = view::mismatches(&evidence, page);
    assert_eq!(list(&v, "checks").len() as u64 + v["more"].as_u64().unwrap(), 300, "what was left out is counted");
    let why = view::detail(&evidence, &"x".repeat(100_000), page).unwrap_err();
    assert!(why.len() < 400, "{} bytes of error", why.len());
}

#[test]
fn a_limit_of_one_does_not_cut_pairs() {
    let dir = scratch("pairs");
    garage(&dir, |_| None);
    let at = dir.to_str().unwrap();
    let d = json(&["compare", at, at, "--json", "--limit", "1"]);
    assert_eq!((list(&d, "answer").len(), list(&d, "contexts").len(), &d["more"]["contexts"]), (2, 1, &Value::from(GARAGE.len() - 1)));
}

#[test]
fn a_key_never_replaces_or_joins_the_source() {
    let dir = scratch("key-safety");
    let repo = dir.join("repo");
    garage(&repo, |_| None);
    let before = tree(&dir);
    let source = repo.join("src/repairs/brake_1.py");
    let refuse = |key: &Path| {
        let (stdout, stderr, fine) = lexis(&["packet", repo.to_str().unwrap(), "--key", key.to_str().unwrap()]);
        assert!(!fine && stdout.is_empty(), "{}: {stderr}", key.display());
        assert!(!stderr.contains("brake") && !stderr.contains("key-safety"), "{stderr}");
    };
    refuse(&source);
    refuse(&repo.join("new-key.json"));
    if common::junction(&dir.join("elsewhere"), &repo.join("src")) {
        refuse(&dir.join("elsewhere/new-key.json"));
        refuse(&dir.join("elsewhere"));
        common::unlink(&dir.join("elsewhere"));
    }
    if common::link(&dir.join("link.json"), &source) {
        refuse(&dir.join("link.json"));
        std::fs::remove_file(dir.join("link.json")).unwrap();
    }
    if common::link(&dir.join("dangling.json"), &repo.join("made.json")) {
        refuse(&dir.join("dangling.json"));
        std::fs::remove_file(dir.join("dangling.json")).unwrap();
    }
    assert_eq!(tree(&dir), before, "nothing was written");
    let key = dir.join("key.json");
    ok(&["packet", repo.to_str().unwrap(), "--key", key.to_str().unwrap()]);
    refuse(&key);
}

#[test]
fn a_dictionary_outside_the_directory_is_not_read() {
    let dir = scratch("outside-dictionary");
    let repo = dir.join("repo");
    garage(&repo, |_| None);
    let outside = dir.join("outside.dict");
    // Would hide every word of one context.
    std::fs::write(&outside, format!("[stop]\n{}\n", GARAGE[0].1.join(" "))).unwrap();
    let plain = ok(&["check", repo.to_str().unwrap(), "--json"]);
    if common::link(&repo.join(".lexis.dict"), &outside) {
        assert_eq!(ok(&["check", repo.to_str().unwrap(), "--json"]), plain);
        std::fs::remove_file(repo.join(".lexis.dict")).unwrap();
    }
    std::fs::copy(&outside, repo.join(".lexis.dict")).unwrap();
    assert_ne!(ok(&["check", repo.to_str().unwrap(), "--json"]), plain, "its own dictionary does count");
}

#[test]
fn a_confined_source_reads_nothing_through_links() {
    use lexis::adapters::sources::{admission::SourcePolicy, filesystem::FsSource};
    use lexis::ports::SourceRepository;
    let dir = scratch("confined");
    let repo = dir.join("repo");
    garage(&repo, |_| None);
    std::fs::create_dir_all(dir.join("outside")).unwrap();
    std::fs::write(dir.join("outside/secret.py"), "def secret(): pass\n").unwrap();
    // Neither do ignore files above the directory have a say in it.
    std::fs::write(dir.join(".gitignore"), "*.py\n").unwrap();
    std::fs::write(repo.join(".gitignore"), "ignored.py\n").unwrap();
    std::fs::write(repo.join("ignored.py"), "x = 1\n").unwrap();
    let source = FsSource::confined(&repo, SourcePolicy { include_tests: false }, 512 * 1024);
    let listed = source.list().unwrap();
    assert_eq!(listed.len(), 7 * GARAGE.len());
    assert!(source.read("../outside/secret.py").is_none() && source.read(&listed[0]).is_some());
    if common::junction(&repo.join("linked"), &dir.join("outside")) {
        assert_eq!(source.list().unwrap(), listed);
        assert!(source.read("linked/secret.py").is_none(), "read by name through a link");
        common::unlink(&repo.join("linked"));
    }
    std::fs::write(repo.join("large.py"), "x".repeat(600 * 1024)).unwrap();
    assert!(source.read("large.py").is_none(), "also when read by name");
}

#[test]
fn the_page_has_the_whole_case_and_loads_nothing() {
    let dir = scratch("page");
    garage(&dir.join("repo"), |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    let (repo, page) = (dir.join("repo"), dir.join("page.html"));
    let before = tree(&dir);
    ok(&["check", repo.to_str().unwrap()]);
    assert_eq!(tree(&dir), before, "no page unless asked for");
    ok(&["check", repo.to_str().unwrap(), "--html", page.to_str().unwrap()]);
    let html = std::fs::read_to_string(&page).unwrap();
    let e = json(&["check", repo.to_str().unwrap(), "--json"]);
    let shown = html.replace("<code>", "`").replace("</code>", "`").replace("&#39;", "'").replace("&quot;", "\"");
    let c = &e["checks"][0];
    let mut texts: Vec<&Value> = vec![&c["claim"], &c["action"], &c["disconfirm"], &c["id"]];
    for part in ["counterevidence", "alternatives"] {
        texts.extend(list(c, part));
    }
    texts.extend(list(c, "evidence").iter().map(|x| &x["text"]));
    texts.extend(list(c, "evidence").iter().filter_map(|x| x.get("at")));
    texts.extend(list(&e, "limits"));
    texts.extend(list(&e, "contexts").iter().flat_map(|k| list(k, "files")).map(|f| &f["path"]));
    for t in texts {
        assert!(shown.contains(t.as_str().unwrap()), "missing: {t}");
    }
    let id = c["id"].as_str().unwrap();
    assert!(html.contains(&format!("id=\"{id}\"")) && html.contains(&format!("href=\"#{id}\"")), "contexts lead to their checks");
    for active in ["<script", "http://", "https://", "src=", "url(", "@import", "onload", "<iframe", "<link", "<form"] {
        assert!(!html.contains(active), "{active}");
    }
    // Never over anything.
    let (_, stderr, fine) = lexis(&["check", repo.to_str().unwrap(), "--html", page.to_str().unwrap()]);
    assert!(!fine && stderr.contains("already exists"), "{stderr}");
    let source = repo.join("src/repairs/gearbox_0.py");
    let text = std::fs::read(&source).unwrap();
    assert!(!lexis(&["check", repo.to_str().unwrap(), "--html", source.to_str().unwrap()]).2);
    assert_eq!(std::fs::read(&source).unwrap(), text);
}

#[test]
fn hostile_names_are_shown_not_obeyed() {
    use lexis::adapters::presentation::evidence::{html, text, Evidence};
    let dir = scratch("hostile");
    garage(&dir, |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    let evil = "</code><script>alert(1)</script>\"'><img src=x onerror=alert(1)>`&\u{1b}[31m\u{202e}";
    // In every text of the document.
    fn poison(v: &mut Value, evil: &str) {
        match v {
            Value::String(s) if s != "candidates" && s != "review" && s != "business" => *s = format!("{s}{evil}"),
            Value::Array(a) => a.iter_mut().for_each(|x| poison(x, evil)),
            Value::Object(o) => o.values_mut().for_each(|x| poison(x, evil)),
            _ => {}
        }
    }
    let mut v = json(&["check", dir.to_str().unwrap(), "--json"]);
    v["reading"]["languages"] = serde_json::json!({ evil: 3 });
    poison(&mut v, evil);
    v["verdict"]["leads"] = serde_json::json!([{ "name": evil, "files": 3, "examples": [evil] }]);
    v["verdict"]["too_common"] = serde_json::json!([evil]);
    v["ungrouped"] = serde_json::json!([evil]);
    let e: Evidence = serde_json::from_value(v).unwrap();
    let page = html::page(&e, evil);
    assert!(page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
    for bad in ["<script", "<img", "\u{1b}", "\u{202e}", "\"'>"] {
        assert!(!page.contains(bad), "{bad:?}");
    }
    // Only tags that lexis writes, each opened as often as closed.
    for t in ["details", "table", "ul", "li", "code", "p", "tr", "td", "a", "b", "h3"] {
        let opened = page.matches(&format!("<{t}>")).count() + page.matches(&format!("<{t} ")).count();
        assert_eq!(opened, page.matches(&format!("</{t}>")).count(), "<{t}>");
    }
    let report = text::report(&e, evil);
    assert!(!report.contains('\u{1b}') && !report.contains('\u{202e}') && report.contains("\\u{1b}"));
}

/// One check and one context in which every text and list is as bad as it gets.
fn overgrown(text: &str, items: usize) -> lexis::adapters::presentation::evidence::Evidence {
    let dir = scratch("overgrown");
    garage(&dir, |name| (name == "repairs/brake_1.py").then(|| "parking/brake_1.py".into()));
    let mut e = json(&["check", dir.to_str().unwrap(), "--json"]);
    fn grow(v: &mut Value, text: &str, items: usize, inside: bool) {
        match v {
            Value::String(s) => *s = text.into(),
            Value::Array(list) => {
                list.iter_mut().for_each(|x| grow(x, text, items, true));
                if let Some(first) = list.first().cloned().filter(|_| inside) {
                    *list = vec![first; items];
                }
            }
            Value::Object(o) => o.values_mut().for_each(|x| grow(x, text, items, inside)),
            _ => {}
        }
    }
    for part in ["checks", "contexts"] {
        let id = e[part][0]["id"].clone();
        grow(&mut e[part][0], text, items, true);
        e[part][0]["id"] = id;
        e[part] = Value::Array(vec![e[part][0].clone()]);
    }
    serde_json::from_value(e).unwrap()
}

#[test]
fn a_single_item_is_bounded_too() {
    use lexis::adapters::presentation::evidence::view::{self, BYTES};
    // One byte, four bytes, and characters that JSON writes as six.
    for (text, items) in [("x".repeat(5000), 500), ("\u{1f9ad}".repeat(5000), 500), ("\u{1}".repeat(5000), 500), ("\"\\".repeat(3000), 100)] {
        let e = overgrown(&text, items);
        let check = e.checks[0].id.clone();
        for limit in [1, 20, 100] {
            let page = view::Page::new(Some(limit), None);
            for (name, v) in [
                ("overview", view::overview(&e, page)),
                ("contexts", view::contexts(&e, page)),
                ("mismatches", view::mismatches(&e, page)),
                ("context", view::detail(&e, "C1", page).unwrap()),
                ("check", view::detail(&e, &check, page).unwrap()),
            ] {
                let size = v.to_string().len();
                assert!(size <= BYTES, "{name}, limit {limit}: {size} bytes");
                assert!(v["shortened"].as_u64().unwrap() > 0 && v.get("error").is_none(), "{name}: {}", v["error"]);
            }
        }
    }
}

#[test]
fn a_shortened_text_has_the_length_it_promises() {
    use lexis::adapters::presentation::evidence::view::{clipped, short};
    for c in ["x", "é", "\u{1f9ad}"] {
        assert_eq!(clipped(&c.repeat(400), 400), c.repeat(400));
        let cut = clipped(&c.repeat(401), 400);
        assert_eq!((cut.chars().count(), cut.ends_with('…')), (400, true));
        assert_eq!(short(&c.repeat(500)).chars().count(), 120);
    }
}

#[test]
fn an_mcp_line_carries_the_answer_twice_and_no_more() {
    use lexis::adapters::mcp::{serve, Toolbox};
    use lexis::adapters::presentation::evidence::view::{self, BYTES};
    struct One(Value);
    impl Toolbox for One {
        fn instructions(&self) -> &str {
            ""
        }
        fn list(&self) -> Value {
            serde_json::json!([])
        }
        fn call(&self, _: &str, _: &Value) -> Option<Result<Value, String>> {
            Some(Ok(self.0.clone()))
        }
    }
    // Quotes and backslashes are what grows most when JSON is quoted again.
    let answer = view::mismatches(&overgrown(&"\"\\".repeat(3000), 100), view::Page::new(Some(100), None));
    let mut line = vec![];
    serve(&b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/call\",\"params\":{\"name\":\"x\"}}\n"[..], &mut line, &One(answer.clone())).unwrap();
    let reply: Value = serde_json::from_slice(&line).unwrap();
    assert_eq!(reply["result"]["structuredContent"], answer);
    assert_eq!(reply["result"]["content"][0]["text"], answer.to_string());
    assert!(line.len() <= 3 * BYTES + 1000, "{} bytes", line.len());
}
