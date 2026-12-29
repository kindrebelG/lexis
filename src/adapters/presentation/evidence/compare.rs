//! What changed between two evidence documents: did a check go away, did a
//! new one come, did a context gain or lose files? Membership is compared
//! file by file; numbers are rounded for reading only.

use super::{Check, Context, Evidence, AMBIGUOUS_RULES};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Debug, PartialEq)]
pub struct Changes {
    pub schema: String,
    pub view: &'static str,
    pub before: String,
    pub after: String,
    /// Differences below may come from these, not from the source.
    pub caveats: Vec<String>,
    /// Nothing below: the same files in the same contexts and places, and the
    /// same checks at the same level, all with the same confidence.
    pub same: bool,
    pub answer: [String; 2],
    pub agreement_with_layout: [Option<f32>; 2],
    pub resolved: Vec<Line>,
    pub introduced: Vec<Line>,
    pub remaining: Vec<Line>,
    /// Of the remaining checks, those whose level or confidence changed.
    pub reassessed: Vec<Reassessed>,
    pub contexts: Vec<Match>,
    pub gone: Vec<String>,
    pub appeared: Vec<String>,
    /// Files with the same words at another path.
    pub moved: Vec<[String; 2]>,
    /// Files now grouped with another context.
    pub regrouped: Vec<Regrouped>,
    /// Files that now are, or no longer are, in no context.
    pub now_ungrouped: Vec<String>,
    pub no_longer_ungrouped: Vec<String>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Reassessed {
    pub id: String,
    pub level: [String; 2],
    pub confidence: [String; 2],
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Line {
    pub id: String,
    pub level: String,
    pub claim: String,
}

/// A context found in both documents.
#[derive(Serialize, Debug, PartialEq)]
pub struct Match {
    pub before: String,
    pub after: String,
    pub name: [String; 2],
    pub confidence: [String; 2],
    pub files: [usize; 2],
    /// Share of their files that are in both, rounded down: 1 is all.
    pub overlap: f32,
    /// Files only in the later and only in the earlier one, after moves.
    pub gained: Vec<String>,
    pub lost: Vec<String>,
}

impl Match {
    fn same(&self) -> bool {
        self.gained.is_empty() && self.lost.is_empty() && self.confidence[0] == self.confidence[1]
    }
}

#[derive(Serialize, Debug, PartialEq)]
pub struct Regrouped {
    pub path: String,
    pub before: String,
    pub after: String,
}

/// Contexts with less in common than this are different ones.
const SAME: f32 = 0.5;

pub fn compare(before: &Evidence, after: &Evidence) -> Changes {
    let moved = moved(before, after);
    let now: BTreeMap<&str, &str> = moved.iter().map(|m| (m[0].as_str(), m[1].as_str())).collect();
    let old_files = |k: &Context| k.files.iter().map(|f| now.get(f.path.as_str()).map_or_else(|| f.path.clone(), |p| p.to_string())).collect::<BTreeSet<_>>();
    let new_files = |k: &Context| k.files.iter().map(|f| f.path.clone()).collect::<BTreeSet<_>>();

    let home: BTreeMap<String, usize> = after.contexts.iter().enumerate().flat_map(|(a, k)| new_files(k).into_iter().map(move |p| (p, a))).collect();
    let mut both: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    for (b, k) in before.contexts.iter().enumerate() {
        old_files(k).iter().filter_map(|p| home.get(p)).for_each(|&a| *both.entry((b, a)).or_insert(0) += 1);
    }
    // Best overlaps first; every context is matched once.
    let size = |k: &Context| k.files.len();
    let mut pairs: Vec<(f32, usize, usize)> =
        both.into_iter().map(|((b, a), n)| (2.0 * n as f32 / (size(&before.contexts[b]) + size(&after.contexts[a])) as f32, b, a)).collect();
    pairs.sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));
    let mut same: BTreeMap<usize, (usize, f32)> = BTreeMap::new();
    for (overlap, b, a) in pairs {
        if overlap >= SAME && !same.contains_key(&b) && !same.values().any(|m| m.0 == a) {
            same.insert(b, (a, overlap));
        }
    }

    let mut regrouped = vec![];
    for (b, k) in before.contexts.iter().enumerate() {
        for path in old_files(k) {
            if let Some(&a) = home.get(&path).filter(|a| same.get(&b).is_none_or(|m| m.0 != **a)) {
                regrouped.push(Regrouped { path, before: k.name.clone(), after: after.contexts[a].name.clone() });
            }
        }
    }
    regrouped.sort_by(|a, b| a.path.cmp(&b.path));

