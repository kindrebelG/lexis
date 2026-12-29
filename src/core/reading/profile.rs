//! Profiling: one document's text becomes a bag of classified, weighted
//! words, kept both for the whole document and per declaration.

use crate::core::reading::imports::Imports;
use crate::core::reading::language::Lang;
use crate::core::reading::scanner::{self, Bare, Origin};
use crate::core::reading::strict;
use crate::core::vocabulary::dictionary::{Class, Dict};
use crate::core::vocabulary::words::split_ident;
use std::collections::{BTreeSet, HashMap};

/// How much each kind of occurrence contributes to a document's profile.
/// A weight of zero closes the channel: its words are never inserted, so they
/// cannot count as present further on, where frequency is sublinear.
#[derive(Clone, Copy, Debug)]
pub struct Weights {
    pub code: f32,
    pub comment: f32,
    pub string: f32,
    /// Multiplier for names right after a declaration keyword
    /// (`fn`, `class`, `struct`, `def`, `interface`, `type`…).
    pub declaration: f32,
    /// Weight of each word in the document's own path. Directory names count:
    /// in real repos they usually name the business area (billing/, users/).
    pub path: f32,
    /// Multiplier for words in import, package and module statements, which
    /// repeat the paths of other documents. When it is zero, module
    /// qualifiers in the code (`billing::charge`) are left out too.
    pub imports: f32,
}

impl Default for Weights {
    fn default() -> Self {
        Weights { code: 1.0, comment: 0.6, string: 0.4, declaration: 3.0, path: 2.0, imports: 1.0 }
    }
}

impl Weights {
    /// Identifiers in code and nothing else: no comments, strings, paths or
    /// imports, so a reading does not depend on where a document lives.
    pub const IDENTIFIERS: Weights = Weights { code: 1.0, comment: 0.0, string: 0.0, declaration: 3.0, path: 0.0, imports: 0.0 };
}

pub const DECLARERS: &[&str] = &[
    "fn", "func", "function", "def", "class", "struct", "enum", "interface", "trait", "type", "protocol",
    "module", "mod", "namespace", "actor", "extension", "record", "object", "defmodule", "defp",
];

/// The declarers of something that is called.
pub const CALLABLES: &[&str] = &["fn", "func", "function", "def", "defp"];

/// Name given to everything before the first declaration.
pub const PREAMBLE: &str = "(top)";

/// One document's classified vocabulary, before corpus-wide interning.
pub struct Profile {
    pub path: String,
    pub lang: &'static str,
    pub lines: u32,
    pub keywords: u32,
    pub terms: HashMap<String, (Class, f32)>,
    pub passages: Vec<Passage>,
    /// Terms that occur in the plural somewhere in the code.
    pub plurals: BTreeSet<String>,
}

/// The words from one declaration up to the next.
pub struct Passage {
    pub name: String,
    pub line: u32,
    /// Declared as a function, so that its name says what is done.
    pub callable: bool,
    /// A value within something else, such as `const result` in a function.
    pub local: bool,
    pub terms: HashMap<String, f32>,
}

impl Passage {
    fn new(name: &str, line: u32, callable: bool, local: bool) -> Self {
        Passage { name: name.to_string(), line, callable, local, terms: HashMap::new() }
    }
}

/// Looks words up in the dictionary, remembering earlier answers.
struct Classifier<'a> {
    dict: &'a Dict,
    seen: HashMap<String, Vec<(String, Class)>>,
}

impl Classifier<'_> {
    fn classify(&mut self, word: &str) -> &[(String, Class)] {
        let lower = word.to_ascii_lowercase();
        let dict = self.dict;
        self.seen.entry(lower).or_insert_with_key(|w| {
            let mut out = Vec::new();
            dict.classify(w, &mut out);
            out
        })
    }
}

/// Profile one document. `None` for text that is not hand-written
/// (generated code, minified bundles), or that says nothing.
pub fn profile(path: &str, text: &str, lang: &'static Lang, dict: &Dict, weights: &Weights) -> Option<Profile> {
    // Where comments weigh nothing, a file of comments is an empty one.
    let says_something = || weights.comment > 0.0 || !scanner::bare(text, lang).without_comments.trim().is_empty();
    (is_handwritten(text) && says_something()).then(|| read(path, text, lang, dict, weights))
}

/// Profile a document that was already admitted.
pub fn read(path: &str, text: &str, lang: &'static Lang, dict: &Dict, weights: &Weights) -> Profile {
    let imports = (weights.imports != 1.0).then(|| Imports::find(text, lang));
    gather(path, text, lang, dict, weights, imports, |emit| scanner::scan(text, lang, emit))
}

