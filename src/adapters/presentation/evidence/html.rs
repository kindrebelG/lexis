//! The evidence as one HTML page to read offline: no scripts, nothing loaded
//! from anywhere, folding done by the browser. Everything that comes from the
//! scanned source is escaped, and characters that could hide or reorder text
//! are shown as their code.

use crate::adapters::presentation::visible::visible;
use super::{Check, Context, Evidence, Finding};
use std::fmt::Write;

const STYLE: &str = "\
:root{color-scheme:light dark;--line:#8884;--soft:#8882;--accent:#2563eb}\
body{font:15px/1.5 system-ui,sans-serif;max-width:62rem;margin:2rem auto;padding:0 1rem}\
h1{font-size:1.4rem}h2{font-size:1.15rem;margin-top:2.2rem;border-bottom:1px solid var(--line)}\
h3{font-size:1rem;margin:.8rem 0 .2rem}code{background:var(--soft);padding:0 .25em;border-radius:3px;overflow-wrap:anywhere}\
details{border:1px solid var(--line);border-radius:6px;margin:.6rem 0;padding:.5rem .8rem}\
details details{border-style:dashed}summary{cursor:pointer}summary b{overflow-wrap:anywhere}\
table{border-collapse:collapse;width:100%}td,th{text-align:left;vertical-align:top;padding:.25rem .5rem;border-bottom:1px solid var(--line);overflow-wrap:anywhere}\
.tag{border:1px solid var(--line);border-radius:9px;padding:0 .5em;font-size:.85em;white-space:nowrap}\
.answer{font-size:1.15rem;border-left:4px solid var(--accent);padding:.2rem .8rem}\
.unless{border-left:4px solid var(--accent);padding:.2rem .8rem}a{color:var(--accent)}ul{margin:.2rem 0;padding-left:1.2rem}";

/// `again` is the command that produced the document.
pub fn page(e: &Evidence, again: &str) -> String {
    let mut o = String::new();
    let _ = write!(
        o,
        "<!doctype html>\n<html lang=\"en\">\n<head>\n<meta charset=\"utf-8\">\n\
         <meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; style-src 'unsafe-inline'\">\n\
         <meta name=\"viewport\" content=\"width=device-width\">\n<title>lexis check · {0}</title>\n<style>{STYLE}</style>\n</head>\n<body>\n\
         <h1>lexis check · {0}</h1>\n",
        text(&e.name)
    );
    verdict(&mut o, e);
    checks(&mut o, e);
    contexts(&mut o, e);
    let _ = writeln!(o, "<h2>What was read</h2>\n<table>");
    let r = &e.reading;
    let languages: Vec<String> = r.languages.iter().map(|(l, n)| format!("{l} {n}")).collect();
    for (name, value) in [
        ("files", format!("{} read, {} skipped, {} in a context", r.files, r.skipped, r.grouped)),
        ("lines", r.lines.to_string()),
        ("languages", languages.join(", ")),
        ("used", r.used.clone()),
        ("left out", r.left_out.clone()),
        ("own dictionary", if r.dictionary { "read (.lexis.dict)" } else { "none" }.into()),
        ("made by", format!("lexis {}, {}, reading rules {}", e.version, e.schema, r.rules)),
    ] {
        let _ = writeln!(o, "<tr><th>{name}</th><td>{}</td></tr>", text(&value));
    }
    let _ = writeln!(o, "</table>\n<h2>Limits</h2>\n{}", list(e.limits.iter().map(|l| text(l))));
    let _ = writeln!(
        o,
        "<h2>Ask again</h2>\n<p>Keep a snapshot, change something, compare:</p>\n<pre>{0} --json &gt; before.json\nlexis compare before.json PATH</pre>\n</body>\n</html>",
        text(again)
    );
    o
}

/// Text from anywhere, safe between tags and inside quoted attributes.
fn text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in visible(s).chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
    out
}

/// The same, with `quoted` words set as code. Escaping comes first, so a
/// backtick in the source can only switch between two harmless tags.
fn prose(s: &str) -> String {
    let escaped = text(s);
    let parts: Vec<&str> = escaped.split('`').collect();
    if parts.len() % 2 == 0 {
        return escaped;
    }
    parts.iter().enumerate().map(|(i, p)| if i % 2 == 1 { format!("<code>{p}</code>") } else { p.to_string() }).collect()
}

