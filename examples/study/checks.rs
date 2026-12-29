//! Do the checks find what was planted, go away once it is repaired, and
//! leave everything else alone?

use crate::generate::{cosmetic, paths, repaired, Case, Layout, Plant};
use crate::render::{render, Dress};
use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::lexicon::builtin::{self, TECHNICAL_ROLES};
use lexis::adapters::presentation::evidence::{publish, Evidence};
use lexis::adapters::similarity::cpu::CpuSimilarity;
use lexis::application::intake::Ports;
use lexis::application::examine::examine;
use lexis::core::diagnosis::grouping::Rules;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;

pub struct Row {
    case: String,
    family: &'static str,
    docs: usize,
    answer: String,
    follows: String,
    /// Kind of each plant: was it found, and was it gone after the repair?
    plants: Vec<(&'static str, bool, Option<bool>)>,
    /// Review checks and notes about something that was not planted, by kind.
    alarms: BTreeMap<String, usize>,
    notes: usize,
    /// Of the alarms: about a document that is an adapter by design.
    adapters: usize,
    /// Review checks that only exist after the repair.
    introduced: usize,
    /// The same checks after an edit without meaning.
    cosmetic: bool,
    /// Review checks about places when every document is shuffled.
    shuffled: usize,
}

fn evidence(case: &Case, layout: Layout, dress: Dress) -> Evidence {
    let source = crate::arms::source(&render(case, layout, dress));
    let ports = Ports { source: &source, languages: &BuiltinLanguages, similarity: &CpuSimilarity };
    publish(&examine(ports, builtin::dictionary(), &Rules::default(), TECHNICAL_ROLES).expect("a case can be read"))
}

/// The kind and subject a check must have to count as finding the plant.
fn target(plant: &Plant, places: &[String]) -> (&'static str, Vec<String>) {
    match plant {
        Plant::Misplaced { doc, .. } => ("misplaced-file", vec![places[*doc].clone()]),
        Plant::Split { directories, .. } => ("split-context", directories.iter().map(|d| format!("src/{d}/")).collect()),
        Plant::Merged { directory } => ("mixed-directory", vec![format!("src/{directory}/")]),
        Plant::Leak { doc } => ("mixed-concerns", vec![places[*doc].clone()]),
    }
}

pub fn measure(case: &Case) -> Row {
    let before = evidence(case, Layout::Native, Dress::Tidy);
    let fixed = repaired(case);
    let after = (!case.plants.is_empty()).then(|| evidence(&fixed, Layout::Native, Dress::Tidy));
    let places = paths(case, Layout::Native);
    let targets: Vec<_> = case.plants.iter().map(|p| target(p, &places)).collect();
    let hits = |e: &Evidence, (kind, subject): &(&str, Vec<String>)| {
        e.checks.iter().any(|c| c.level == "review" && c.kind == *kind && subject.iter().all(|s| c.subject.contains(s)))
    };
    let planted = |kind: &str, subject: &[String]| targets.iter().any(|t| t.0 == kind && t.1.iter().all(|s| subject.contains(s)));
    let mut alarms = BTreeMap::new();
    let mut adapters = 0;
    for c in before.checks.iter().filter(|c| c.level == "review" && !planted(&c.kind, &c.subject)) {
        *alarms.entry(c.kind.clone()).or_insert(0) += 1;
        adapters += usize::from(c.subject.iter().any(|s| s.contains("/adapters")));
    }
    let ids = |e: &Evidence| e.checks.iter().filter(|c| c.level == "review").map(|c| c.id.clone()).collect::<BTreeSet<_>>();
    let all = |e: &Evidence| e.checks.iter().map(|c| (c.id.clone(), c.level.clone())).collect::<BTreeSet<_>>();
    // A repaired file may have moved, so its check is looked for at both ends.
    let moved = paths(&fixed, Layout::Native);
    let gone = |plant: &Plant, t: &(&str, Vec<String>)| after.as_ref().map(|a| !hits(a, t) && !hits(a, &target(plant, &moved)));
    Row {
        case: case.id.clone(),
        family: case.family,
        docs: case.docs.len(),
        answer: before.verdict.answer.clone(),
        follows: before.layout.follows.clone(),
        plants: case.plants.iter().zip(&targets).map(|(p, t)| (t.0, hits(&before, t), gone(p, t).filter(|_| hits(&before, t)))).collect(),
        alarms,
        notes: before.checks.iter().filter(|c| c.level == "note").count(),
        adapters,
        introduced: after.as_ref().map_or(0, |a| ids(a).difference(&ids(&before)).count()),
        cosmetic: all(&evidence(&cosmetic(case), Layout::Native, Dress::Loose)) == all(&before),
        shuffled: evidence(case, Layout::Shuffled, Dress::Tidy).checks.iter().filter(|c| c.level == "review" && c.kind != "mixed-concerns").count(),
    }
}

pub fn raw(rows: &[Row]) -> String {
    let mut out = String::from("case\tdocs\tanswer\tlayout\tplanted\tfound\tgone\tfalse_alarms\tadapter_alarms\tnotes\tintroduced\tcosmetic_same\tshuffled\n");
    for r in rows {
        let list = |f: &dyn Fn(&(&'static str, bool, Option<bool>)) -> String| r.plants.iter().map(f).collect::<Vec<_>>().join(",");
        let alarms: Vec<String> = r.alarms.iter().map(|(k, n)| format!("{k}:{n}")).collect();
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.case, r.docs, r.answer, r.follows, list(&|p| p.0.into()), list(&|p| p.1.to_string()),
            list(&|p| p.2.map_or("–".into(), |g| g.to_string())), alarms.join(","), r.adapters, r.notes, r.introduced, r.cosmetic, r.shuffled
        );
    }
    out
}

pub fn summary(rows: &[Row]) -> String {
    let mut out = String::from("| planted | found | false alarms | precision | gone after repair |\n|---|---|---|---|---|\n");
    let mut alarms: BTreeMap<&str, usize> = BTreeMap::new();
    rows.iter().flat_map(|r| &r.alarms).for_each(|(k, n)| *alarms.entry(k).or_insert(0) += n);
    let mut kinds: BTreeMap<&str, (usize, usize, usize)> = BTreeMap::new();
    for (kind, found, gone) in rows.iter().flat_map(|r| &r.plants) {
        let k = kinds.entry(kind).or_default();
        k.0 += 1;
        k.1 += usize::from(*found);
        k.2 += usize::from(*gone == Some(true));
    }
    let wrong = |kind: &str| alarms.get(kind).copied().unwrap_or(0);
    let precision = |hits: usize, wrong: usize| if hits + wrong == 0 { "–".into() } else { format!("{:.2}", hits as f64 / (hits + wrong) as f64) };
    for kind in alarms.keys() {
        kinds.entry(kind).or_default();
    }
    let total: usize = alarms.values().sum();
    let (mut all, mut found, mut gone) = (0, 0, 0);
    for (kind, k) in &kinds {
        let _ = writeln!(out, "| {kind} | {}/{} | {} | {} | {}/{} |", k.1, k.0, wrong(kind), precision(k.1, wrong(kind)), k.2, k.1);
        (all, found, gone) = (all + k.0, found + k.1, gone + k.2);
    }
    let _ = writeln!(out, "| **all** | {found}/{all} | {total} | {} | {gone}/{found} |", precision(found, total));
    let docs: usize = rows.iter().map(|r| r.docs).sum();
    let count = |f: &dyn Fn(&Row) -> usize| rows.iter().map(f).sum::<usize>();
    let _ = writeln!(out, "\n| | |\n|---|---|");
    let _ = writeln!(out, "| false alarms (review) per 100 documents | {:.2} ({total} in {docs}) |", 100.0 * total as f64 / docs as f64);
    let _ = writeln!(out, "| of them about adapters by design | {} |", count(&|r| r.adapters));
    let _ = writeln!(out, "| notes (innocent explanation at hand) | {} |", count(&|r| r.notes));
    let _ = writeln!(out, "| review checks introduced by repairs | {} |", count(&|r| r.introduced));
    let _ = writeln!(out, "| cases with the same checks after a cosmetic edit | {}/{} |", count(&|r| usize::from(r.cosmetic)), rows.len());
    let _ = writeln!(out, "| place checks when every file is shuffled | {} |", count(&|r| r.shuffled));
    let _ = writeln!(out, "\n| family | plants found | false alarms | notes |\n|---|---|---|---|");
    let mut families: Vec<&str> = vec![];
    rows.iter().for_each(|r| if !families.contains(&r.family) { families.push(r.family) });
    for family in families {
        let of: Vec<&Row> = rows.iter().filter(|r| r.family == family).collect();
        let plants: Vec<bool> = of.iter().flat_map(|r| r.plants.iter().map(|p| p.1)).collect();
        let alarms: usize = of.iter().flat_map(|r| r.alarms.values()).sum();
        let _ = writeln!(out, "| {family} | {}/{} | {alarms} | {} |", plants.iter().filter(|p| **p).count(), plants.len(), of.iter().map(|r| r.notes).sum::<usize>());
    }
    out
}