/// Profile the code of a document, told from everything else beforehand.
/// There is no other channel to weigh, and no path.
pub fn read_code(text: &str, bare: Bare, lang: &'static Lang, dict: &Dict, weights: &Weights) -> Profile {
    let code = bare.code.clone();
    let imports = Some(Imports::among(bare));
    gather("", text, lang, dict, &Weights { path: 0.0, ..*weights }, imports, |emit| strict::identifiers(&code, |word, at| emit(word, Origin::Code, at)))
}

/// `each` hands over every (identifier, origin, place) of the text.
fn gather(
    path: &str,
    text: &str,
    lang: &'static Lang,
    dict: &Dict,
    weights: &Weights,
    imports: Option<Imports>,
    each: impl FnOnce(&mut dyn FnMut(&str, Origin, usize)),
) -> Profile {
    let mut classifier = Classifier { dict, seen: HashMap::new() };
    let mut terms: HashMap<String, (Class, f32)> = HashMap::new();
    let mut passages = vec![Passage::new(PREAMBLE, 1, false, false)];
    let mut plurals = BTreeSet::new();
    let mut keywords = 0u32;
    let mut declaring = false;
    let mut callable = false;
    let (mut line, mut counted_to) = (1u32, 0usize);

    each(&mut |ident: &str, origin: Origin, at: usize| {
        let locates = imports.as_ref().is_some_and(|i| i.covers(ident, at));
        if locates && weights.imports <= 0.0 {
            return;
        }
        if origin == Origin::Code && lang.is_keyword(ident) {
            keywords += 1;
            declaring = DECLARERS.contains(&ident);
            callable = CALLABLES.contains(&ident);
            return;
        }
        let weight = match origin {
            Origin::Code if declaring => weights.code * weights.declaration,
            Origin::Code => weights.code,
            Origin::Comment => weights.comment,
            Origin::Str => weights.string,
        } * if locates { weights.imports } else { 1.0 };
        if weight <= 0.0 {
            return;
        }
        if origin == Origin::Code {
            if declaring {
                line += text.as_bytes()[counted_to..at].iter().filter(|&&b| b == b'\n').count() as u32;
                counted_to = at;
                let begins = text[..at].rfind('\n').map_or(0, |n| n + 1);
                let indented = text[begins..].starts_with([' ', '\t']);
                let local = indented && !callable && !ident.starts_with(|c: char| c.is_ascii_uppercase());
                passages.push(Passage::new(ident, line, callable, local));
            }
            declaring = false;
        }
        let passage = passages.last_mut().expect("the preamble always exists");
        let mut parts: Vec<&str> = Vec::with_capacity(8);
        split_ident(ident, &mut parts);
        for part in parts {
            for (term, class) in classifier.classify(part) {
                terms.entry(term.clone()).or_insert((*class, 0.0)).1 += weight;
                *passage.terms.entry(term.clone()).or_insert(0.0) += weight;
                if origin == Origin::Code && part.ends_with('s') && !term.ends_with('s') && !plurals.contains(term) {
                    plurals.insert(term.clone());
                }
            }
        }
    });
    passages.retain(|p| !p.terms.is_empty());

    if weights.path > 0.0 {
        let stem = path.rsplit_once('.').map_or(path, |(stem, _)| stem);
        for component in stem.split(['/', '-', '.', ' ']) {
            let mut parts: Vec<&str> = Vec::new();
            split_ident(component, &mut parts);
            for part in parts {
                for (term, class) in classifier.classify(part) {
                    terms.entry(term.clone()).or_insert((*class, 0.0)).1 += weights.path;
                }
            }
        }
    }

    Profile { path: path.to_string(), lang: lang.name, lines: text.lines().count().max(1) as u32, keywords, terms, passages, plurals }
}

/// False for generated code and minified bundles.
pub fn is_handwritten(text: &str) -> bool {
    let head = &text[..floor_char_boundary(text, 600)];
    if head.contains("@generated") || head.contains("DO NOT EDIT") || head.contains("Code generated by") || head.lines().any(|l| l.trim_start_matches(['/', '#', '*', '-', ' ']).starts_with("Generated by ")) {
        return false;
    }
    let lines = text.lines().count().max(1);
    !(text.len() > 4096 && text.len() / lines > 400)
}

fn floor_char_boundary(s: &str, mut i: usize) -> usize {
    if i >= s.len() {
        return s.len();
    }
    while !s.is_char_boundary(i) {
        i -= 1;
    }
    i
}

