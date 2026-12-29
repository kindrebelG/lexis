//! An audit for people and for programs.

use crate::core::audit::boundaries::count;
use crate::core::audit::layers::Part;
use crate::core::audit::qualities::{Aspect, Finding};
use crate::core::audit::{shown, Audit, Claim, Crossing, Doubt, Exhibit, Kind, Lead, Trust};
use crate::core::audit::links::places::file_name;
use crate::core::audit::drivers::Reach;
use serde_json::{json, Value};
use crate::core::vocabulary::words::parts;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::fmt::Write;

/// Of one claim, unless all are asked for.
const EXHIBITS: usize = 8;

fn heading(kind: Kind) -> &'static str {
    match kind {
        Kind::Leak => "LEAK  the one file of a business directory that deals with a machine matter itself",
        Kind::ManyConcerns => "MANY CONCERNS  business files that also handle several unrelated machine matters",
        Kind::Hub => "HUB  a directory that goes both ways with most of those beside it",
        Kind::AgainstTheGrain => "AGAINST THE GRAIN  directories with one direction of use, but for a few places",
        Kind::Entangled => "ENTANGLED  directories that use each other both ways",
        Kind::TwoInOne => "TWO IN ONE  files that serve separate places with separate things",
        Kind::GrabBag => "GRAB BAG  long files whose parts have nothing to do with each other",
        Kind::CopiedDirectory => "COPIED DIRECTORY  directories that hold nearly the same files",
        Kind::Repeated => "REPEATED  one rule or step that several places write out for themselves",
        Kind::WrittenTwice => "WRITTEN TWICE  one concept, declared more than once",
    }
}

/// Who stands on whom, as the code has it.
fn layers(out: &mut String, a: &Audit, most: usize) {
    for l in a.layers.iter().take(most) {
        let _ = writeln!(out, "\nLAYERS of {}  from the top, which uses, to the bottom, which is used", shown(&l.path));
        let _ = writeln!(out, "       {:<30}{:>6}{:>10}{:>12}   about", "", "files", "inside", "altitude");
        for (n, row) in l.rows.iter().enumerate() {
            for (i, p) in row.iter().enumerate() {
                let name = file_name(&p.path);
                let level = if i == 0 { (n + 1).to_string() } else { String::new() };
                let altitude = p.altitude.map_or("–".into(), |a| a.to_string());
                let _ = writeln!(out, "  {level:>3}  {name:<30}{:>6}{:>9.0}%{altitude:>12}   {}", p.files, p.inside * 100.0, p.about.join(" · "));
            }
        }
        if !l.apart.is_empty() {
            let names = l.apart.iter().map(|p| file_name(p)).collect::<Vec<_>>().join(", ");
            let _ = writeln!(out, "    –  no links beside: {names}");
        }
    }
}

/// What the code falls into, and which part takes from which.
fn contexts(out: &mut String, a: &Audit, most: usize) {
    if a.contexts.len() < 2 {
        return;
    }
    let name = |i: usize| -> String {
        let c = &a.contexts[i];
        if c.flat { format!("{}*", shown(&c.path)) } else { shown(&c.path) }
    };
    let _ = writeln!(out, "\nCONTEXTS ({})  the division of the directories that keeps most links and shared words together", a.contexts.len());
    for (i, c) in a.contexts.iter().enumerate().take(most.saturating_mul(4)) {
        let inside = c.inside.map_or("no links".into(), |s| format!("{:.0}% of links inside", s * 100.0));
        let _ = writeln!(out, "\n  {}\n    {}, {inside}   {}", name(i), count(c.files.len(), "file"), c.about.join(" · "));
        if !c.across.is_empty() {
            let places: Vec<String> = c.across.iter().take(4).map(|p| shown(p)).collect();
            let _ = writeln!(out, "    spread over {}{}", places.join(", "), if c.across.len() > 4 { format!(" and {} more", c.across.len() - 4) } else { String::new() });
        }
        if !c.uses.is_empty() {
            let uses: Vec<String> = c.uses.iter().take(4).map(|(o, n)| format!("{} ({n})", name(*o))).collect();
            let _ = writeln!(out, "    takes from {}{}", uses.join(", "), if c.uses.len() > 4 { format!(" and {} more", c.uses.len() - 4) } else { String::new() });
        }
    }
    let left = a.contexts.len().saturating_sub(most.saturating_mul(4));
    if left > 0 {
        let _ = writeln!(out, "\n  … {left} more (--all)");
    }
}

