//! Where the words of an import lead. Nothing here knows how a language
//! imports things: the words are held against the directories and documents
//! there are, and against what such words have brought in elsewhere.

use crate::core::reading::naming::{is_distinctive, Kind, Naming};
use super::places::{called, directory, file_name, in_common};
use std::collections::{BTreeSet, HashMap, HashSet};

/// A word of imports leads elsewhere when it does so this often, and this many
/// times as often as here.
const ABROAD: usize = 5;

/// Words of an import that name nothing outside.
const SAYING: &[&str] = &["import", "from", "use", "using", "require", "include", "const", "type", "as", "pub", "export", "static", "crate", "self", "super", "js", "ts", "tsx", "src", "index"];

pub(super) struct Ways<'a> {
    paths: &'a [String],
    /// Declared names, by the documents that declare them.
    home: &'a HashMap<&'a str, Vec<(usize, Kind)>>,
    /// Every directory and document there is, by name.
    places: HashSet<&'a str>,
    /// Per document, the names on its path.
    on_path: Vec<HashSet<String>>,
    /// Per document, what it and its directory are called.
    calls: Vec<(String, String)>,
    /// Per document, its path as one word, without its ending.
    trails: Vec<String>,
    /// Words of imports that are no place here: how often they brought in a
    /// name that is not declared here, and one that is.
    leading: HashMap<&'a str, [usize; 2]>,
    /// Is a spelled-out place a directory here?
    here: HashMap<&'a str, bool>,
    /// Per language, spelled-out places that are not here, and that are.
    spelling: HashMap<&'a str, [usize; 2]>,
}

impl<'a> Ways<'a> {
    pub fn learn(paths: &'a [String], namings: &'a [Naming], home: &'a HashMap<&'a str, Vec<(usize, Kind)>>) -> Self {
        let places = paths.iter().flat_map(|p| p.split('/')).filter_map(|part| part.split('.').next()).filter(|p| !["src", "index", "mod", "lib", "main", "__init__"].contains(p)).collect();
        let on_path = paths.iter().map(|p| p.split('/').filter_map(|part| part.split('.').next()).map(plain).collect()).collect();
        let calls = paths.iter().map(|p| (plain(called(p)), plain(file_name(directory(p))))).collect();
        // `com.shop.seat` spells out where `com/shop/seat/Seat.java` lies.
        let trails = paths.iter().map(|p| plain(p.rfind('.').filter(|dot| !p[*dot..].contains('/')).map_or(&p[..], |dot| &p[..dot]))).collect();
        let mut ways = Ways { paths, home, places, on_path, calls, trails, leading: HashMap::new(), here: HashMap::new(), spelling: HashMap::new() };
        // Do words that are no place here lead to names that are declared
        // here, as `com.shop` does, or outside?
        let mut leading: HashMap<&str, [usize; 2]> = HashMap::new();
        for n in namings {
            for (name, m) in n.mentions.iter().filter(|m| m.1.brought && is_distinctive(m.0)) {
                for w in m.from.iter().filter(|w| ways.known(w).is_none()) {
                    leading.entry(w).or_default()[usize::from(home.contains_key(name.as_str()))] += 1;
                }
            }
        }
        ways.leading = leading;
        let all: HashSet<&str> = paths.iter().map(|p| directory(p)).collect();
        for n in namings {
            for p in n.spelled.values() {
                let is = *ways.here.entry(p).or_insert_with(|| p.match_indices('/').map(|(i, _)| &p[i + 1..]).chain([&p[..]]).any(|tail| all.contains(tail)));
                ways.spelling.entry(n.language).or_default()[usize::from(is)] += 1;
            }
        }
        ways
    }

    /// The place here that a word of an import names: `my_shop_billing` and
    /// `billing` are the same.
    fn known(&self, w: &str) -> Option<String> {
        let mut ends = w.char_indices().filter(|(i, c)| *i == 0 || *c == '_').map(|(i, c)| &w[i + usize::from(c == '_')..]);
        ends.find(|e| self.places.contains(e)).map(plain)
    }

    /// Whatever leads elsewhere time and again: `springframework`.
    fn elsewhere(&self, w: &str) -> bool {
        self.leading.get(w).is_some_and(|l| l[0] >= ABROAD && l[0] >= ABROAD * l[1])
    }

    /// That something here is called `django` too does not make it ours.
    fn says_nothing(&self, w: &str) -> bool {
        SAYING.contains(&w) || self.home.contains_key(w) && !self.elsewhere(w)
    }

