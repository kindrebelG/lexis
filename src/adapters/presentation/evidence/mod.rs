//! The evidence document: one diagnosis as a versioned, self-contained JSON
//! snapshot. The command line, the MCP server, the text report and snapshot
//! comparison all read this and nothing else, so they cannot disagree.
//!
//! It holds no times, no absolute paths and nothing about the host: the same
//! source gives the same bytes.

pub mod compare;
pub mod comparison;
pub mod html;
pub mod text;
pub mod view;

use crate::core::contexts;
use crate::core::corpus::Corpus;
use crate::core::diagnosis::checks::{self, Level};
use crate::core::diagnosis::duties;
use crate::core::diagnosis::grouping::Answer;
use crate::core::diagnosis::layout::Follows;
use crate::core::diagnosis::support::Support;
use crate::core::diagnosis::{stability, Diagnosis, Examined, Strength};
use crate::core::fingerprint::fingerprint;
use crate::core::vocabulary::dictionary::Layer;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Changes when the same source may be read differently. 1: the study's
/// version. 2: comments and strings can no longer hide code, module aliases
/// are left out, and nothing outside the directory counts. 3: more ways to
/// name a module are recognised. 4: the vocabulary shared with `lexis audit`:
/// what many types are named after counts as business, some words changed
/// their category (`buffer`, `byte`, `gpu`), and test directories are left out
/// however they are capitalised.
///
/// To be raised with every change to the dictionary, the corpus or the
/// reading, also when it is made for another command.
pub const RULES: u32 = 4;

/// The builds from e16c85e to c967214 had changed the reading and still wrote
/// 3, so a 3 does not say how a snapshot was read. (`check` was compared at
/// b3ea2c9 and ecad07a: both read alike, and unlike cd36434.)
pub const AMBIGUOUS_RULES: u32 = 3;

fn first_rules() -> u32 {
    1
}

/// Changes when a field changes its meaning or goes away.
pub const SCHEMA: &str = "lexis.evidence/1";

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Evidence {
    pub schema: String,
    pub version: String,
    pub name: String,
    pub reading: Reading,
    pub verdict: Verdict,
    /// The business words most files share or repeat, whatever the verdict.
    pub vocabulary: Vec<String>,
    pub contexts: Vec<Context>,
    /// Files in no context: they say too little or stand alone.
    pub ungrouped: Vec<String>,
    pub layout: Layout,
    pub checks: Vec<Check>,
    pub limits: Vec<String>,
}

