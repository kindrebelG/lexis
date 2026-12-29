//! Vocabulary classification: language keyword, stopword, generic construct,
//! a specific technical category, or domain.

use crate::core::vocabulary::grades::{self, Grades};
use crate::core::vocabulary::commonness::Background;
use crate::core::vocabulary::words::{alpha_runs, parts, singular, verb_bases};
use std::collections::{HashMap, HashSet};

/// A machine matter a file can be concerned with.
pub struct Matter {
    pub category: &'static str,
    /// What people call it.
    pub label: &'static str,
    /// Words that can hardly mean anything else. `request`, `commit` and
    /// `bucket` have too many lives to prove a matter alone.
    pub proofs: &'static [&'static str],
    /// Does a name such as `saveToStorage` show that it is dealt with? A
    /// `password` may be data like any other, whatever is done to it.
    pub acts: bool,
    /// Do these words in an import name a library for it? `http` may be anything's.
    pub libraries: bool,
    /// Libraries that do nothing else: to bring one in is to deal with it.
    pub drivers: &'static [&'static str],
}

impl Matter {
    /// Does a name have a word of it that can hardly mean anything else?
    pub fn proved_by(&self, name: &str) -> bool {
        parts(name).iter().any(|p| self.proofs.contains(&p.as_str()))
    }
}

/// The reference word lists a dictionary is compiled from.
pub struct WordLists {
    /// `[category]` sections of technical words; the first listing wins.
    pub technical: &'static str,
    /// Glue words, in the same format.
    pub generic: &'static str,
    /// Words that are always business language.
    pub business: &'static str,
    /// How common each word is in library code (see `commonness`).
    pub commonness: &'static str,
    pub english: &'static str,
    pub stopwords: &'static str,
    pub abbreviations: &'static str,
    /// How near words are to the subject of a program (see `grades`).
    pub grades: &'static str,
    /// Words for computing on values: work, but none of a machine's.
    pub values: &'static str,
    /// Categories that count as glue rather than as a specific technology.
    pub glue: &'static [&'static str],
    /// Categories whose words a collection may claim as its own subject.
    pub claimable: &'static [&'static str],
    /// Words that name a place where a machine is dealt with.
    pub places: &'static [&'static str],
    /// Words for a place where drivers are expected.
    pub homes: &'static [&'static str],
    pub handles: &'static [&'static str],
    /// Machine matters that have nothing to do with each other.
    pub matters: &'static [Matter],
    /// Verbs that are a deed on their own, and those that need an object.
    pub deeds: (&'static [&'static str], &'static [&'static str]),
    /// Categories that mark infrastructure concerns.
    pub infrastructure: &'static [&'static str],
}

/// The three layers every meaningful word falls into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Layer {
    Domain,
    Generic,
    Technical,
}

impl Layer {
    pub const ALL: [Layer; 3] = [Layer::Domain, Layer::Generic, Layer::Technical];
    pub fn idx(self) -> usize {
        self as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Class {
    /// Word in category `cat` (an index into `Dict::categories`).
    Tech(u16),
    Domain,
}

#[derive(Clone)]
pub struct Dict {
    pub categories: Vec<String>,
    tech: HashMap<String, u16>,
    stop: HashSet<String>,
    abbrev: HashMap<String, String>,
    force_domain: HashSet<String>,
    background: Background,
    english: HashSet<&'static str>,
    /// Unknown words found in at least this many ppm of library files are
    /// treated as common programming vocabulary, not business.
    pub background_ppm: u32,
    pub grades: Grades,
    pub values: HashSet<&'static str>,
    /// A library-common word is rescued as domain when its rate across the
    /// repo's files is at least `keyness` × its library rate...
    pub keyness: f32,
    /// ...and it appears in at least this many files.
    pub keyness_min_files: u32,
    common_cat: u16,
    jargon_cat: u16,
    glue: &'static [&'static str],
    infrastructure: &'static [&'static str],
    pub places: &'static [&'static str],
    /// Words for a place where drivers are expected.
    pub homes: &'static [&'static str],
    pub handles: &'static [&'static str],
    claimable: &'static [&'static str],
    pub matters: &'static [Matter],
    pub deeds: (&'static [&'static str], &'static [&'static str]),
}

/// Default background cut-off, chosen by `lexis grade --sweep` (see eval/).
pub const DEFAULT_BACKGROUND_PPM: u32 = 4000;
/// Default repo-keyness multiplier, chosen by `lexis grade --repos`.
pub const DEFAULT_KEYNESS: f32 = 32.0;