    let lines = |of: &[Check], other: &[Check], present: bool| -> Vec<Line> {
        of.iter()
            .filter(|c| other.iter().any(|o| o.id == c.id) == present)
            .map(|c| Line { id: c.id.clone(), level: c.level.clone(), claim: c.claim.clone() })
            .collect()
    };
    let names = |of: &[Context], keep: &dyn Fn(usize) -> bool| of.iter().enumerate().filter(|(i, _)| keep(*i)).map(|(_, k)| k.name.clone()).collect::<Vec<_>>();
    let changes = Changes {
        schema: "lexis.changes/2".into(),
        view: "changes",
        before: before.name.clone(),
        after: after.name.clone(),
        caveats: caveats(before, after),
        same: false,
        answer: [before.verdict.answer.clone(), after.verdict.answer.clone()],
        agreement_with_layout: [before.layout.agreement, after.layout.agreement],
        resolved: lines(&before.checks, &after.checks, false),
        introduced: lines(&after.checks, &before.checks, false),
        remaining: lines(&after.checks, &before.checks, true),
        reassessed: after
            .checks
            .iter()
            .filter_map(|c| Some((before.checks.iter().find(|o| o.id == c.id)?, c)))
            .filter(|(o, c)| (&o.level, &o.confidence) != (&c.level, &c.confidence))
            .map(|(o, c)| Reassessed {
                id: c.id.clone(),
                level: [o.level.clone(), c.level.clone()],
                confidence: [o.confidence.clone(), c.confidence.clone()],
            })
            .collect(),
        gone: names(&before.contexts, &|b| !same.contains_key(&b)),
        appeared: names(&after.contexts, &|a| !same.values().any(|m| m.0 == a)),
        contexts: same
            .iter()
            .map(|(&b, &(a, overlap))| {
                let (x, y) = (&before.contexts[b], &after.contexts[a]);
                let (old, new) = (old_files(x), new_files(y));
                Match {
                    before: x.id.clone(),
                    after: y.id.clone(),
                    name: [x.name.clone(), y.name.clone()],
                    confidence: [x.confidence.clone(), y.confidence.clone()],
                    files: [x.files.len(), y.files.len()],
                    overlap: (overlap * 100.0).floor() / 100.0,
                    gained: new.difference(&old).cloned().collect(),
                    lost: old.difference(&new).cloned().collect(),
                }
            })
            .collect(),
        now_ungrouped: only(&after.ungrouped, &before.ungrouped),
        no_longer_ungrouped: only(&before.ungrouped, &after.ungrouped),
        moved,
        regrouped,
    };
    let same = changes.answer[0] == changes.answer[1]
        && [changes.resolved.len(), changes.introduced.len(), changes.reassessed.len(), changes.gone.len(), changes.appeared.len()].iter().all(|n| *n == 0)
        && [changes.moved.len(), changes.regrouped.len(), changes.now_ungrouped.len(), changes.no_longer_ungrouped.len()].iter().all(|n| *n == 0)
        && changes.contexts.iter().all(Match::same);
    Changes { same, ..changes }
}

/// What is in one list and not in the other.
fn only(these: &[String], those: &[String]) -> Vec<String> {
    let those: BTreeSet<&String> = those.iter().collect();
    these.iter().filter(|p| !those.contains(p)).cloned().collect()
}

/// Files that left one path and, with the same words, appeared at another.
/// Only when there is no doubt which went where.
fn moved(before: &Evidence, after: &Evidence) -> Vec<[String; 2]> {
    let files = |e: &Evidence| e.contexts.iter().flat_map(|k| &k.files).map(|f| (f.path.clone(), f.words.clone())).collect::<BTreeMap<_, _>>();
    let (old, new) = (files(before), files(after));
    let only = |x: &BTreeMap<String, String>, y: &BTreeMap<String, String>| {
        let mut by_words: BTreeMap<String, Vec<String>> = BTreeMap::new();
        x.iter().filter(|(p, _)| !y.contains_key(*p)).for_each(|(p, w)| by_words.entry(w.clone()).or_default().push(p.clone()));
        by_words
    };
    let (left, came) = (only(&old, &new), only(&new, &old));
    let mut out: Vec<[String; 2]> = left
        .iter()
        .filter_map(|(words, from)| match (&from[..], &came.get(words)?[..]) {
            ([from], [to]) => Some([from.clone(), to.clone()]),
            _ => None,
        })
        .collect();
    out.sort();
    out
}

fn caveats(before: &Evidence, after: &Evidence) -> Vec<String> {
    let mut out = vec![];
    if before.version != after.version {
        out.push(format!("made by different versions of lexis ({} and {})", before.version, after.version));
    }
    if before.reading.rules != after.reading.rules {
        out.push(format!("read by different rules ({} and {}): make both snapshots again", before.reading.rules, after.reading.rules));
    } else if before.reading.rules == AMBIGUOUS_RULES {
        out.push(format!("both say rules {AMBIGUOUS_RULES}, which two versions with different readings wrote: make both snapshots again"));
    }
    if before.reading.dictionary != after.reading.dictionary {
        out.push("only one of them was read with a `.lexis.dict`".into());
    }
    if before.name != after.name {
        out.push(format!("different names, {} and {}: make sure they are the same repository", before.name, after.name));
    }
    out
}
