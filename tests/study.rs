//! The study's own instruments: the generator keeps its promises and the
//! frozen truth still matches it.

#[path = "../examples/study/generate.rs"]
#[allow(dead_code)]
mod generate;
#[path = "../examples/study/render.rs"]
mod render;
#[path = "../examples/study/arms.rs"]
#[allow(dead_code)]
mod arms;
#[path = "../examples/study/pilot.rs"]
#[allow(dead_code)]
mod pilot;
#[path = "../examples/study/responses.rs"]
#[allow(dead_code)]
mod responses;
#[path = "../examples/study/delta.rs"]
mod delta;
#[path = "../examples/study/freeze.rs"]
#[allow(dead_code)]
mod freeze;

mod common;

use common::{ok, scratch};
use generate::{cases, cosmetic, paths, repaired, scrambled, services, transplanted, Expect, Layout, Split, SPLITS};
use render::{render, Dress};
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn frozen_truth_matches_the_generator() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("eval/study/truth");
    SPLITS.into_iter().for_each(|s| freeze::check(&dir, s).unwrap());
}

#[test]
fn splits_share_no_family_and_no_context() {
    let families: Vec<_> = SPLITS.into_iter().flat_map(|s| s.families()).collect();
    assert_eq!(families.iter().collect::<BTreeSet<_>>().len(), families.len());
    // Services put together are several services, so look at their contexts.
    let of = |split| cases(split).into_iter().flat_map(|c| c.contexts).map(|t| t.name).collect::<BTreeSet<_>>();
    let [dev, held, recheck] = SPLITS.map(of);
    assert!(dev.is_disjoint(&held) && dev.is_disjoint(&recheck) && held.is_disjoint(&recheck));
    let written: usize = services().iter().filter(|s| s.split != Split::Recheck).map(|s| s.themes.len()).sum();
    assert_eq!(written, dev.len() + held.len());
}

#[test]
fn layouts_move_documents_without_changing_their_code() {
    for case in cases(Split::Dev) {
        let native = render(&case, Layout::Native, Dress::Tidy);
        let shuffled = render(&case, Layout::Shuffled, Dress::Tidy);
        let distinct: BTreeSet<&String> = shuffled.iter().map(|x| &x.0).collect();
        assert_eq!(distinct.len(), case.docs.len(), "{}: two documents in one place", case.id);
        let body = |t: &str| {
            let locates = |l: &&str| !(l.starts_with("import") || l.starts_with("from") || l.starts_with("use ") || l.starts_with("package"));
            t.lines().filter(locates).collect::<Vec<_>>().join("\n")
        };
        assert!(native.iter().zip(&shuffled).all(|(a, b)| body(&a.1) == body(&b.1)), "{}", case.id);
        assert!(native.iter().zip(&shuffled).any(|(a, b)| a.1 != b.1), "{}: imports follow the layout", case.id);
    }
}

#[test]
fn twins_say_the_same_things() {
    let twins = cases(Split::Held).into_iter().find(|c| c.family == "homonym-twins").unwrap();
    assert_eq!(twins.contexts[0].nouns, twins.contexts[1].nouns);
    assert_eq!(twins.contexts[0].verbs, twins.contexts[1].verbs);
    assert_eq!((twins.expect, twins.truth().iter().max()), (Expect::Abstain, Some(&1)));
}

#[test]
fn edits_do_what_they_say() {
    for case in &SPLITS.into_iter().flat_map(cases).collect::<Vec<_>>() {
        let before = render(case, Layout::Native, Dress::Tidy);
        assert_ne!(before, render(&cosmetic(case), Layout::Native, Dress::Loose));
        assert_eq!(scrambled(case).docs.len(), case.docs.len());
        assert_eq!(paths(&repaired(case), Layout::Native) != paths(case, Layout::Native) || render(&repaired(case), Layout::Native, Dress::Tidy) != before, !case.plants.is_empty());
        if let Some((changed, doc, context)) = transplanted(case) {
            assert!(changed.docs[doc].context == context && case.docs[doc].context != context);
        }
    }
}

fn pilot_home() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("eval/pilot")
}

/// Packets and keys as (name, packet, key).
fn pilot_files() -> Vec<(String, String, Value)> {
    let files = pilot::files();
    files.chunks(2).map(|f| (f[0].0.clone(), f[0].1.clone(), serde_json::from_str(&f[1].1).unwrap())).collect()
}

#[test]
fn pilot_packets_are_the_frozen_ones_and_give_nothing_away() {
    pilot::check(&pilot_home()).unwrap();
    for (name, packet, key) in pilot_files() {
        let case = key["case"].as_str().unwrap();
        assert!(!packet.contains(case) && !packet.contains('/') && !packet.contains(&key["purpose"].as_str().unwrap()[..12]), "{name}");
        assert!(!packet.to_lowercase().contains("lexis") && !packet.contains("synthetic"), "{name}");
        // Neighbours by number share a context about as often as any two units.
        let truth: Vec<i64> = key["units"].as_object().unwrap().values().map(|v| v.as_i64().unwrap()).collect();
        let n = truth.len();
        let next = truth.windows(2).filter(|w| w[0] == w[1]).count() as f64 / (n - 1) as f64;
        let any = (0..n).flat_map(|a| (a + 1..n).map(move |b| (a, b))).filter(|&(a, b)| truth[a] == truth[b]).count() as f64 / (n * (n - 1) / 2) as f64;
        assert!(next <= any + 0.25, "{name}: neighbours share a context in {next:.2}, any two in {any:.2}");
    }
}

