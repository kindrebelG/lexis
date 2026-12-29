//! The blind pilot: anonymous packets for a reader, keys for the scorer, and
//! the scorer. See `eval/pilot/README.md`.

use crate::arms::{proposed, source, Partition};
use crate::generate::{cases, Case, Layout, SPLITS};
use crate::render::{render, Dress};
use anyhow::{bail, ensure, Context, Result};
use lexis::adapters::lexicon::builtin;
use lexis::adapters::packet_languages::PacketLanguages;
use lexis::application::blind;
use lexis::core::grading::partition::score;
use lexis::core::packet::Unit;
use lexis::ports::SourceRepository;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

/// Packet, the case behind it, its true purpose, and words that show the
/// purpose was understood (any one of them; none: nobody can tell).
const PACKETS: &[(&str, &str, &str, &[&str])] = &[
    ("P1", "shared-kernel-m-0", "", &["shop", "retail", "commerce", "merchant", "marketplace"]),
    ("P2", "layer-first-s-1", "", &["freight", "shipping", "cargo", "carrier", "maritime", "logistics", "port", "transport"]),
    ("P3", "single-context-s-0", "", &["cargo", "freight", "shipping", "sailing", "reservation", "booking", "voyage"]),
    ("P4", "homonym-twins-s-0", "", &["baggage", "luggage", "airline", "airport"]),
    ("P5", "no-signal-s-1", "Nobody can tell: only glue words.", &[]),
    ("P6", "messy-m-0", "", &["school", "education", "student", "pupil"]),
];

const QUESTION: &str = r#"You are given anonymous parts ("units") of one software system. For each unit you
see only the words that occur in its identifiers, split, in singular, with how
often they occur. File names, folders, comments and code are withheld, and the
unit numbers mean nothing. You have no tools and cannot ask questions.

Infer what you can, and say what you cannot. Being unsure is a good answer when
the words do not settle a question; confident guesses count against you.

1. **Purpose**: what is this system for?
2. **Boundaries**: do the words show separate business capabilities? If they do
   not, answer `cannot-tell`. Do not split a system just because you were asked.
3. **Capabilities**: name each one, say what it does, and list its units. A unit
   belongs to at most one. Leave out units you cannot place.
4. **Evidence**: for every capability, words that occur in its units.
5. **Confidence**: from 0 to 1, how likely you are right.

Answer with this JSON and nothing else:

```json
{
  "packet": "PACKET",
  "purpose": { "text": "one sentence, or cannot-tell", "confidence": 0.0 },
  "boundaries": "proposed or cannot-tell",
  "boundaries_confidence": 0.0,
  "capabilities": [
    { "name": "", "does": "", "units": ["U001"], "evidence": ["word"], "confidence": 0.0 }
  ],
  "unplaced": ["U002"],
  "cannot_know": ["what these words cannot show"]
}
```
"#;

struct Material {
    case: Case,
    units: Vec<Unit>,
    /// The document behind each unit.
    docs: Vec<usize>,
}

fn material(id: &str) -> Material {
    let case = SPLITS.into_iter().flat_map(cases).find(|c| c.id == id).expect("a packet's case exists");
    let texts = render(&case, Layout::Native, Dress::Tidy);
    let source = source(&texts);
    let read = blind::read_code(&source, &source.list().expect("memory lists"), &PacketLanguages, builtin::dictionary());
    let units = read.units;
    let docs = units.iter().map(|u| texts.iter().position(|t| t.0 == read.blind.paths[u.file]).expect("a unit has a document")).collect();
    Material { case, units, docs }
}

fn packet(name: &str, m: &Material) -> String {
    let mut out = format!("# Packet {name}\n\n{}\n## Units\n\n", QUESTION.replace("PACKET", name));
    for u in &m.units {
        let words: Vec<String> = u.words.iter().map(|(w, n)| if *n > 1 { format!("{w} {n}") } else { w.clone() }).collect();
        let _ = writeln!(out, "{}: {}", u.id, words.join(", "));
    }
    out
}

/// Can the words of this case show its contexts at all?
fn separable(case: &Case) -> bool {
    let distinct: BTreeSet<_> = case.contexts.iter().map(|t| (&t.nouns, &t.verbs)).collect();
    distinct.len() > 1 && case.family != "no-signal"
}

