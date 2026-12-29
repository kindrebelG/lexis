//! What a check is, and what every check looks at. Each check carries what
//! speaks for it, what speaks against it, innocent explanations, one thing to
//! do and one thing that would prove it wrong. None of them knows what the
//! code does or depends on.

use super::grouping::Grouping;
use super::layout::{Follows, Layout};
use super::{placement, tangle, Strength};
use crate::core::corpus::Corpus;
use crate::core::fingerprint::fingerprint;
use crate::core::vocabulary::dictionary::Layer;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    MisplacedFile,
    SplitContext,
    MixedDirectory,
    MixedConcerns,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Kind::MisplacedFile => "misplaced-file",
            Kind::SplitContext => "split-context",
            Kind::MixedDirectory => "mixed-directory",
            Kind::MixedConcerns => "mixed-concerns",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Worth somebody's time.
    Review,
    /// True as far as words go, but an innocent explanation is at hand.
    Note,
}

/// Something found, with the place to look when there is one.
pub struct Evidence {
    pub text: String,
    /// (path, line)
    pub at: Option<(String, u32)>,
}

pub struct Check {
    /// Stays the same as long as kind and subject do.
    pub id: String,
    pub kind: Kind,
    pub level: Level,
    /// 0 to 100, for ordering only.
    pub priority: u32,
    pub confidence: Strength,
    /// The files or directories it is about.
    pub subject: Vec<String>,
    /// The contexts involved, the main one first.
    pub contexts: Vec<usize>,
    pub claim: String,
    pub evidence: Vec<Evidence>,
    pub counterevidence: Vec<String>,
    pub alternatives: Vec<String>,
    pub action: String,
    /// What to look at to prove the check wrong.
    pub disconfirm: String,
}

/// What the checks look at.
pub struct Scene<'a> {
    pub corpus: &'a Corpus,
    pub paths: &'a [String],
    pub grouping: &'a Grouping,
    pub layout: &'a Layout,
    pub strength: &'a [Strength],
    /// Words that name a place where infrastructure is expected.
    pub roles: &'a [&'a str],
}

pub fn run(s: &Scene) -> Vec<Check> {
    let mut out: Vec<Draft> = vec![];
    // A layout that follows something else is a choice, not a list of faults.
    if matches!(s.layout.follows, Follows::Contexts | Follows::Partly) {
        out.extend(placement::checks(s));
    }
    out.extend(tangle::checks(s));
    let mut out: Vec<Check> = out.into_iter().map(Draft::finish).collect();
    out.sort_by(|a, b| a.level.cmp(&b.level).then(b.priority.cmp(&a.priority)).then_with(|| (a.kind, &a.subject).cmp(&(b.kind, &b.subject))));
    out
}

pub(super) struct Draft {
    pub kind: Kind,
    pub level: Level,
    pub confidence: Strength,
    /// 0 to 1: how lopsided the evidence is.
    pub weight: f32,
    pub subject: Vec<String>,
    pub contexts: Vec<usize>,
    pub claim: String,
    pub evidence: Vec<Evidence>,
    pub counterevidence: Vec<String>,
    pub alternatives: [&'static str; 2],
    pub action: String,
    pub disconfirm: String,
}

impl Draft {
    fn finish(mut self) -> Check {
        // A check cannot be surer than the contexts it is about.
        if self.level == Level::Review && self.confidence == Strength::Weak {
            self.level = Level::Note;
            self.counterevidence.insert(0, "the context itself is only weakly supported".into());
        }
        Check {
            id: format!("{}-{:08x}", self.kind.name(), fingerprint(&self.subject.join("\n")) as u32),
            kind: self.kind,
            level: self.level,
            priority: (100.0 * self.weight.clamp(0.0, 1.0) * self.confidence.factor()).round() as u32,
            confidence: self.confidence,
            subject: self.subject,
            contexts: self.contexts,
            claim: self.claim,
            evidence: self.evidence,
            counterevidence: self.counterevidence,
            alternatives: self.alternatives.map(String::from).to_vec(),
            action: self.action,
            disconfirm: self.disconfirm,
        }
    }
}

/// Declared names come from the scanned text and can be of any length.
pub(super) fn short(name: &str) -> String {
    name.chars().take(60).collect()
}

pub(super) fn plain(text: String) -> Evidence {
    Evidence { text, at: None }
}

pub(super) fn quoted(words: &[String]) -> String {
    words.iter().map(|w| format!("`{w}`")).collect::<Vec<_>>().join(", ")
}

/// A directory as people write it.
pub fn shown(path: &str) -> String {
    if path.is_empty() { "./".into() } else { format!("{path}/") }
}

impl Scene<'_> {
    pub(super) fn name(&self, context: usize) -> String {
        name(self.corpus, self.grouping, context)
    }

    pub(super) fn in_context(&self, file: usize, context: usize) -> bool {
        self.grouping.contexts.file_ctx[file] == Some(context)
    }

    pub(super) fn uses(&self, file: usize, term: u32) -> bool {
        self.corpus.files[file].uses(term)
    }

    pub(super) fn is_business(&self, term: u32) -> bool {
        self.corpus.vocab.layer[term as usize] == Layer::Domain
    }

    /// The heaviest words of a file among some, and the weight of all those.
    pub(super) fn speaks(&self, file: usize, among: impl Fn(u32) -> bool) -> (String, f32) {
        let words = self.corpus.files[file].heaviest(among);
        (quoted(&self.corpus.names(&words, 4)), words.iter().map(|w| w.1).sum())
    }

    /// The declarations in which a file speaks most of some words.
    pub(super) fn declarations(&self, file: usize, among: impl Fn(u32) -> bool) -> impl Iterator<Item = Evidence> {
        let segments = self.corpus.files[file].segments.iter();
        let mut found: Vec<(f32, &str, u32)> = segments.map(|s| (s.weight_of(&among), s.name.as_str(), s.line)).filter(|x| x.0 > 0.0).collect();
        found.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.2.cmp(&b.2)));
        found.truncate(3);
        let path = &self.paths[file];
        found.into_iter().map(|(_, name, line)| Evidence { text: format!("`{}`", short(name)), at: Some((path.clone(), line)) }).collect::<Vec<_>>().into_iter()
    }
}

/// A context's name: the words that set it apart most.
pub fn name(c: &Corpus, g: &Grouping, context: usize) -> String {
    c.names(&g.contexts.contexts[context].label, 3).join(" · ")
}

/// Splits of a context that chance explained as well.
pub fn refusals(c: &Corpus, g: &Grouping, context: usize) -> Vec<String> {
    let words = |half: &Vec<u32>| half.iter().map(|&t| c.vocab.terms[t as usize].as_str()).collect::<Vec<_>>().join(" · ");
    let of = g.refused.iter().filter(|r| r.context == context).take(3);
    of.map(|r| format!("could also be two groups, {} and {}, but chance separates words as well", words(&r.halves[0]), words(&r.halves[1]))).collect()
}