/// What files are named for, where that lies in several directories.
fn areas(out: &mut String, a: &Audit, most: usize) {
    let spread: Vec<_> = a.areas.iter().filter(|x| x.across.len() > 1).collect();
    if spread.is_empty() {
        return;
    }
    let _ = writeln!(out, "\nAREAS ({})  what files are named for, wherever they lie. Where directories are layers, look here for the business", spread.len());
    for x in spread.iter().take(most.saturating_mul(4)) {
        let places: Vec<String> = x.across.iter().take(3).map(|(p, n)| format!("{} ({n})", shown(p))).collect();
        let more = if x.across.len() > 3 { format!(" and {} more", x.across.len() - 3) } else { String::new() };
        let _ = writeln!(out, "  {:<18}{:>5}   {}{more}", x.name, x.files.len(), places.join(", "));
    }
    if spread.len() > most.saturating_mul(4) {
        let _ = writeln!(out, "  … {} more (--all)", spread.len() - most.saturating_mul(4));
    }
}

/// Which files belong to the contexts somebody named.
fn named(out: &mut String, a: &Audit) {
    let Some(placed) = &a.named else { return };
    let _ = writeln!(out, "\nYOUR CONTEXTS ({})  where the files of the contexts you named lie. About one file in four is put wrong: look before you move any", placed.contexts.len());
    for c in &placed.contexts {
        let places: Vec<String> = c.across.iter().take(3).map(|(p, n)| format!("{} ({n})", shown(p))).collect();
        let more = if c.across.len() > 3 { format!(" and {} more", c.across.len() - 3) } else { String::new() };
        let _ = writeln!(out, "\n  {}\n    {}   {}{more}", c.name, count(c.files.len(), "file"), places.join(", "));
        if !c.uses.is_empty() {
            let uses: Vec<String> = c.uses.iter().take(4).map(|(o, n)| format!("{} ({n})", placed.contexts[*o].name)).collect();
            let _ = writeln!(out, "    takes from {}", uses.join(", "));
        }
    }
    if placed.unplaced > 0 {
        let _ = writeln!(out, "\n  {} that nothing draws to any of them", count(placed.unplaced, "file"));
    }
}

const HUNCHES: &str = "HUNCHES  these go by what words mean or rest on a single name. On unseen code one in nine was wrong in the last test, and up to one in three before. Look before you act.";

/// `most` claims of each kind.
pub fn text(a: &Audit, most: usize) -> String {
    let mut out = String::new();
    let (files, links) = (a.corpus.files.len(), a.links.uses.len());
    let _ = writeln!(out, "lexis audit · {} · {}, {} read from names", a.name, count(files, "file"), count(links, "link"));
    layers(&mut out, a, if most == usize::MAX { most } else { 2 });
    named(&mut out, a);
    contexts(&mut out, a, most);
    areas(&mut out, a, most);
    if a.claims.is_empty() {
        let _ = writeln!(out, "\nNothing to claim. That is not a clean bill: only what is listed in `lexis audit --help` was looked for.");
    }
    let mut hunches = false;
    // What stands on more than a name or a meaning first.
    let told = [false, true].into_iter().flat_map(|hunch| Kind::ALL.map(|kind| (hunch, kind)));
    for (hunch, kind) in told {
        let claims: Vec<&Claim> = a.claims.iter().filter(|c| c.kind == kind && c.is_hunch() == hunch).collect();
        if claims.is_empty() {
            continue;
        }
        if hunch && !std::mem::replace(&mut hunches, true) {
            let _ = writeln!(out, "\n{HUNCHES}");
        }
        let _ = writeln!(out, "\n{} ({})", heading(kind), claims.len());
        for c in claims.iter().take(most) {
            let _ = writeln!(out, "\n  {}\n    {}", c.subject, c.says);
            for Exhibit { text, at } in c.exhibits.iter().take(if most == usize::MAX { most } else { EXHIBITS }) {
                let _ = match at {
                    Some((path, line)) => writeln!(out, "    · {path}:{line} {text}"),
                    None => writeln!(out, "    · {text}"),
                };
            }
            if most < usize::MAX && c.exhibits.len() > EXHIBITS {
                let _ = writeln!(out, "    · {} more (--all)", c.exhibits.len() - EXHIBITS);
            }
            let _ = writeln!(out, "    → {}", c.action);
        }
        if claims.len() > most {
            let _ = writeln!(out, "\n  … {} more (--all)", claims.len() - most);
        }
    }
    leads(&mut out, a, if most == usize::MAX { most } else { 3 });
    out
}