fn list(items: impl Iterator<Item = String>) -> String {
    let items: String = items.map(|i| format!("<li>{i}</li>")).collect();
    if items.is_empty() { "<p>none</p>".into() } else { format!("<ul>{items}</ul>") }
}

fn tag(s: &str) -> String {
    format!("<span class=\"tag\">{}</span>", text(s))
}

fn verdict(o: &mut String, e: &Evidence) {
    let v = &e.verdict;
    let business = e.contexts.iter().filter(|k| k.kind == "business").count();
    let title = match v.answer.as_str() {
        "candidates" => format!("{business} candidate contexts, weakest confidence: {}", v.confidence),
        "one-vocabulary" => "No boundary proposed: one shared vocabulary".into(),
        _ => "No boundary proposed: too few telling words".into(),
    };
    let _ = writeln!(o, "<p class=\"answer\">{}</p>\n<p>{}</p>", text(&title), text(&v.reason));
    if let Some(s) = &v.support {
        let _ = writeln!(
            o,
            "<table><tr><th></th><th>found</th><th>best by chance</th></tr><tr><th>separation</th><td>{:.2}</td><td>{:.2}</td></tr><tr><th>closure</th><td>{:.2}</td><td>{:.2}</td></tr></table>",
            s.margin, s.margin_by_chance, s.closure, s.closure_by_chance
        );
    }
    let words = |w: &[String]| w.iter().map(|w| format!("<code>{}</code>", text(w))).collect::<Vec<_>>().join(" ");
    let _ = writeln!(o, "<p>Business words: {}</p>", words(&e.vocabulary));
    if !v.too_common.is_empty() {
        let _ = writeln!(o, "<p>In most files, so not compared: {}. A context with most of the files is hard to see.</p>", words(&v.too_common));
    }
    if !v.leads.is_empty() {
        let _ = writeln!(o, "<h2>Leads, not better than chance</h2>\n<p>Where to start reading if you know there are several contexts.</p>");
        let _ = writeln!(o, "{}", list(v.leads.iter().map(|l| format!("<b>{}</b>, {} files, e.g. {}", text(&l.name), l.files, words(&l.examples)))));
    }
    let agreement = e.layout.agreement.map_or(String::new(), |a| format!(" Agreement {a:.2}."));
    let _ = writeln!(o, "<h2>Directories</h2>\n<p>{}{agreement}</p>", text(&e.layout.reading));
}

fn checks(o: &mut String, e: &Evidence) {
    let (review, notes): (Vec<&Check>, Vec<&Check>) = e.checks.iter().partition(|c| c.level == "review");
    let _ = writeln!(o, "<h2>To review ({})</h2>", review.len());
    if review.is_empty() {
        let _ = writeln!(o, "<p>Nothing. {}</p>", if e.contexts.is_empty() { "Without contexts there is nothing to compare." } else { "Looked for misplaced files, split contexts, mixed directories and mixed concerns." });
    }
    review.iter().for_each(|c| check(o, e, c, true));
    if !notes.is_empty() {
        let _ = writeln!(o, "<h2>Notes, probably fine ({})</h2>", notes.len());
        notes.iter().for_each(|c| check(o, e, c, false));
    }
}

fn check(o: &mut String, e: &Evidence, c: &Check, open: bool) {
    let finding = |f: &Finding| format!("{}{}", prose(&f.text), f.at.as_ref().map_or(String::new(), |a| format!(" <code>{}</code>", text(a))));
    let _ = writeln!(
        o,
        "<details id=\"{}\"{}><summary>{} {} <b>{}</b><br>{}</summary>",
        text(&c.id), if open { " open" } else { "" }, tag(&c.kind), tag(&format!("{} confidence", c.confidence)), text(&c.subject.join(", ")), prose(&c.claim)
    );
    let _ = writeln!(o, "<h3>Speaks for it</h3>{}", list(c.evidence.iter().map(finding)));
    let _ = writeln!(o, "<h3>Speaks against it</h3>{}", list(c.counterevidence.iter().map(|x| prose(x))));
    let _ = writeln!(o, "<h3>Innocent explanations</h3>{}", list(c.alternatives.iter().map(|x| prose(x))));
    let _ = writeln!(o, "<h3>First, try to prove it wrong</h3><p class=\"unless\">{}</p>", prose(&c.disconfirm));
    let _ = writeln!(o, "<h3>If it survives that</h3><p>{}</p>", prose(&c.action));
    let about = c.contexts.iter().map(|id| link(e, id)).collect::<Vec<_>>().join(", ");
    let _ = writeln!(o, "<p>Contexts: {about} · id <code>{}</code> · priority {}, for ordering only</p></details>", text(&c.id), c.priority);
}

