//! Where the words and the layout disagree: a file among strangers, one
//! context in several places, several contexts in one.

use super::checks::{plain, quoted, refusals, shown, Draft, Evidence, Kind, Level, Scene};
use super::layout::{common, Directory};

/// A directory belongs to a context that has this share of it.
const LED: f32 = 0.6;
/// A file is only called misplaced when it stays with its context this often.
const SETTLED: f32 = 0.75;
/// Below this share of words from its own context, a file speaks both.
const ONE_SIDED: f32 = 0.7;

pub(super) fn checks(s: &Scene) -> Vec<Draft> {
    let files = (0..s.paths.len()).filter_map(|f| s.misplaced(f));
    let splits = (0..s.grouping.contexts.contexts.len()).filter_map(|k| s.split(k));
    let mixed = s.layout.directories.iter().filter_map(|d| s.mixed_directory(d));
    files.chain(splits).chain(mixed).collect()
}

impl Scene<'_> {
    fn sets_apart(&self, context: usize, term: u32) -> bool {
        self.grouping.contexts.contexts[context].label.iter().any(|l| l.0 == term)
    }

    fn is_led_by(&self, d: &Directory, context: usize) -> bool {
        d.count(context) >= 2 && d.leader().is_some_and(|(k, share)| k == context && share >= LED)
    }

    /// The directories a context has made its own.
    fn homes(&self, context: usize) -> Vec<&Directory> {
        self.layout.directories.iter().filter(|d| self.is_led_by(d, context)).collect()
    }

    /// A file that speaks like one context in the directory of another.
    fn misplaced(&self, file: usize) -> Option<Draft> {
        let own = self.grouping.contexts.file_ctx[file]?;
        let here = &self.layout.directories[self.layout.home[file]];
        let host = here.leader()?.0;
        if host == own || !self.is_led_by(here, host) {
            return None;
        }
        let home = self.homes(own).into_iter().max_by(|a, b| a.count(own).cmp(&b.count(own)).then(b.path.cmp(&a.path)))?;
        let settled = self.grouping.settled[file].filter(|s| *s >= SETTLED)?;
        let (own_words, own_weight) = self.speaks(file, |t| self.sets_apart(own, t));
        let (host_words, host_weight) = self.speaks(file, |t| self.sets_apart(host, t));
        let one_sided = own_weight / (own_weight + host_weight).max(1e-6);
        let (place, own_name, host_name) = (shown(&here.path), self.name(own), self.name(host));
        let mut evidence = vec![
            plain(format!("speaks of {own_words} ({own_name}), weight {own_weight:.0}")),
            plain(format!("{} of the {} grouped files in {place} belong to {host_name}", here.count(host), here.placed())),
        ];
        evidence.extend(self.declarations(file, |t| self.sets_apart(own, t)));
        Some(Draft {
            kind: Kind::MisplacedFile,
            level: if one_sided >= ONE_SIDED { Level::Review } else { Level::Note },
            confidence: self.strength[own].min(self.strength[host]),
            weight: one_sided,
            subject: vec![self.paths[file].clone()],
            contexts: vec![own, host],
            claim: format!("speaks like {own_name}, but lives in {place} with {host_name}"),
            evidence,
            counterevidence: vec![
                if host_weight > 0.0 {
                    format!("also speaks of {host_words} ({host_name}), weight {host_weight:.0}")
                } else {
                    format!("looked for words that set {host_name} apart and found none")
                },
                format!("left its group in {:.0}% of regroupings", (1.0 - settled) * 100.0),
            ],
            alternatives: [
                "It is the host context's own view of, or translation layer to, the other context.",
                "It is kept next to its only caller on purpose; lexis does not see calls.",
            ],
            action: format!("Move it to {}, or rename its concepts to the words of {place}.", shown(&home.path)),
            disconfirm: format!("List its callers and what it calls: if most are in {place}, leave it."),
        })
    }

    /// One context at home in several unrelated directories.
    fn split(&self, k: usize) -> Option<Draft> {
        let homes = self.homes(k);
        // A directory inside another of the same context is not a split.
        let nested = |d: &Directory| homes.iter().any(|o| o.path != d.path && o.holds(&d.path));
        let homes: Vec<&Directory> = homes.iter().copied().filter(|d| !nested(d)).collect();
        if homes.len() < 2 {
            return None;
        }
        let paths: Vec<&str> = homes.iter().map(|d| d.path.as_str()).collect();
        let places: Vec<String> = paths.iter().map(|p| shown(p)).collect();
        // Nor is it one when the context has the whole parent to itself.
        let parent = common(&paths);
        let under = self.layout.directories.iter().filter(|d| parent.is_empty() || d.path == parent || d.path.strip_prefix(&parent).is_some_and(|r| r.starts_with('/')));
        let (ours, all) = under.fold((0, 0), |(ours, all), d| (ours + d.count(k), all + d.placed()));
        if ours as f32 >= 0.8 * all as f32 {
            return None;
        }
        let context = &self.grouping.contexts.contexts[k];
        let everywhere = |t: u32| homes.iter().all(|d| d.files.iter().any(|&f| self.uses(f, t)));
        let shared: Vec<(u32, f32)> = context.label.iter().copied().filter(|l| self.is_business(l.0) && everywhere(l.0)).collect();
        let mut counterevidence: Vec<String> = homes
            .iter()
            .map(|d| (d, self.only_in(k, d, &homes)))
            .filter(|(_, own)| !own.is_empty())
            .map(|(d, own)| format!("only {} speaks of {}", shown(&d.path), quoted(&own)))
            .collect();
        if counterevidence.is_empty() {
            counterevidence.push("looked for words that only one of the directories uses and found none".into());
        }
        counterevidence.extend(refusals(self.corpus, self.grouping, k));
        let held: usize = homes.iter().map(|d| d.count(k)).sum();
        let mut evidence = vec![plain(format!("all of them speak of {}", quoted(&self.corpus.names(&shared, 5))))];
        evidence.extend(homes.iter().map(|d| plain(format!("{}: {} of {} files", shown(&d.path), d.count(k), d.files.len()))));
        Some(Draft {
            kind: Kind::SplitContext,
            level: Level::Review,
            confidence: self.strength[k],
            weight: 0.8 * held as f32 / context.files.len() as f32,
            contexts: vec![k],
            claim: format!("{} is spread over {}", self.name(k), places.join(" and ")),
            evidence,
            counterevidence,
            alternatives: [
                "They are different contexts that use the same words for different things; words alone cannot tell.",
                "They are parts of one context that are deployed, owned or released apart.",
            ],
            action: format!("Decide whether these are one context. If so, bring them under one directory in {}; if not, give their concepts different names.", shown(&parent)),
            disconfirm: format!("Ask the owners of each directory to define {}: different definitions mean different contexts.", quoted(&self.corpus.names(&shared, 1))),
            subject: places,
        })
    }

    /// Business words that many of a context's files in one directory use and
    /// none of its files in the others.
    fn only_in(&self, context: usize, directory: &Directory, among: &[&Directory]) -> Vec<String> {
        let ours = |d: &Directory| d.files.iter().copied().filter(|&f| self.in_context(f, context)).collect::<Vec<_>>();
        let here = ours(directory);
        let elsewhere: Vec<usize> = among.iter().filter(|d| d.path != directory.path).flat_map(|d| ours(d)).collect();
        let mut found: Vec<(u32, f32)> = (0..self.corpus.vocab.len() as u32)
            .filter(|&t| self.is_business(t) && !elsewhere.iter().any(|&f| self.uses(f, t)))
            .map(|t| (t, here.iter().filter(|&&f| self.uses(f, t)).count() as f32))
            .filter(|x| x.1 >= 2.0 && x.1 >= 0.4 * here.len() as f32)
            .collect();
        found.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        self.corpus.names(&found, 4)
    }

    /// Several contexts side by side in one directory of a layout that
    /// otherwise follows contexts.
    fn mixed_directory(&self, d: &Directory) -> Option<Draft> {
        let placed = d.placed();
        let strong: Vec<(usize, usize)> = d.contexts.iter().copied().filter(|c| c.1 >= 2 && c.1 * 4 >= placed).collect();
        if strong.len() < 2 {
            return None;
        }
        let contexts: Vec<usize> = strong.iter().map(|c| c.0).collect();
        let usual = |k: usize, t: u32| {
            let ours = d.files.iter().filter(|&&f| self.in_context(f, k));
            let (with, all) = ours.fold((0, 0), |(with, all), &f| (with + usize::from(self.uses(f, t)), all + 1));
            2 * with >= all
        };
        let terms = 0..self.corpus.vocab.len() as u32;
        let shared: Vec<(u32, f32)> = terms.filter(|&t| self.is_business(t) && contexts.iter().all(|&k| usual(k, t))).map(|t| (t, 1.0)).collect();
        let elsewhere = contexts.iter().any(|&k| self.grouping.contexts.contexts[k].files.len() > d.count(k) + 1);
        let place = shown(&d.path);
        Some(Draft {
            kind: Kind::MixedDirectory,
            level: Level::Review,
            confidence: contexts.iter().map(|&k| self.strength[k]).min()?,
            weight: 1.6 * strong[1..].iter().map(|c| c.1).sum::<usize>() as f32 / placed as f32,
            subject: vec![place.clone()],
            claim: format!("{place} holds {} contexts: {}", contexts.len(), contexts.iter().map(|&k| self.name(k)).collect::<Vec<_>>().join(" / ")),
            evidence: strong
                .iter()
                .map(|&(k, n)| Evidence {
                    text: format!("{n} of {placed} grouped files speak of {}, e.g.", self.name(k)),
                    at: d.files.iter().find(|&&f| self.in_context(f, k)).map(|&f| (self.paths[f].clone(), 1)),
                })
                .collect(),
            counterevidence: vec![
                if shared.is_empty() {
                    "looked for business words common to both sides and found none".into()
                } else {
                    format!("they share {}", quoted(&self.corpus.names(&shared, 4)))
                },
                if elsewhere { "at least one of them also has files elsewhere".into() } else { "neither has files elsewhere".into() },
            ],
            alternatives: [
                "They are two sides of one context that an expert would not separate.",
                "The directory is an application or composition layer that is meant to touch several contexts.",
            ],
            action: format!("Give each its own directory inside {place}."),
            disconfirm: format!("Look at the last ten changes to {place}: if most touch files of both groups together, keep it whole."),
            contexts,
        })
    }
}