/// What was read, and what was left out on purpose.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Reading {
    pub files: usize,
    /// Listed but not read: generated, minified or unreadable.
    pub skipped: usize,
    pub grouped: usize,
    pub lines: u64,
    pub languages: BTreeMap<String, usize>,
    /// See `RULES`. Snapshots without it are from the first version.
    #[serde(default = "first_rules")]
    pub rules: u32,
    pub used: String,
    pub left_out: String,
    /// Whether a `.lexis.dict` of the repository took part.
    pub dictionary: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Verdict {
    /// `candidates`, `one-vocabulary` or `too-little`.
    pub answer: String,
    /// Of the weakest business context; `none` when nothing is proposed.
    pub confidence: String,
    pub reason: String,
    /// Share of files that said enough to be placed.
    pub coverage: f32,
    pub support: Option<Margin>,
    /// Business words in more than half of the files, which are left out of
    /// the comparison. A context with most of the files is hard to see.
    pub too_common: Vec<String>,
    /// Without an answer: the closest thing to a split, for a reader who
    /// knows there is one. Not supported, and never the basis of a check.
    pub leads: Vec<Lead>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Lead {
    pub name: String,
    pub files: usize,
    /// Its three first files by path.
    pub examples: Vec<String>,
}

/// How far groups stand apart, found and at best by chance.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Margin {
    pub margin: f32,
    pub margin_by_chance: f32,
    /// Share of links between similar files that stay inside a group, beyond
    /// what group sizes explain.
    pub closure: f32,
    pub closure_by_chance: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Context {
    pub id: String,
    /// The words that set it apart. A label for people, not a proposal.
    pub name: String,
    /// `business`, or `technical` when it only shares machine words.
    pub kind: String,
    pub confidence: String,
    pub files: Vec<File>,
    pub words: Vec<Word>,
    pub responsibilities: Vec<Responsibility>,
    /// Against the most similar other context.
    pub boundary: Boundary,
    /// How often its files stayed together when others were left out.
    pub stability: f32,
    pub directories: Vec<Share>,
    /// Business words that are usual here and in other contexts as well.
    pub shared: Vec<Shared>,
    pub counterevidence: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct File {
    pub path: String,
    /// How often it stayed with this context.
    pub settled: f32,
    /// Changes when the words of the file do; recognises a moved file.
    pub words: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Word {
    pub word: String,
    /// Files of this context that use it, and files of all others.
    pub here: usize,
    pub elsewhere: usize,
}

/// Read from function names only.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Responsibility {
    pub duty: String,
    pub functions: usize,
    /// `path:line` of one of them.
    pub example: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Boundary {
    pub neighbour: String,
    #[serde(flatten)]
    pub margin: Margin,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Share {
    pub directory: String,
    /// Files of this context in it, and files in it altogether.
    pub files: usize,
    pub of: usize,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Shared {
    pub word: String,
    pub contexts: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Layout {
    /// `contexts`, `partly`, `something-else` or `unknown`.
    pub follows: String,
    /// Adjusted Rand index of directories and contexts.
    pub agreement: Option<f32>,
    pub reading: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Check {
    pub id: String,
    pub kind: String,
    /// `review`, or `note` when an innocent explanation is at hand.
    pub level: String,
    /// 0 to 100, for ordering only.
    pub priority: u32,
    pub confidence: String,
    pub subject: Vec<String>,
    pub contexts: Vec<String>,
    pub claim: String,
    pub evidence: Vec<Finding>,
    pub counterevidence: Vec<String>,
    pub alternatives: Vec<String>,
    pub action: String,
    pub disconfirm: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Finding {
    pub text: String,
    /// `path:line`
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub at: Option<String>,
}

const LIMITS: &[&str] = &[
    "Words only: lexis does not parse, resolve calls or imports, or run anything. It does not know actual dependencies.",
    "A context here is a group of files that share words. It is a candidate for a bounded context, not one.",
    "Files that use the same words for different things look like one context; files that use different words for one thing look like two.",
    "Responsibilities are read from function names, which may be wrong or outdated.",
    "Confidence is an ordering tuned on synthetic services, not a probability; it has not been validated on real repositories.",
];

pub fn publish(x: &Examined) -> Evidence {
    let d = &x.diagnosis;
    let g = &d.grouping;
    let c = &d.corpus;
    let mut languages = BTreeMap::new();
    c.files.iter().for_each(|f| *languages.entry(f.lang.to_string()).or_insert(0) += 1);
    let mut ungrouped: Vec<String> = match g.answer {
        Answer::Candidates => g.contexts.file_ctx.iter().zip(&d.paths).filter(|(k, _)| k.is_none()).map(|(_, p)| p.clone()).collect(),
        _ => vec![],
    };
    ungrouped.sort();
    Evidence {
        schema: SCHEMA.into(),
        version: env!("CARGO_PKG_VERSION").into(),
        name: x.name.clone(),
        reading: Reading {
            files: c.files.len(),
            skipped: c.skipped,
            grouped: g.contexts.file_ctx.iter().flatten().count(),
            lines: c.files.iter().map(|f| f.lines as u64).sum(),
            languages,
            rules: RULES,
            used: "words of identifiers in code".into(),
            left_out: "paths, the repository's name, comments, strings, imports and module qualifiers; files whose first comment says they are generated".into(),
            dictionary: x.hints,
        },
        verdict: verdict(d),
        vocabulary: c.names(&c.module_speaks(&c.modules[0], Layer::Domain, 12), 12),
        contexts: (0..g.contexts.contexts.len()).map(|k| context(d, k)).collect(),
        ungrouped,
        layout: layout(d),
        checks: d.checks.iter().map(check).collect(),
        limits: LIMITS.iter().map(|l| l.to_string()).collect(),
    }
}

/// Shares and margins at two decimals; never a negative zero.
fn round(x: f64) -> f32 {
    ((x * 100.0).round() / 100.0 + 0.0) as f32
}

fn id(context: usize) -> String {
    format!("C{}", context + 1)
}

fn strength(s: Strength) -> String {
    match s {
        Strength::Weak => "weak",
        Strength::Moderate => "moderate",
        Strength::Strong => "strong",
    }
    .into()
}

fn margin(s: &Support) -> Margin {
    Margin {
        margin: round(s.margin),
        margin_by_chance: round(s.margin_by_chance),
        closure: round(s.closure),
        closure_by_chance: round(s.closure_by_chance),
    }
}

fn verdict(d: &Diagnosis) -> Verdict {
    let g = &d.grouping;
    let percent = (g.coverage * 100.0).round();
    let business = || g.business.iter().zip(&d.strength).filter(|(b, _)| **b).map(|(_, s)| *s);
    let (answer, reason) = match g.answer {
        Answer::Candidates => (
            "candidates",
            format!("{} groups of files stand further apart in their words than groups found after dealing the same words at random.", g.contexts.contexts.len()),
        ),
        Answer::OneVocabulary => (
            "one-vocabulary",
            "No boundary is better supported than chance. This may be one context, or several that share their words; words cannot tell which.".into(),
        ),
        Answer::TooLittle => (
            "too-little",
            format!("Only {percent}% of the files use enough telling business or technical words to be compared, or no group speaks of a business."),
        ),
    };
    Verdict {
        answer: answer.into(),
        confidence: business().min().map_or("none".into(), strength),
        reason,
        coverage: round(g.coverage),
        support: g.support.as_ref().map(margin),
        too_common: g.too_common.iter().take(8).map(|&t| d.corpus.vocab.terms[t as usize].clone()).collect(),
        leads: g.leads.contexts.iter().map(|k| lead(d, k)).take(12).collect(),
    }
}

fn lead(d: &Diagnosis, k: &contexts::Context) -> Lead {
    let mut examples: Vec<String> = k.files.iter().map(|&f| d.paths[f].clone()).collect();
    examples.sort();
    examples.truncate(3);
    Lead { name: d.corpus.names(&k.label, 3).join(" · "), files: k.files.len(), examples }
}

fn context(d: &Diagnosis, k: usize) -> Context {
    let (c, g) = (&d.corpus, &d.grouping);
    let own = &g.contexts.contexts[k];
    let uses = |f: usize, t: u32| c.files[f].terms.binary_search_by_key(&t, |x| x.0).is_ok();
    let share = |k: usize, t: u32| {
        let files = &g.contexts.contexts[k].files;
        files.iter().filter(|&&f| uses(f, t)).count() as f32 / files.len() as f32
    };
    let words: Vec<Word> = own
        .label
        .iter()
        .take(8)
        .map(|&(t, _)| {
            let here = own.files.iter().filter(|&&f| uses(f, t)).count();
            Word { word: c.vocab.terms[t as usize].clone(), here, elsewhere: c.vocab.df[t as usize] as usize - here }
        })
        .collect();
    let mut shared: Vec<(f32, Shared)> = (0..c.vocab.len() as u32)
        .filter(|&t| c.vocab.layer[t as usize] == Layer::Domain && share(k, t) >= 0.4)
        .map(|t| (share(k, t), t, (0..g.contexts.contexts.len()).filter(|&o| o != k && share(o, t) >= 0.4).map(id).collect::<Vec<_>>()))
        .filter(|x| !x.2.is_empty())
        .map(|(s, t, contexts)| (s, Shared { word: c.vocab.terms[t as usize].clone(), contexts }))
        .collect();
    shared.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.word.cmp(&b.1.word)));
    let shared: Vec<Shared> = shared.into_iter().map(|x| x.1).take(8).collect();

    let mut files: Vec<File> = own
        .files
        .iter()
        .map(|&f| File { path: d.paths[f].clone(), settled: round(g.settled[f].unwrap_or(0.0) as f64), words: words_of(c, f) })
        .collect();
    files.sort_by(|a, b| a.path.cmp(&b.path));
    let mut directories: Vec<Share> = d
        .layout
        .directories
        .iter()
        .filter(|x| x.count(k) > 0)
        .map(|x| Share { directory: checks::shown(&x.path), files: x.count(k), of: x.files.len() })
        .collect();
    directories.sort_by(|a, b| b.files.cmp(&a.files).then_with(|| a.directory.cmp(&b.directory)));

    let duties = duties::of(c, &own.files);
    let mut counterevidence = checks::refusals(c, g, k);
    if !shared.is_empty() {
        let list: Vec<String> = shared.iter().take(4).map(|s| format!("`{}` ({})", s.word, s.contexts.join(", "))).collect();
        counterevidence.push(format!("shares usual words with other contexts: {}", list.join(", ")));
    }
    let restless = files.iter().filter(|f| f.settled < 0.75).count();
    if restless > 0 {
        counterevidence.push(format!("{restless} of {} files change groups when others are left out", files.len()));
    }
    if duties.is_empty() {
        counterevidence.push("no function names with a business word were found, so its responsibilities are unknown".into());
    }
    if counterevidence.is_empty() {
        counterevidence.push("looked for a finer split, shared words and restless files, and found none".into());
    }
    let boundary = &g.boundaries[k];
    Context {
        id: id(k),
        name: checks::name(c, g, k),
        kind: if g.business[k] { "business" } else { "technical" }.into(),
        confidence: strength(d.strength[k]),
        words,
        responsibilities: duties
            .into_iter()
            .take(8)
            .map(|x| Responsibility {
                duty: format!("{} {}", x.verb, x.object),
                functions: x.places.len(),
                example: x.places.iter().map(|&(f, line)| (&d.paths[f], line)).min().map(|(p, line)| format!("{p}:{line}")).expect("a duty has a place"),
            })
            .collect(),
        boundary: Boundary { neighbour: id(boundary.neighbour), margin: margin(&boundary.support) },
        stability: round(stability(g, k) as f64),
        files,
        directories,
        shared,
        counterevidence,
    }
}

/// A short name for everything a file says.
fn words_of(c: &Corpus, file: usize) -> String {
    let mut words: Vec<String> = c.files[file].terms.iter().map(|&(t, w)| format!("{} {w}", c.vocab.terms[t as usize])).collect();
    words.sort();
    format!("{:016x}", fingerprint(&words.join("\n")))
}

fn layout(d: &Diagnosis) -> Layout {
    let (follows, reading) = match d.layout.follows {
        Follows::Contexts => ("contexts", "Directories and candidate contexts are mostly the same partition."),
        Follows::Partly => ("partly", "Some directories match a candidate context, others do not."),
        Follows::SomethingElse => (
            "something-else",
            "Directories cut across the candidate contexts, as technical layers, teams or deployment units do. That is a choice, not a fault, so files are not checked against directories.",
        ),
        Follows::Unknown => ("unknown", "There is nothing to compare: one directory, or no candidate contexts."),
    };
    let agreement = d.layout.agreement.filter(|_| d.layout.follows != Follows::Unknown).map(round);
    Layout { follows: follows.into(), agreement, reading: reading.into() }
}

fn check(k: &checks::Check) -> Check {
    Check {
        id: k.id.clone(),
        kind: k.kind.name().into(),
        level: match k.level {
            Level::Review => "review",
            Level::Note => "note",
        }
        .into(),
        priority: k.priority,
        confidence: strength(k.confidence),
        subject: k.subject.clone(),
        contexts: k.contexts.iter().map(|&k| id(k)).collect(),
        claim: k.claim.clone(),
        evidence: k.evidence.iter().map(|e| Finding { text: e.text.clone(), at: e.at.as_ref().map(|(p, line)| format!("{p}:{line}")) }).collect(),
        counterevidence: k.counterevidence.clone(),
        alternatives: k.alternatives.clone(),
        action: k.action.clone(),
        disconfirm: k.disconfirm.clone(),
    }
}