fn exhibits(shown: &[Exhibit]) -> Vec<Value> {
    shown.iter().map(|e| json!({ "text": e.text, "path": e.at.as_ref().map(|x| &x.0), "line": e.at.as_ref().map(|x| x.1) })).collect()
}

pub fn json(a: &Audit) -> Value {
    let claim = |c: &Claim| {
        json!({ "kind": c.kind.name(), "hunch": c.is_hunch(), "subject": c.subject, "says": c.says, "exhibits": exhibits(&c.exhibits), "action": c.action, "weight": (c.weight * 100.0).round() / 100.0 })
    };
    let lead = |l: &Lead| {
        json!({ "says": l.says, "settled": l.settled, "exhibits": exhibits(&l.exhibits), "more": l.more })
    };
    let part = |p: &Part| json!({ "path": p.path, "files": p.files, "inside": (p.inside * 100.0).round() / 100.0, "altitude": p.altitude, "about": p.about });
    let layers: Vec<Value> = a.layers.iter().map(|l| json!({ "path": l.path, "rows": l.rows.iter().map(|r| r.iter().map(part).collect()).collect::<Vec<Vec<Value>>>(), "apart": l.apart })).collect();
    let name = |i: usize| json!({ "path": a.contexts[i].path, "flat": a.contexts[i].flat });
    let context = |c: &crate::core::audit::contexts::Context| {
        let files: Vec<&str> = c.files.iter().map(|&f| a.corpus.files[f].path.as_str()).collect();
        let uses: Vec<Value> = c.uses.iter().map(|(o, n)| json!({ "context": name(*o), "links": n })).collect();
        json!({ "path": c.path, "flat": c.flat, "across": c.across, "about": c.about, "inside": c.inside.map(|s| (s * 100.0).round() / 100.0), "uses": uses, "files": files })
    };
    let area = |x: &crate::core::audit::areas::Area| {
        let files: Vec<&str> = x.files.iter().map(|&f| a.corpus.files[f].path.as_str()).collect();
        json!({ "name": x.name, "files": files, "across": x.across })
    };
    let own = a.named.as_ref().map(|placed| {
        let one = |c: &crate::core::audit::named::Named| {
            let files: Vec<&str> = c.files.iter().map(|&f| a.corpus.files[f].path.as_str()).collect();
            let uses: Vec<Value> = c.uses.iter().map(|(o, n)| json!({ "context": placed.contexts[*o].name, "links": n })).collect();
            json!({ "name": c.name, "files": files, "across": c.across, "uses": uses })
        };
        json!({ "contexts": placed.contexts.iter().map(one).collect::<Vec<_>>(), "unplaced": placed.unplaced })
    });
    let finding = |f: &Finding| json!({ "place": f.place, "says": f.says, "hunch": f.hunch });
    let qualities: Vec<Value> = a.qualities.iter().map(|q| json!({ "name": q.aspect.name(), "question": q.aspect.question(), "standing": q.standing.name(), "summary": q.summary, "findings": q.findings.iter().map(finding).collect::<Vec<_>>() })).collect();
    json!({ "schema": "lexis.audit/1", "named": own, "areas": a.areas.iter().map(area).collect::<Vec<_>>(), "contexts": a.contexts.iter().map(context).collect::<Vec<_>>(), "name": a.name, "files": a.corpus.files.len(), "links": a.links.uses.len(), "claims": a.claims.iter().map(claim).collect::<Vec<_>>(), "qualities": qualities, "leads": a.leads.iter().map(lead).collect::<Vec<_>>(), "layers": layers })
}

