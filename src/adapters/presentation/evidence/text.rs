//! Evidence as plain text for people: the answer first, then the contexts,
//! then what to look at, each with its doubts beside it.

use super::{Check, Context, Evidence};
use crate::adapters::presentation::visible::visible;
use std::fmt::Write;

/// Contexts and checks shown in full.
pub(super) const SHOWN: usize = 12;

/// `again` is the command that produced the document, for the recheck line.
pub fn report(e: &Evidence, again: &str) -> String {
    let mut o = String::new();
    let r = &e.reading;
    let languages: Vec<String> = r.languages.iter().map(|(l, n)| format!("{l} {n}")).collect();
    let _ = writeln!(o, "\nlexis check · {} · {} files, {} lines ({})", e.name, r.files, r.lines, languages.join(", "));
    let _ = writeln!(o, "read      {}", r.used);
    let _ = writeln!(o, "left out  {}", r.left_out);

    let title = match e.verdict.answer.as_str() {
        "candidates" => {
            let business = e.contexts.iter().filter(|k| k.kind == "business").count();
            let technical = e.contexts.len() - business;
            let technical = if technical > 0 { format!(", {technical} technical") } else { String::new() };
            format!("{business} candidate contexts{technical} (weakest confidence: {})", e.verdict.confidence)
        }
        "one-vocabulary" => "NO BOUNDARY PROPOSED: one shared vocabulary".into(),
        _ => "NO BOUNDARY PROPOSED: too few telling words".into(),
    };
    let _ = writeln!(o, "\n{title}\n  {}", e.verdict.reason);
    if let Some(s) = &e.verdict.support {
        let _ = writeln!(o, "  separation {:.2} (chance {:.2}) · closure {:.2} (chance {:.2}) · {:.0}% of files comparable", s.margin, s.margin_by_chance, s.closure, s.closure_by_chance, e.verdict.coverage * 100.0);
    }
    if !e.vocabulary.is_empty() {
        let _ = writeln!(o, "  business words: {}", e.vocabulary.join(", "));
    }

    if !e.verdict.too_common.is_empty() {
        let _ = writeln!(o, "  in most files, so not compared: {} (a context with most of the files is hard to see)", e.verdict.too_common.join(", "));
    }

    if !e.verdict.leads.is_empty() {
        let _ = writeln!(o, "\nLEADS, not better than chance: where to start reading if you know there are several contexts");
        for l in &e.verdict.leads {
            let _ = writeln!(o, "  {}   {} files, e.g. {}", l.name, l.files, l.examples.join(", "));
        }
    }

    if !e.contexts.is_empty() {
        let _ = writeln!(o, "\nCONTEXTS");
        e.contexts.iter().take(SHOWN).for_each(|k| context(&mut o, k));
        if e.contexts.len() > SHOWN {
            let _ = writeln!(o, "  … {} more: {again} --view contexts --json", e.contexts.len() - SHOWN);
        }
        if !e.ungrouped.is_empty() {
            let _ = writeln!(o, "  {} files are in no context", e.ungrouped.len());
        }
        let agreement = e.layout.agreement.map_or(String::new(), |a| format!(" (agreement {a:.2})"));
        let _ = writeln!(o, "\nLAYOUT{agreement}\n  {}", e.layout.reading);

        let (review, notes): (Vec<&Check>, Vec<&Check>) = e.checks.iter().partition(|c| c.level == "review");
        let _ = writeln!(o, "\nTO REVIEW ({})", review.len());
        if review.is_empty() {
            let _ = writeln!(o, "  nothing: looked for misplaced files, split contexts, mixed directories and mixed concerns");
        }
        review.iter().take(SHOWN).for_each(|c| check(&mut o, c));
        if review.len() > SHOWN {
            let _ = writeln!(o, "  … {} more: {again} --view mismatches --json", review.len() - SHOWN);
        }
        if !notes.is_empty() {
            let _ = writeln!(o, "\nNOTES ({}), probably fine", notes.len());
            for c in notes.iter().take(SHOWN) {
                let _ = writeln!(o, "  {}\n    {}\n    but {}", c.subject.join(", "), c.claim, c.counterevidence.first().map_or("", |x| x));
            }
        }
    }
    let _ = writeln!(o, "\nLIMITS");
    e.limits.iter().for_each(|l| {
        let _ = writeln!(o, "  - {l}");
    });
    let _ = writeln!(o, "\nNEXT\n  drill down   {again} --detail ID\n  recheck      {again} --json > before.json, change something, then: lexis compare before.json PATH");
    visible(&o)
}

fn context(o: &mut String, k: &Context) {
    let technical = if k.kind == "technical" { ", technical" } else { "" };
    let _ = writeln!(o, "  {:<4}{}   [{}{technical}, {} files]", k.id, k.name, k.confidence, k.files.len());
    let duties: Vec<String> = k.responsibilities.iter().take(4).map(|r| if r.functions > 1 { format!("{} ×{}", r.duty, r.functions) } else { r.duty.clone() }).collect();
    if !duties.is_empty() {
        let _ = writeln!(o, "      does     {}   (by function names, e.g. {})", duties.join(", "), k.responsibilities[0].example);
    }
    let words: Vec<String> = k.words.iter().take(5).map(|w| format!("{} {}/{}", w.word, w.here, w.elsewhere)).collect();
    let _ = writeln!(o, "      words    {}   (files here/elsewhere)", words.join(", "));
    let mut places: Vec<String> = k.directories.iter().take(4).map(|d| format!("{} {}/{}", d.directory, d.files, d.of)).collect();
    if k.directories.len() > 4 {
        places.push(format!("{} more", k.directories.len() - 4));
    }
    let _ = writeln!(o, "      lives in {}", places.join(", "));
    k.counterevidence.iter().take(3).for_each(|c| {
        let _ = writeln!(o, "      but      {c}");
    });
}

fn check(o: &mut String, c: &Check) {
    let _ = writeln!(o, "  {:>3}  {} [{}]  {}", c.priority, c.kind, c.confidence, c.subject.join(", "));
    let _ = writeln!(o, "       {}", c.claim);
    for e in &c.evidence {
        let _ = writeln!(o, "       + {}{}", e.text, e.at.as_ref().map_or(String::new(), |a| format!(" {a}")));
    }
    c.counterevidence.iter().for_each(|x| {
        let _ = writeln!(o, "       - {x}");
    });
    c.alternatives.iter().for_each(|x| {
        let _ = writeln!(o, "       ? {x}");
    });
    let _ = writeln!(o, "       do     {}\n       unless {}\n       id     {}", c.action, c.disconfirm, c.id);
}