impl Dict {
    pub fn compile(lists: &WordLists) -> Self {
        let mut d = Dict {
            categories: vec![],
            tech: HashMap::new(),
            stop: HashSet::new(),
            abbrev: HashMap::new(),
            force_domain: HashSet::new(),
            background: Background::parse(lists.commonness),
            english: lists.english.lines().filter(|l| !l.starts_with('#')).collect(),
            background_ppm: DEFAULT_BACKGROUND_PPM,
            grades: Grades::parse(lists.grades),
            values: lists.values.lines().filter(|l| !l.starts_with('#')).flat_map(str::split_whitespace).collect(),
            keyness: DEFAULT_KEYNESS,
            keyness_min_files: 3,
            common_cat: 0,
            jargon_cat: 0,
            glue: lists.glue,
            infrastructure: lists.infrastructure,
            claimable: lists.claimable,
            places: lists.places,
            homes: lists.homes,
            handles: lists.handles,
            matters: lists.matters,
            deeds: lists.deeds,
        };
        d.merge_sections(lists.technical);
        d.merge_sections(lists.generic);
        d.merge_sections(lists.business);
        d.common_cat = d.category_id("common");
        d.jargon_cat = d.category_id("jargon");
        for w in words(lists.stopwords) {
            d.stop.insert(w.to_string());
        }
        for line in lines(lists.abbreviations) {
            let mut it = line.split_whitespace();
            if let (Some(a), Some(b)) = (it.next(), it.next()) {
                d.abbrev.insert(a.to_string(), b.to_string());
            }
        }
        d
    }

    /// Does this name a place where machines are dealt with?
    pub fn names_a_place(&self, text: &str) -> bool {
        parts(text).iter().any(|p| self.places.contains(&p.as_str()))
    }

    pub fn houses_drivers(&self, text: &str) -> bool {
        parts(text).iter().any(|p| self.homes.contains(&p.as_str()))
    }