const UNSEEN: &str = "\
HOW TO USE THIS
1. Pick, do not copy. The list is long so that you can choose: write down what its line shows to be true and what would hurt, in one go. Pass over [types], [few] and [wiring] unless they matter, and what is so on purpose (generated code, a framework's own way).
2. Then search yourself. In tests this list held about half of what was wrong, and readers who stopped at it missed the other half. It does not see:
   - a cache, session, query or mail sent through what the framework hands in, with no library named: search for such calls (cache get/set/fetch, query, execute, find_by, send, publish), and keep files whose neighbours make none;
   - a small type copied under another name: look for the same four or five field names declared in two directories;
   - uses through templates, injection or names put together at run time: for two directories that should go one way, search the lower one for names of the upper;
   - rules written twice in different words, and classes that do too much.
";

/// One screen for a reader with little room, by the same questions the report
/// for people asks. One list for each, however sure its items are.
///
/// `read` gives the text of a file: beside every place stands the line itself,
/// so that nobody has to open the file to see it.
///
/// The second page goes on where the first had to stop.
pub fn brief(a: &Audit, all: bool, page: usize, read: &dyn Fn(&str) -> Option<String>) -> String {
    numbered(a, all, page, read).0
}

/// The page, and what stands behind each of its numbers.
pub fn numbered(a: &Audit, all: bool, page: usize, read: &dyn Fn(&str) -> Option<String>) -> (String, Vec<Item>) {
    let quotes = Quotes { read, texts: RefCell::default(), bare: Cell::new(false), named: RefCell::default(), items: RefCell::default(), rules: Cell::new((0, usize::MAX)) };
    if all {
        let text = brief_of(a, &quotes, &|_| 0, &|_| usize::MAX, None);
        return (text, quotes.items.take());
    }
    // Shells that agents use cut what is longer. Shorter lists, cut by what is
    // clearest, are better than a cut in the middle.
    let (mut before, mut told) = (0, 0);
    let mut last = String::new();
    for number in 1..=page.max(1) {
        let mut shown = 0;
        quotes.bare.set(number > 1);
        let page = |share: usize| brief_of(a, &quotes, &|n| (n * before).div_ceil(10), &|n| (n * share).div_ceil(10), Some(number));
        quotes.rules.set((told, 0));
        for share in SHARES {
            last = page(share);
            shown = share;
            if last.len() <= ROOM {
                break;
            }
        }
        // What bends a boundary goes first; repeated rules take what is left.
        for rules in REPEATED {
            quotes.rules.set((told, rules));
            let fuller = page(shown);
            if fuller.len() <= ROOM || rules == 0 {
                last = fuller;
                told += rules;
                break;
            }
        }
        before += shown;
    }
    (last, quotes.items.take())
}

/// `number<TAB>what<TAB>path<TAB>path…`, one item a line: to take findings
/// over by their numbers, without writing them out again.
pub fn list(items: &[Item]) -> String {
    items.iter().enumerate().map(|(i, x)| format!("{}\t{}\t{}\n", i + 1, x.what, x.paths.join("\t"))).collect()
}

/// One numbered line of the brief.
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub what: &'static str,
    pub paths: Vec<String>,
}

fn places_of(c: &Claim) -> Vec<String> {
    c.exhibits.iter().filter_map(|e| e.at.as_ref()).map(|at| at.0.clone()).collect()
}

/// Of a copied directory, the directories: `x/ has 4 of them`.
fn directories_of(c: &Claim) -> Vec<String> {
    c.exhibits.iter().filter(|e| e.at.is_some()).filter_map(|e| e.text.rsplit_once(" has ")).map(|(place, _)| place.trim_end_matches('/').to_string()).collect()
}