/// A context by name, leading to its place on the page.
fn link(e: &Evidence, id: &str) -> String {
    let name = e.contexts.iter().find(|k| k.id == id).map_or("", |k| k.name.as_str());
    format!("<a href=\"#{0}\">{0}</a> {1}", text(id), text(name))
}

fn contexts(o: &mut String, e: &Evidence) {
    if e.contexts.is_empty() {
        return;
    }
    let _ = writeln!(o, "<h2>Candidate contexts ({})</h2>", e.contexts.len());
    e.contexts.iter().for_each(|k| context(o, e, k));
    if !e.ungrouped.is_empty() {
        let _ = writeln!(o, "<details><summary>{} files in no context</summary>{}</details>", e.ungrouped.len(), list(e.ungrouped.iter().map(|p| format!("<code>{}</code>", text(p)))));
    }
}

fn context(o: &mut String, e: &Evidence, k: &Context) {
    let _ = writeln!(
        o,
        "<details id=\"{0}\" open><summary>{0} <b>{1}</b> {2} {3} {4} files</summary>",
        text(&k.id), text(&k.name), tag(&k.kind), tag(&format!("{} confidence", k.confidence)), k.files.len()
    );
    let duties = k.responsibilities.iter().map(|r| format!("{} ({}, e.g. <code>{}</code>)", text(&r.duty), if r.functions == 1 { "1 function".into() } else { format!("{} functions", r.functions) }, text(&r.example)));
    let _ = writeln!(o, "<h3>Seems to do, by function names</h3>{}", list(duties));
    let _ = writeln!(o, "<h3>Doubts</h3>{}", list(k.counterevidence.iter().map(|x| prose(x))));
    let about: Vec<String> = e
        .checks
        .iter()
        .filter(|c| c.contexts.contains(&k.id))
        .map(|c| format!("<a href=\"#{}\">{}</a> {}", text(&c.id), text(&c.kind), text(&c.subject.join(", "))))
        .collect();
    if !about.is_empty() {
        let _ = writeln!(o, "<h3>Checks about it</h3>{}", list(about.into_iter()));
    }
    let _ = writeln!(o, "<h3>Directories</h3>{}", list(k.directories.iter().map(|d| format!("<code>{}</code> {} of {} files", text(&d.directory), d.files, d.of))));
    let _ = writeln!(o, "<details><summary>Words that set it apart</summary><table><tr><th>word</th><th>files here</th><th>files elsewhere</th></tr>");
    k.words.iter().for_each(|w| {
        let _ = writeln!(o, "<tr><td>{}</td><td>{}</td><td>{}</td></tr>", text(&w.word), w.here, w.elsewhere);
    });
    let b = &k.boundary;
    let _ = writeln!(
        o,
        "</table><p>Closest: {}. Separation {:.2} (by chance {:.2}), closure {:.2} (by chance {:.2}). Files stayed together in {:.0}% of regroupings.</p></details>",
        link(e, &b.neighbour), b.margin.margin, b.margin.margin_by_chance, b.margin.closure, b.margin.closure_by_chance, k.stability * 100.0
    );
    let _ = writeln!(o, "<details><summary>All {} files</summary><table><tr><th>file</th><th>stayed with this context</th></tr>", k.files.len());
    k.files.iter().for_each(|f| {
        let _ = writeln!(o, "<tr><td><code>{}</code></td><td>{:.0}%</td></tr>", text(&f.path), f.settled * 100.0);
    });
    let _ = writeln!(o, "</table></details></details>");
}