#[test]
fn the_scorer_tells_good_answers_from_bad_ones() {
    let (_, packet, key) = pilot_files().remove(1);
    let units: Vec<lexis::core::packet::Unit> = packet
        .lines()
        .filter_map(|l| l.strip_prefix('U').and_then(|l| l.split_once(": ")))
        .map(|(id, words)| {
            let words = words.split(", ").map(|w| w.split_once(' ').map_or((w.to_string(), 1), |(w, n)| (w.to_string(), n.parse().unwrap())));
            lexis::core::packet::Unit { id: format!("U{id}"), words: words.collect(), file: 0 }
        })
        .collect();
    let contexts = key["contexts"].as_array().unwrap();
    let claims: Vec<Value> = contexts
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let own: Vec<&String> = key["units"].as_object().unwrap().iter().filter(|(_, v)| **v == json!(k)).map(|x| x.0).collect();
            let word = units.iter().find(|u| u.id == *own[0]).unwrap().words[0].0.clone();
            json!({ "name": c["words"][0], "does": c["does"], "units": own, "evidence": [word], "confidence": 1.0 })
        })
        .collect();
    let mut answer = json!({ "packet": key["packet"], "purpose": { "text": "Moves cargo.", "confidence": 1.0 }, "boundaries": "proposed", "boundaries_confidence": 1.0, "capabilities": claims });
    let good = pilot::judge(&answer, &key, &units);
    assert_eq!((&good["partition"]["ari"], &good["uncertainty"]["brier"], &good["boundaries"]["right"]), (&json!(1.0), &json!(0.0), &json!(true)));
    assert!(good["purpose"]["judge"].is_null(), "a person still has to look");

    answer["capabilities"][0]["evidence"] = json!(["zeppelin"]);
    answer["capabilities"][0]["units"].as_array_mut().unwrap().push(json!("U999"));
    answer["purpose"]["text"] = json!("Sells shoes.");
    let bad = pilot::judge(&answer, &key, &units);
    assert_eq!((&bad["unsupported_evidence"]["words"][0]["word"], &bad["faults"]["unknown_units"]), (&json!("zeppelin"), &json!(1)));
    assert!(bad["uncertainty"]["brier"].as_f64().unwrap() > 0.1);

    // Refusing to split is right where the words cannot show a boundary.
    let (_, _, alike) = pilot_files().remove(3);
    let refusal = json!({ "purpose": { "text": "cannot-tell", "confidence": 0.5 }, "boundaries": "cannot-tell", "capabilities": [] });
    let own: Vec<_> = alike["units"].as_object().unwrap().keys().map(|id| lexis::core::packet::Unit { id: id.clone(), words: vec![], file: 0 }).collect();
    assert_eq!(pilot::judge(&refusal, &alike, &own)["boundaries"]["right"], true);
}

#[test]
fn published_scores_are_what_the_scorer_says() {
    let files = responses::files(&pilot_home()).unwrap();
    assert_eq!(files.len(), 7, "six score sheets and the summary");
    for (name, text) in files {
        assert_eq!(std::fs::read_to_string(pilot_home().join(&name)).unwrap(), text, "{name}: run `study scores`");
    }
}

#[test]
fn only_an_exact_outer_fence_is_removed() {
    assert_eq!(responses::unfenced("```json\n{}\n```"), Some("{}"));
    for other in ["{}", "```json\n{}\n```\n", " ```json\n{}\n```", "```\n{}\n```", "Here:\n```json\n{}\n```", "```json\n{}\n```\n```json\n{}\n```"] {
        assert_eq!(responses::unfenced(other), None, "{other:?}");
    }
}

#[test]
fn the_quickstart_shows_what_really_comes_out() {
    let readme = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/words.md")).unwrap();
    let section = &readme[readme.find("## Checking an unfamiliar repository").unwrap()..];
    let shown: Vec<&str> = section.split("```text\n").skip(1).map(|b| &b[..b.find("```").unwrap()]).collect();
    let case = SPLITS.into_iter().flat_map(cases).find(|c| c.id == "messy-s-1").unwrap();
    let demo = scratch("quickstart").join("scan");
    for (path, text) in render(&case, Layout::Native, Dress::Tidy) {
        std::fs::create_dir_all(demo.join(&path).parent().unwrap()).unwrap();
        std::fs::write(demo.join(path), text).unwrap();
    }
    let at = demo.to_str().unwrap();
    let matches = |shown: &str, real: &str| {
        for line in shown.lines().map(str::trim_end).filter(|l| !l.is_empty()) {
            // `…` stands for the rest of a line.
            let line = line.split('…').next().unwrap();
            assert!(real.lines().any(|r| r.starts_with(line)), "docs/words.md shows {line:?}, but the output is\n{real}");
        }
    };
    matches(shown[0], &ok(&["check", at]));
    let before = demo.with_file_name("before.json");
    std::fs::write(&before, ok(&["check", at, "--json"])).unwrap();
    std::fs::rename(demo.join("src/timetable/mark_model.rs"), demo.join("src/grading/mark_model.rs")).unwrap();
    matches(shown[1], &ok(&["compare", before.to_str().unwrap(), at]));
}

#[test]
fn the_later_numbers_are_those_of_the_tables() {
    let home = Path::new(env!("CARGO_MANIFEST_DIR")).join("eval/study");
    let published = std::fs::read_to_string(home.join("POST-STUDY.md")).unwrap();
    assert!(published.ends_with(&delta::report(&home.join("results"), "post-ecad07a").unwrap()));
}