/// `past` is how many of a list were on the pages before.
fn brief_of(a: &Audit, quotes: &Quotes, past: &dyn Fn(usize) -> usize, most: &dyn Fn(usize) -> usize, page: Option<usize>) -> String {
    let first = page.is_none_or(|p| p == 1);
    let mut out = String::new();
    let _ = writeln!(out, "lexis audit --brief · {} · {} · {}", a.name, count(a.corpus.files.len(), "file"), match page {
        None => "everything".to_string(),
        Some(1) => "page 1, the clearest; what it had no room for is on --page 2. The end says what to do with it".to_string(),
        Some(n) => format!("page {n}, what the pages before had no room for, clearest first"),
    });
    let _ = writeln!(out, "sure: 1 in 30 is wrong. likely: 1 in 10. the rest are real uses the wrong way, with what may excuse them:\ntypes = only types are taken; wiring = by a file that puts things together; hub = next to a directory everybody uses; few = few uses either way; doubtful = no import says so.");
    if first {
        let _ = writeln!(out, "After ‹ stands the line of code itself, word for word.");
    }
    let _ = writeln!(out);
    quotes.items.take();
    let item = |out: &mut String, what: &'static str, paths: Vec<String>, line: String| {
        let mut items = quotes.items.borrow_mut();
        items.push(Item { what, paths });
        let _ = writeln!(out, "  {}. {line}", items.len());
    };
    let more = |out: &mut String, n: usize| {
        if n > 0 {
            let _ = writeln!(out, "  … {n} more");
        }
    };

    let _ = writeln!(out, "COUPLING: do dependencies run one way?");
    let (one, several): (Vec<&Crossing>, Vec<&Crossing>) = a.crossings.iter().partition(|c| c.files.len() == 1);
    if !one.is_empty() {
        let _ = writeln!(out, " A single file reaches back:");
        for c in one.iter().skip(past(ONE)).take(most(ONE)) {
            let Exhibit { text, at } = &c.files[0];
            let (path, line) = at.as_ref().expect("a use has a place");
            item(&mut out, "reversed", vec![path.clone()], format!("[{}] {path}:{line} {text} | {} times the other way{}", trust(c), c.there, quotes.line(path, *line)));
        }
        more(&mut out, one.len().saturating_sub(past(ONE).saturating_add(most(ONE))));
    }
    if !several.is_empty() {
        let _ = writeln!(out, " Several files reach back, so two directories use each other:");
        // Later pages start after the short lines of the first, and have
        // room for no others.
        let gone = if first { 0 } else { past(SEVERAL + BRIEFLY) };
        let whole = if first { most(SEVERAL) } else { 0 };
        let short = if first { most(BRIEFLY) } else { most(SEVERAL + BRIEFLY) };
        for c in several.iter().take(whole) {
            // Paths from the two directories on: written out, they fill the page.
            let near = |path: &str, place: &str| path.strip_prefix(place).unwrap_or(path).to_string();
            let files: Vec<String> = c
                .files
                .iter()
                .take(most(FILES))
                .map(|Exhibit { text, at }| {
                    let (path, line) = at.as_ref().expect("a use has a place");
                    format!("{}:{line} {}", near(path, &c.from), text.replace(&c.to, ""))
                })
                .collect();
            let rest = c.files.len().saturating_sub(files.len());
            let rest = if rest > 0 { format!("; and {}", count(rest, "more file")) } else { String::new() };
            let named = c.files.iter().take(most(FILES)).filter_map(|e| e.at.as_ref()).map(|at| at.0.clone());
            item(&mut out, "tangle", [c.from.clone(), c.to.clone()].into_iter().chain(named).collect(), format!("[{}] {} files in {} use {} ({} links; {} back): {}{rest}", trust(c), c.files.len(), c.from, c.to, c.back, c.there, files.join("; ")));
        }
        for c in several.iter().skip(gone.saturating_add(whole)).take(short) {
            let (path, line) = c.files[0].at.as_ref().expect("a use has a place");
            item(&mut out, "tangle", vec![c.from.clone(), c.to.clone(), path.clone()], format!("[{}] {} uses {} ({} links; {} back): {}:{line}", trust(c), c.from, c.to, c.back, c.there, path.strip_prefix(&c.from).unwrap_or(path)));
        }
        more(&mut out, several.len().saturating_sub(gone.saturating_add(whole).saturating_add(short)));
    }
    let claims = |kinds: &[Kind]| a.claims.iter().filter(|c| kinds.contains(&c.kind)).collect::<Vec<&Claim>>();
    let sure = |c: &Claim| if c.is_hunch() { "likely" } else { "sure" };
    let hubs = claims(&[Kind::Hub]);
    if first && !hubs.is_empty() {
        let _ = writeln!(out, " Tied both ways to most neighbours: {}", hubs.iter().map(|c| c.subject.as_str()).collect::<Vec<_>>().join(", "));
    }
    if a.crossings.is_empty() && hubs.is_empty() {
        let _ = writeln!(out, "  nothing found");
    }

    let _ = writeln!(out, "\nSEPARATION OF CONCERNS: which business files work with a database, cache or service themselves?");
    let odd: Vec<(&Reach, &(String, Vec<&'static str>))> = a.drivers.iter().filter(|r| r.odd).flat_map(|r| r.files.iter().map(move |f| (r, f))).collect();
    if !odd.is_empty() {
        let _ = writeln!(out, " Files that bring in a driver or client library where next to none beside them does:");
    }
    for (r, (path, libraries)) in odd.iter().skip(past(PLACES)).take(most(PLACES)) {
        let (line, quote) = quotes.naming(path, libraries);
        item(&mut out, "leak", vec![path.clone()], format!("[likely] {path}:{line} ({} of {} files there){quote}", r.files.len(), r.beside));
    }
    more(&mut out, odd.len().saturating_sub(past(PLACES).saturating_add(most(PLACES))));
    let known: Vec<&str> = odd.iter().map(|o| o.1 .0.as_str()).collect();
    let taken: Vec<(&Reach, &(String, Vec<&'static str>))> = a.handles.iter().flat_map(|r| r.files.iter().map(move |f| (r, f))).filter(|x| !known.contains(&x.1 .0.as_str())).collect();
    if !taken.is_empty() {
        let _ = writeln!(out, " Files that take in a cache or database of this code or its framework, where next to none beside them does:");
    }
    for (r, (path, words)) in taken.iter().skip(past(HANDLES)).take(most(HANDLES)) {
        let (line, quote) = quotes.naming(path, words);
        item(&mut out, "leak", vec![path.clone()], format!("[look] {path}:{line} ({} of {} files there){quote}", r.files.len(), r.beside));
    }
    more(&mut out, taken.len().saturating_sub(past(HANDLES).saturating_add(most(HANDLES))));
    let told: Vec<&str> = odd.iter().map(|o| o.1 .0.as_str()).collect();
    let leaks: Vec<&Claim> = claims(&[Kind::Leak]).into_iter().filter(|c| !told.contains(&c.subject.as_str())).collect();
    if !leaks.is_empty() {
        let _ = writeln!(out, " Files whose own names say that they deal with a machine matter, as next to none beside them:");
    }
    for c in leaks.iter().skip(past(LEAKS)).take(most(LEAKS)) {
        let why = c.exhibits.iter().find(|e| e.text.starts_with("brings in")).map_or(c.says.as_str(), |e| e.text.as_str());
        item(&mut out, "leak", vec![c.subject.clone()], format!("[likely] {} {}", c.subject, why.split("; ").next().unwrap_or(why)));
    }
    more(&mut out, leaks.len().saturating_sub(past(LEAKS).saturating_add(most(LEAKS))));
    drivers(&mut out, a, past(OTHERS), most(OTHERS), quotes);
    let many = claims(&[Kind::ManyConcerns]);
    if !many.is_empty() {
        let _ = writeln!(out, " Large files that speak of the business and of several machine matters:");
    }
    for c in many.iter().skip(past(MANY)).take(most(MANY)) {
        item(&mut out, "many-concerns", vec![c.subject.clone()], format!("[likely] {} {}", c.subject, c.says.split("; ").next().unwrap_or(&c.says)));
    }
    more(&mut out, many.len().saturating_sub(past(MANY).saturating_add(most(MANY))));

    let _ = writeln!(out, "\nCOHESION: what exists twice, or does unrelated things?");
    for (title, kinds, few) in [(" Copied directories:", &[Kind::CopiedDirectory][..], 12), (" Types and files written more than once:", &[Kind::WrittenTwice][..], TWICE), (" Files that do unrelated things:", &[Kind::GrabBag, Kind::TwoInOne][..], 5)] {
        let found: Vec<&Claim> = claims(kinds).into_iter().filter(|c| !is_alike(c)).collect();
        if found.is_empty() {
            continue;
        }
        let _ = writeln!(out, "{title}");
        // Copied directories are the surest of all: never cut short.
        let (gone, room) = if kinds == [Kind::CopiedDirectory] { (if first { 0 } else { past(few).max(few) }, most(few).max(few)) } else { (past(few), most(few)) };
        for c in found.iter().skip(gone).take(room) {
            let places: Vec<String> = c.exhibits.iter().filter_map(|e| e.at.as_ref()).take(3).map(|(p, l)| format!("{p}:{l}")).collect();
            let (what, paths) = match c.kind {
                Kind::CopiedDirectory => ("copied-directory", directories_of(c)),
                Kind::WrittenTwice => ("copied-type", places_of(c)),
                _ => ("unrelated", places_of(c)),
            };
            item(&mut out, what, paths, format!("[{}] {} {}\n       {}", sure(c), c.subject, c.says, places.join("  ")));
        }
        more(&mut out, found.len().saturating_sub(gone.saturating_add(room)));
    }

    let alike: Vec<&Claim> = claims(&[Kind::WrittenTwice]).into_iter().filter(|c| is_alike(c)).collect();
    if !alike.is_empty() {
        let _ = writeln!(out, " Types that hold much the same, clearest first. Some are layers or variants on purpose: open both");
        for c in alike.iter().skip(past(ALIKE)).take(most(ALIKE)) {
            let places: Vec<String> = c.exhibits.iter().filter_map(|e| e.at.as_ref()).map(|(p, l)| format!("{p}:{l}")).collect();
            item(&mut out, "copied-type", places_of(c), format!("[look] {}: {}", c.subject, places.join("  ")));
        }
        more(&mut out, alike.len().saturating_sub(past(ALIKE).saturating_add(most(ALIKE))));
    }

    let repeated = claims(&[Kind::Repeated]);
    if repeated.len() > quotes.rules.get().0 {
        let _ = writeln!(out, " Rules and steps that several places write out for themselves, the program's own before scripts and tests:");
        let (gone, room) = quotes.rules.get();
        for c in repeated.iter().skip(gone).take(room) {
            let places: Vec<String> = c.exhibits.iter().filter_map(|e| e.at.as_ref()).take(2).map(|(p, l)| format!("{p}:{l}")).collect();
            item(&mut out, "repeated", places_of(c), format!("[look] {}\n       {}", c.says, places.join("  ")));
        }
        more(&mut out, repeated.len().saturating_sub(gone.saturating_add(room)));
    }

    if let Some(q) = a.qualities.iter().find(|q| first && q.aspect == Aspect::Abstraction && !q.findings.is_empty()) {
        let _ = writeln!(out, "\nCONSISTENT ABSTRACTION: {}. One in three is wrong. Strongest: {}", q.summary, q.findings.iter().take(5).map(|f| f.place.as_str()).collect::<Vec<_>>().join(", "));
    }
    if first {
        let _ = write!(out, "\n{UNSEEN}");
    }
    out
}

/// Lines of code, each file read once.
struct Quotes<'a> {
    read: &'a dyn Fn(&str) -> Option<String>,
    texts: RefCell<HashMap<String, Vec<String>>>,
    /// Places only: the later pages have more of them that way.
    bare: Cell<bool>,
    /// Where a file names its libraries: asked again for every try.
    named: RefCell<HashMap<String, (usize, String)>>,
    /// What the numbers of the page stand for.
    items: RefCell<Vec<Item>>,
    /// Of the repeated rules, how many to pass over and how many to show.
    rules: Cell<(usize, usize)>,
}

impl Quotes<'_> {
    fn of<T>(&self, path: &str, look: impl Fn(&[String]) -> T) -> T {
        look(self.texts.borrow_mut().entry(path.to_string()).or_insert_with(|| (self.read)(path).unwrap_or_default().lines().map(String::from).collect()))
    }

    fn line(&self, path: &str, line: u32) -> String {
        if self.bare.get() {
            return String::new();
        }
        self.of(path, |lines| lines.get((line as usize).saturating_sub(1)).map_or(String::new(), |l| quoted(l)))
    }

    /// The first line that names one of these.
    fn naming(&self, path: &str, words: &[&str]) -> (usize, String) {
        if let Some(known) = self.named.borrow().get(path) {
            return known.clone();
        }
        let names = |l: &String| l.to_lowercase().split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| words.contains(&w)) || words.iter().any(|w| parts(l).iter().any(|p| p == w));
        let found = self.of(path, |lines| lines.iter().position(names).map_or((1, String::new()), |n| (n + 1, quoted(&lines[n]))));
        self.named.borrow_mut().insert(path.to_string(), found.clone());
        found
    }
}