    /// `from 'history'` is a package, and not what is in `History/`.
    fn other_case(&self, from: &[String], d: usize) -> bool {
        let mut said = from.iter().filter(|w| !SAYING.contains(&w.as_str()));
        match (said.next(), said.next()) {
            (Some(w), None) if !w.contains(char::is_uppercase) => {
                let mut parts = self.paths[d].split('/').filter_map(|p| p.split('.').next()).filter(|p| plain(p) == plain(w)).peekable();
                parts.peek().is_some() && parts.all(|p| p.starts_with(char::is_uppercase))
            }
            _ => false,
        }
    }

    pub fn from_here(&self, from: &[String], d: usize) -> bool {
        from.iter().filter(|w| self.known(w).is_none() && !self.says_nothing(w)).all(|w| self.on_path[d].contains(&plain(w)) || self.leading.get(w.as_str()).is_some_and(|l| l[1] >= l[0]))
    }

    /// `springframework` leads to names of others, whatever else is said.
    pub fn any_abroad(&self, from: &[String], d: usize) -> bool {
        from.iter().any(|w| self.known(w).is_none() && !self.on_path[d].contains(&plain(w)) && !self.says_nothing(w) && self.elsewhere(w))
    }

    /// Do these words, as far as they are places here, lead to `d`?
    pub fn on_the_way(&self, from: &[String], d: usize) -> bool {
        let mut said = from.iter().filter_map(|w| self.known(w)).peekable();
        match said.peek() {
            _ if self.other_case(from, d) => false,
            Some(_) => said.any(|w| self.on_path[d].contains(&w)) && !self.any_abroad(from, d),
            // `diesel::delete`: from somewhere that is not here.
            None => self.from_here(from, d),
        }
    }

    /// How many places on the path of `d` do the words name?
    pub fn words_met(&self, from: &[String], d: usize) -> usize {
        from.iter().filter_map(|w| self.known(w)).collect::<BTreeSet<_>>().iter().filter(|w| self.on_path[d].contains(*w)).count()
    }

    pub fn names_the_directory_of(&self, from: &[String], d: usize) -> bool {
        from.iter().filter_map(|w| self.known(w)).any(|w| self.calls[d].1 == w)
    }

    /// What others call a document, as one word.
    pub fn own_name(&self, d: usize) -> &str {
        &self.calls[d].0
    }

    /// Is this what the document or its directory is called?
    pub fn is_called(&self, d: usize, name: &str) -> bool {
        self.calls[d].0 == name || self.calls[d].1 == name
    }

    /// `storage` of `storage/storage.go`.
    pub fn is_named_for_its_directory(&self, d: usize) -> bool {
        self.calls[d].0 == self.calls[d].1
    }

    pub fn spelled_out(&self, from: &[String], d: usize) -> bool {
        let way: String = from.iter().filter(|w| !SAYING.contains(&w.as_str())).map(|w| plain(w)).collect();
        !way.is_empty() && (self.trails[d].ends_with(&way) || plain(directory(&self.paths[d])).ends_with(&way))
    }

    pub fn spelled_here(&self, place: &str) -> bool {
        self.here.get(place).copied().unwrap_or(false)
    }

    /// Do the imports of this language spell out directories of the
    /// collection?
    pub fn spells(&self, language: &str) -> bool {
        self.spelling.get(language).is_some_and(|s| s[1] * 5 >= s[0])
    }
}

/// `shop.com/models/user` spells out `models/user`.
pub(super) fn lies_at(spelled: &str, place: &str) -> bool {
    !place.is_empty() && (spelled.ends_with(place) && !spelled.trim_end_matches(place).ends_with(char::is_alphanumeric) || place.ends_with(spelled))
}

/// Does the user's import lead to where the other document is? Every directory
/// that parts them has to be in what it brings in.
pub(super) fn leads_there(n: &Naming, user: &str, used: &str) -> bool {
    let words = |part: &str| part.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).all(|w| n.sources.contains(w));
    let apart: Vec<&str> = directory(used).split('/').skip(in_common(user, used)).filter(|p| !SAYING.contains(p)).collect();
    !apart.is_empty() && apart.into_iter().all(words)
}

/// `OrderUpdater`, `order_updater` and `order-updater` name the same.
pub(super) fn plain(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// Do the statements that bring names in mention any part of this path?
pub(super) fn points_at(naming: &Naming, path: &str) -> bool {
    let words = |part: &str| part.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).all(|w| naming.sources.contains(w));
    path.split('/').filter(|p| *p != "src").any(|part| words(part.split('.').next().unwrap_or(part)))
}