    /// Is this whole word one for a store that is taken in: `cache`, `db`?
    pub fn handle(&self, word: &str) -> Option<&'static str> {
        self.handles.iter().find(|h| h.eq_ignore_ascii_case(word)).copied()
    }

    /// `saveSyncCache`, `logout`: does the name begin with what is done?
    pub fn names_a_deed(&self, name: &str) -> bool {
        let parts = parts(name);
        let verb = |list: &[&str]| parts.first().is_some_and(|p| list.contains(&p.as_str()));
        let (whole, leading) = self.deeds;
        verb(whole) || parts.len() > 1 && verb(leading)
    }

    /// Merge a user dictionary. Same `[category]` format as the builtin one,
    /// plus the special sections `[domain]` (force words to count as domain),
    /// `[stop]` (ignore entirely) and `[abbrev]` (`short expansion` per line).
    /// User entries override builtin ones.
    pub fn merge_user(&mut self, text: &str) {
        self.merge_sections_with(text, true);
    }

    fn merge_sections(&mut self, text: &str) {
        self.merge_sections_with(text, false);
    }

    fn merge_sections_with(&mut self, text: &str, override_existing: bool) {
        let mut section = String::new();
        for line in lines(text) {
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = name.trim().to_ascii_lowercase();
                continue;
            }
            match section.as_str() {
                "domain" => {
                    for w in line.split_whitespace() {
                        let w = w.to_ascii_lowercase();
                        self.tech.remove(&w);
                        if override_existing {
                            self.grades.set(&w, Some(grades::SUBJECT));
                        }
                        self.force_domain.insert(w);
                    }
                }
                "stop" => {
                    for w in line.split_whitespace() {
                        self.stop.insert(w.to_ascii_lowercase());
                    }
                }
                "abbrev" => {
                    let mut it = line.split_whitespace();
                    if let (Some(a), Some(b)) = (it.next(), it.next()) {
                        self.abbrev.insert(a.to_ascii_lowercase(), b.to_ascii_lowercase());
                    }
                }
                "" => {}
                cat => {
                    let id = self.category_id(cat);
                    for w in line.split_whitespace() {
                        let w = w.to_ascii_lowercase();
                        if override_existing {
                            self.force_domain.remove(&w);
                            self.grades.set(&w, (!self.glue.contains(&cat)).then_some(grades::MACHINE));
                            self.tech.insert(w, id);
                        } else {
                            // First listing wins: the file is ordered generic-first.
                            self.tech.entry(w).or_insert(id);
                        }
                    }
                }
            }
        }
    }

    fn category_id(&mut self, name: &str) -> u16 {
        if let Some(i) = self.categories.iter().position(|c| c == name) {
            return i as u16;
        }
        self.categories.push(name.to_string());
        (self.categories.len() - 1) as u16
    }

    /// Ignore the words of a project or brand name (e.g. the repository
    /// name): they are identity, neither business nor machine.
    pub fn ignore_name(&mut self, name: &str) {
        let mut parts = vec![];
        crate::core::vocabulary::words::split_ident(name, &mut parts);
        for p in parts.iter().flat_map(|p| p.split(['-', '.', ' '])) {
            let w = p.to_ascii_lowercase();
            if w.len() >= 3 && !self.tech.contains_key(&w) {
                self.stop.insert(w);
            }
        }
    }

    /// May a collection claim this word as its subject? Glue may be one, and
    /// so may the matter of some crafts (a mesh, a track); a language's own
    /// words, values and infrastructure may not.
    pub fn is_claimable(&self, class: Class) -> bool {
        match class {
            Class::Domain => false,
            Class::Tech(c) => self.claimable.contains(&self.categories[c as usize].as_str()),
        }
    }

    /// Classified only because it is common in library code.
    pub fn is_common(&self, class: Class) -> bool {
        class == Class::Tech(self.common_cat)
    }

    /// Fraction of library files containing `word`.
    pub fn background_rate(&self, word: &str) -> f64 {
        self.background.ppm(word) as f64 / 1e6
    }

    pub fn layer(&self, class: Class) -> Layer {
        match class {
            Class::Domain => Layer::Domain,
            Class::Tech(c) if self.glue.contains(&self.categories[c as usize].as_str()) => Layer::Generic,
            Class::Tech(_) => Layer::Technical,
        }
    }

    /// Does this category mark an infrastructure concern?
    pub fn is_infrastructure(&self, category: &str) -> bool {
        self.infrastructure.contains(&category)
    }

    pub fn class_name(&self, class: Class) -> &str {
        match class {
            Class::Domain => "domain",
            Class::Tech(c) => &self.categories[c as usize],
        }
    }

    pub fn n_terms(&self) -> usize {
        self.tech.len()
    }

    fn lookup(&self, w: &str) -> Option<(String, Class)> {
        if self.force_domain.contains(w) {
            return Some((w.to_string(), Class::Domain));
        }
        self.tech.get(w).map(|&c| (w.to_string(), Class::Tech(c)))
    }

    /// Classify one lowercase sub-word. Returns the canonical term(s) it
    /// contributes; empty when the word carries no signal.
    pub fn classify(&self, lower: &str, out: &mut Vec<(String, Class)>) {
        if lower.len() < 2 || lower.len() > 32 || self.stop.contains(lower) {
            return;
        }
        if lower.bytes().any(|b| b.is_ascii_digit()) {
            // `s3`, `sha256`, `k8s` are words in their own right.
            if let Some(hit) = self.lookup(lower) {
                out.push(hit);
                return;
            }
            for run in alpha_runs(lower) {
                self.classify_alpha(run, out);
            }
            return;
        }
        self.classify_alpha(lower, out);
    }

    fn classify_alpha(&self, w: &str, out: &mut Vec<(String, Class)>) {
        if w.len() < 2 || self.stop.contains(w) {
            return;
        }
        let w = self.abbrev.get(w).map(String::as_str).unwrap_or(w);
        let s = singular(w);
        // Prefer the singular so `layers` and `layer` are one term.
        let minus_s = w.strip_suffix('s').filter(|x| x.len() > 2);
        if let Some(hit) = self.lookup(&s).or_else(|| minus_s.and_then(|m| self.lookup(m))).or_else(|| self.lookup(w)) {
            out.push(hit);
            return;
        }
        if self.stop.contains(s.as_ref()) {
            return;
        }
        // Inflected glue (`created`, `loading`) is glue, not business.
        if let Some(hit) = verb_bases(w).iter().find_map(|b| self.tech.get(b.as_str()).map(|&c| (w.to_string(), Class::Tech(c)))) {
            out.push(hit);
            return;
        }
        // Unknown two-letter fragments are abbreviations, not business words.
        if s.len() <= 2 || looks_like_noise(&s) {
            return;
        }
        // Common across third-party library code: programming vocabulary.
        if self.background_ppm > 0 && self.background.ppm(&s) >= self.background_ppm {
            out.push((s.into_owned(), Class::Tech(self.common_cat)));
            return;
        }
        // Not an English word either: jargon, a product name or an
        // abbreviation (`prefill`, `qwen`, `rrule`), not business language.
        let english = |x: &str| self.english.contains(x);
        if !self.english.is_empty() && !english(&s) && !english(w) && !verb_bases(w).iter().any(|b| english(b)) {
            out.push((s.into_owned(), Class::Tech(self.jargon_cat)));
            return;
        }
        out.push((s.into_owned(), Class::Domain));
    }
}

/// Hashes, base64 fragments and the like that slip through string literals.
fn looks_like_noise(w: &str) -> bool {
    let vowels = w.bytes().filter(|b| b"aeiouy".contains(b)).count();
    (w.len() >= 5 && vowels == 0) || (w.len() > 14 && vowels * 6 < w.len())
}

fn lines(text: &str) -> impl Iterator<Item = &str> {
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'))
}

fn words(text: &str) -> impl Iterator<Item = &str> {
    lines(text).flat_map(str::split_whitespace)
}