fn quoted(line: &str) -> String {
    let line = line.trim();
    let cut = if line.chars().count() > QUOTED { "…" } else { "" };
    if line.is_empty() { String::new() } else { format!("  ‹ {}{cut}", line.chars().take(QUOTED).collect::<String>()) }
}

/// Other files that bring in a driver, by how unusual that is where they lie.
fn drivers(out: &mut String, a: &Audit, mut past: usize, mut room: usize, quotes: &Quotes) {
    let (habit, few): (Vec<&Reach>, Vec<&Reach>) = a.drivers.iter().filter(|r| !r.odd).partition(|r| r.files.len() > USUAL && r.files.len() * 4 > r.beside);
    if !few.is_empty() {
        let _ = writeln!(out, " Others that bring in a driver or client library, where the path says so or files beside them do too. Mostly on purpose:");
    }
    let mut left = 0;
    for r in few {
        if r.files.len() <= past {
            past -= r.files.len();
            continue;
        }
        if r.files.len() > room {
            left += r.files.len();
            continue;
        }
        room -= r.files.len();
        for (path, libraries) in &r.files {
            let (line, quote) = quotes.naming(path, libraries);
            let _ = writeln!(out, "  - {path}:{line} ({} of {} files there){quote}", r.files.len(), r.beside);
        }
    }
    if left > 0 {
        let _ = writeln!(out, "  … {}: --all", count(left, "more file"));
    }
    if !habit.is_empty() {
        let _ = writeln!(out, "  The habit of its directory: {}", habit.iter().take(OTHERS).map(|r| format!("{} ({} of {})", shown(&r.place), r.files.len(), r.beside)).collect::<Vec<_>>().join(", "));
    }
    let _ = writeln!(out, "  Not looked for: raw requests (fetch, http), files and processes, libraries lexis has not heard of.");
}