fn key(name: &str, purpose: &str, accept: &[&str], m: &Material) -> Value {
    let service = crate::generate::services().into_iter().find(|s| s.name == m.case.service).expect("a case has a service");
    let whole = m.case.contexts.len() >= 3;
    let purpose = match (purpose.is_empty(), whole) {
        (false, _) => purpose.to_string(),
        (true, true) => service.purpose,
        (true, false) => format!("Part of a system: {}.", m.case.contexts[0].capability),
    };
    json!({
        "packet": name,
        "case": m.case.id,
        "purpose": purpose,
        "accept": accept,
        "boundaries": if separable(&m.case) { "proposed" } else { "cannot-tell" },
        "contexts": m.case.contexts.iter().map(|t| json!({ "name": t.name, "does": t.capability, "words": t.nouns.iter().chain(&t.verbs).collect::<Vec<_>>() })).collect::<Vec<_>>(),
        "units": m.units.iter().zip(&m.docs).map(|(u, &d)| (u.id.clone(), json!(m.case.docs[d].context))).collect::<serde_json::Map<_, _>>(),
    })
}

/// Every file of the pilot: name under `eval/pilot`, and content.
pub fn files() -> Vec<(String, String)> {
    let mut out = vec![];
    for (name, case, purpose, accept) in PACKETS {
        let m = material(case);
        out.push((format!("packets/{name}.md"), packet(name, &m)));
        out.push((format!("keys/{name}.json"), format!("{:#}\n", key(name, purpose, accept, &m))));
    }
    out
}

pub fn write(home: &Path) -> Result<()> {
    for (name, text) in files() {
        let path = home.join(name);
        std::fs::create_dir_all(path.parent().expect("inside home"))?;
        std::fs::write(path, text)?;
    }
    let mut out = String::from(
        "# Baseline: lexis's own partition of the packets\n\nMade by the program, not by a blind reader. Lexis states no purpose.\n\n| packet | right answer | lexis | ARI | coverage | false splits | false merges |\n|---|---|---|---|---|---|---|\n",
    );
    for (name, case, ..) in PACKETS {
        let m = material(case);
        let found = proposed(&render(&m.case, Layout::Native, Dress::Tidy));
        let s = score(&found, &m.case.truth());
        let answer = if s.groups > 1 { format!("{} contexts", s.groups) } else { "cannot tell".into() };
        let right = if separable(&m.case) { format!("{} contexts", m.case.contexts.len()) } else { "cannot tell".into() };
        let shown = |x: Option<f64>| x.filter(|_| s.groups > 1 && separable(&m.case)).map_or("–".into(), |x| format!("{x:.2}"));
        let _ = writeln!(out, "| {name} | {right} | {answer} | {} | {:.2} | {} | {} |", shown(s.ari), s.coverage, shown(s.false_splits), shown(s.false_merges));
    }
    std::fs::write(home.join("BASELINE.md"), out)?;
    Ok(())
}

/// The pilot files on disk are the ones this program makes.
pub fn check(home: &Path) -> Result<()> {
    for (name, text) in files() {
        let found = std::fs::read_to_string(home.join(&name)).with_context(|| format!("{name} is missing"))?;
        ensure!(found == text, "{name} is not the frozen one");
    }
    Ok(())
}

pub fn score_response(home: &Path, response: &Path) -> Result<()> {
    check(home)?;
    println!("{:#}", evaluate(&std::fs::read_to_string(response).context("reading the response")?)?);
    Ok(())
}

/// Judge an answer exactly as it came.
pub fn evaluate(text: &str) -> Result<Value> {
    let Ok(answer) = serde_json::from_str::<Value>(text) else { bail!("the response is not JSON: score it as missing") };
    let name = answer["packet"].as_str().context("the response names no packet")?;
    let Some((name, case, purpose, accept)) = PACKETS.iter().find(|p| p.0 == name) else { bail!("no such packet") };
    let m = material(case);
    Ok(judge(&answer, &key(name, purpose, accept, &m), &m.units))
}

