//! Scores of the answers in `eval/pilot/responses`. The primary score takes an
//! answer as it came. The sensitivity score was thought of after seeing the
//! answers: it removes one outer Markdown fence and changes nothing else.

use crate::pilot::evaluate;
use anyhow::{Context, Result};
use serde_json::Value;
use std::fmt::Write;
use std::path::Path;

/// The text inside a fence that starts with the first byte and ends with the
/// last. `None` for anything else: nothing is searched for or repaired.
pub fn unfenced(answer: &str) -> Option<&str> {
    answer.strip_prefix("```json\n")?.strip_suffix("\n```").filter(|inner| !inner.contains("```"))
}

/// (name under `eval/pilot`, content): every score sheet and `SCORES.md`.
pub fn files(home: &Path) -> Result<Vec<(String, String)>> {
    let mut answers: Vec<(String, String)> = vec![];
    for entry in std::fs::read_dir(home.join("responses")).context("no responses")? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        // `P1.<subject>.md`; the directory's own notes are not answers.
        if let Some(stem) = name.strip_suffix(".md").filter(|s| s.contains('.')) {
            answers.push((stem.to_string(), std::fs::read_to_string(home.join("responses").join(&name))?));
        }
    }
    answers.sort();
    let mut out = vec![];
    let mut strict = String::new();
    let mut sheets: Vec<Value> = vec![];
    let mut valid = 0;
    for (stem, text) in &answers {
        let primary = evaluate(text);
        valid += usize::from(primary.is_ok());
        let _ = writeln!(strict, "| {stem} | {} |", primary.err().map_or("scored".into(), |e| format!("missing: {e}")));
        if let Some(Ok(sheet)) = unfenced(text).map(evaluate) {
            out.push((format!("scores/{stem}.unfenced.json"), format!("{sheet:#}\n")));
            sheets.push(sheet);
        }
    }
    let mut text = HEAD.replace("{strict}", &strict).replace("{valid}", &format!("{valid} of {}", answers.len()));
    table(&mut text, &sheets);
    text.push_str(TAIL);
    out.push(("SCORES.md".into(), text));
    Ok(out)
}

pub fn write(home: &Path) -> Result<()> {
    crate::pilot::check(home)?;
    for (name, text) in files(home)? {
        let path = home.join(name);
        std::fs::create_dir_all(path.parent().expect("inside home"))?;
        std::fs::write(path, text)?;
    }
    Ok(())
}

fn table(out: &mut String, sheets: &[Value]) {
    let shown = |v: &Value| if v.is_null() { "–".into() } else { v.to_string().trim_matches('"').to_string() };
    let _ = writeln!(out, "| packet | boundaries: right answer / given | ARI | false splits / merges | coverage | contexts named with one of their words | purpose: program's verdict | cited words not in their units | Brier (statements) |");
    let _ = writeln!(out, "|---|---|---|---|---|---|---|---|---|");
    let (mut cited, mut unsupported, mut statements, mut squares) = (0, 0, 0, 0.0);
    for s in sheets {
        let (p, b, u) = (&s["partition"], &s["boundaries"], &s["uncertainty"]);
        let named = s["capabilities"].as_array().map_or("–".into(), |c| format!("{}/{}", c.iter().filter(|c| c["names_its_words"] == true).count(), c.len()));
        let (n, wrong) = (s["unsupported_evidence"]["cited"].as_u64().unwrap_or(0), s["unsupported_evidence"]["words"].as_array().map_or(0, Vec::len));
        let count = u["statements"].as_u64().unwrap_or(0);
        (cited, unsupported, statements) = (cited + n, unsupported + wrong, statements + count);
        squares += u["brier"].as_f64().unwrap_or(0.0) * count as f64;
        let _ = writeln!(
            out,
            "| {} | {} / {} | {} | {} / {} | {} | {named} | {} | {wrong} of {n} | {} ({count}) |",
            shown(&s["packet"]), shown(&b["right_answer"]), if b["proposed"] == true { "proposed" } else { "cannot-tell" },
            shown(&p["ari"]), shown(&p["false_splits"]), shown(&p["false_merges"]), shown(&p["coverage"]), shown(&s["purpose"]["accepted_word"]), shown(&u["brier"])
        );
    }
    let _ = writeln!(out, "| **all** | | | | | | | {unsupported} of {cited} | {:.3} ({statements}) |", squares / statements.max(1) as f64);
}

const HEAD: &str = "# Scores of the blind pilot

Written by `cargo run --release --example study -- scores`; do not edit.

Packets, keys and questions are the ones frozen in commit 165ea57. Six fresh
sessions of Claude Opus 5.6 (high effort) got one packet each. Whoever ran them
reports that every session's event stream was complete and shows no tool, command
or file activity. That is a check of events, not proof of isolation at the provider.

## Primary: the answer as it came

The question asked for \"this JSON and nothing else\". Every subject wrapped the JSON
in a Markdown fence. By the protocol such an answer is missing.

**{valid} answers are valid.**

| answer | primary score |
|---|---|
{strict}
## Sensitivity, decided after seeing the answers

The same scorer after removing exactly one outer fence (first line and last line)
and nothing else. This is **not** the preregistered score.

";

const TAIL: &str = "
Brier: 0 is perfect, 0.25 is always saying 0.5. The total is pooled over statements
from the rounded rows; computed from the unrounded confidences it is 0.01338.
Score sheets: `scores/`.

## Judgements by a person: pending

Whether each purpose and each capability is *right* (2, 1 or 0, see README) has not
been judged. The fields are `\"judge\": null` in the score sheets. Nobody has filled
them in, and no program did so in a person's place.

## What this does and does not show

- By the rule fixed beforehand the pilot produced **no valid answer**. What follows
  rests on a repair chosen afterwards, however small.
- The three partitions are perfect, and so is lexis's own partition of the same
  packets (`BASELINE.md`). The packets are too easy to tell the two apart.
- The purpose and naming columns are substring matches: they would accept a wrong
  sentence that contains the right word. For P5 the right purpose is \"cannot-tell\".
- \"0 unsupported\" means that each cited word occurs in the cited units. It does not
  mean that what a subject says the system *does* is true: that prices are matched
  against competitors', for example, is a guess from the words `match` and
  `competitor`, and nothing checked it.
- Six answers, one model, one generator, English textbook vocabulary, and stated
  confidences on 25 decisions of which all were right: too little to judge calibration.
- Nothing here says anything about real repositories.
";