fn trust(c: &Crossing) -> &'static str {
    match (c.trust, c.doubt) {
        (Trust::Sure, _) => "sure",
        (Trust::Likely, _) => "likely",
        (_, Some(Doubt::OnlyTypes)) => "types",
        (_, Some(Doubt::Assembles)) => "wiring",
        (_, Some(Doubt::SameName)) => "doubtful",
        (_, Some(Doubt::Few)) => "few",
        _ => "hub",
    }
}

/// How many of each fit on one screen.
const ONE: usize = 20;
const SEVERAL: usize = 20;
/// Pairs after those, a line each.
const BRIEFLY: usize = 16;
const FILES: usize = 3;
const LEAKS: usize = 12;
/// Files with drivers where they are odd, and elsewhere.
const PLACES: usize = 24;
const OTHERS: usize = 14;
/// Files with a cache or database handle where that is odd.
const HANDLES: usize = 12;
const MANY: usize = 6;
/// More files of one directory than this are its habit.
const USUAL: usize = 3;
/// Characters of a quoted line.
const QUOTED: usize = 100;
/// Characters that reach an agent uncut.
const ROOM: usize = 28_000;
/// Tenths of each list, tried until it fits: a small collection is shown whole.
const SHARES: [usize; 13] = [40, 30, 24, 18, 14, 12, 10, 9, 8, 7, 6, 5, 4];
const TWICE: usize = 12;
/// Repeated rules, tried until they fit.
const REPEATED: [usize; 6] = [16, 8, 4, 2, 1, 0];
const ALIKE: usize = 14;