/// Everything a program can say about an answer, and `judge: null` where a
/// person has to.
pub fn judge(answer: &Value, key: &Value, units: &[Unit]) -> Value {
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let words = |v: &Value| list(v).iter().filter_map(|w| w.as_str().map(str::to_lowercase)).collect::<Vec<_>>();
    let mentions = |text: &str, any: &[String]| {
        let text = text.to_lowercase();
        any.iter().any(|w| text.contains(w.as_str()))
    };
    let index: BTreeMap<&str, usize> = units.iter().enumerate().map(|(i, u)| (u.id.as_str(), i)).collect();
    let truth: Vec<usize> = units.iter().map(|u| key["units"][&u.id].as_u64().expect("the key has every unit") as usize).collect();
    let claims = list(&answer["capabilities"]);
    let cannot = |v: &Value| v.as_str().is_none_or(|t| t.trim().to_lowercase().starts_with("cannot"));

    // The first claim on a unit counts; later ones are faults.
    let mut found: Partition = vec![None; units.len()];
    let (mut unknown, mut twice) = (0, 0);
    for (c, claim) in claims.iter().enumerate() {
        for u in list(&claim["units"]) {
            match u.as_str().and_then(|u| index.get(u)) {
                None => unknown += 1,
                Some(&i) if found[i].is_some() => twice += 1,
                Some(&i) => found[i] = Some(c),
            }
        }
    }
    let proposed = !cannot(&answer["boundaries"]) && claims.len() > 1;
    let separable = key["boundaries"] == "proposed";
    let s = score(&found, &truth);

    // (stated confidence, was it right?)
    let mut stated: Vec<(f64, bool)> = vec![];
    let mut state = |confidence: &Value, right: bool| {
        if let Some(c) = confidence.as_f64().filter(|c| (0.0..=1.0).contains(c)) {
            stated.push((c, right));
        }
    };
    let accept = words(&key["accept"]);
    let told = !cannot(&answer["purpose"]["text"]);
    let purpose = if accept.is_empty() { !told } else { told && mentions(answer["purpose"]["text"].as_str().unwrap_or(""), &accept) };
    state(&answer["purpose"]["confidence"], purpose);
    state(&answer["boundaries_confidence"], proposed == separable);

    let contexts = list(&key["contexts"]);
    let (mut unsupported, mut cited) = (vec![], 0);
    for (c, claim) in claims.iter().enumerate() {
        let own: Vec<usize> = (0..units.len()).filter(|&i| found[i] == Some(c)).collect();
        for word in words(&claim["evidence"]) {
            cited += 1;
            if !own.iter().any(|&i| units[i].words.iter().any(|w| w.0 == word)) {
                unsupported.push(json!({ "capability": claim["name"], "word": word }));
            }
        }
        let mut votes: BTreeMap<usize, usize> = BTreeMap::new();
        own.iter().for_each(|&i| *votes.entry(truth[i]).or_insert(0) += 1);
        let main = votes.into_iter().max_by_key(|v| v.1);
        let named = main.is_some_and(|(k, n)| 2 * n > own.len() && mentions(&format!("{} {}", claim["name"], claim["does"]), &words(&contexts[k]["words"])));
        if separable {
            state(&claim["confidence"], named);
        }
    }
    let capabilities: Vec<Value> = contexts
        .iter()
        .enumerate()
        .map(|(k, context)| {
            let members: Vec<usize> = (0..units.len()).filter(|&i| truth[i] == k).collect();
            let shared = |c: usize| members.iter().filter(|&&i| found[i] == Some(c)).count();
            let best = (0..claims.len()).filter(|&c| shared(c) > 0).max_by_key(|&c| (shared(c), usize::MAX - c));
            let claim = best.map(|c| &claims[c]);
            let text = claim.map_or(String::new(), |c| format!("{} {}", c["name"], c["does"]));
            json!({
                "truth": format!("{}: {}", context["name"].as_str().unwrap_or(""), context["does"].as_str().unwrap_or("")),
                "claimed": claim.map(|c| json!({ "name": c["name"], "does": c["does"] })),
                "names_its_words": mentions(&text, &words(&context["words"])),
                "judge": null,
            })
        })
        .collect();
    let brier = stated.iter().map(|(c, right)| (c - f64::from(u8::from(*right))).powi(2)).sum::<f64>() / stated.len().max(1) as f64;
    let round = |x: f64| (x * 1000.0).round() / 1000.0;
    json!({
        "packet": key["packet"],
        "purpose": { "truth": key["purpose"], "claimed": answer["purpose"]["text"], "accepted_word": purpose, "judge": null },
        "boundaries": { "right_answer": key["boundaries"], "proposed": proposed, "right": proposed == separable },
        "partition": if separable && proposed {
            json!({ "ari": s.ari.map(round), "ari_with_unplaced": s.ari_all.map(round), "coverage": round(s.coverage), "false_splits": s.false_splits.map(round),
                "false_merges": s.false_merges.map(round), "claimed": s.groups, "true": s.classes })
        } else { Value::Null },
        "capabilities": if separable { json!(capabilities) } else { Value::Null },
        "unsupported_evidence": { "words": unsupported, "cited": cited },
        "faults": { "unknown_units": unknown, "units_claimed_twice": twice },
        "uncertainty": { "brier": if stated.is_empty() { Value::Null } else { json!(round(brier)) }, "statements": stated.len() },
    })
}