/// Found by what is inside, not by its name.
fn is_alike(c: &Claim) -> bool {
    c.kind == Kind::WrittenTwice && c.says.starts_with("hold much the same")
}

/// `most` of each sort.
fn leads(out: &mut String, a: &Audit, most: usize) {
    for settled in [true, false] {
        let leads: Vec<&Lead> = a.leads.iter().filter(|l| l.settled == settled).collect();
        if leads.is_empty() {
            continue;
        }
        let _ = writeln!(out, "\n{}", if settled { ONE_WAY } else { BOTH_WAYS });
        for l in leads.iter().take(most) {
            let _ = writeln!(out, "  {}", l.says);
            for e in &l.exhibits {
                if let Some((path, line)) = &e.at {
                    let _ = writeln!(out, "      {path}:{line} {}", e.text);
                }
            }
            if l.more > 0 {
                let _ = writeln!(out, "      and {}", count(l.more, "more file"));
            }
        }
        if leads.len() > most {
            let _ = writeln!(out, "  {} more: --all", leads.len() - most);
        }
    }
}

const ONE_WAY: &str = "LEADS, not judged: few uses against a direction that many follow. Open each: does this file belong to what it uses?";
const BOTH_WAYS: &str = "LEADS, not judged: directories that use each other. Which direction is the intruder?";
