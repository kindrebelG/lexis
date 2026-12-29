//! The names a document declares for others, and those it mentions.

use crate::core::reading::imports::Imports;
use crate::core::reading::language::Lang;
use crate::core::reading::profile::{CALLABLES, DECLARERS};
use crate::core::reading::scanner::{self, Origin};
use crate::core::vocabulary::dictionary::Matter;
use crate::core::vocabulary::words::split_ident;
use std::collections::{BTreeSet, HashMap, HashSet};

/// Words that declare a value.
const BINDERS: &[&str] = &["const", "let", "var", "val", "static"];
/// Adds to something that is declared elsewhere.
const EXTENDERS: &[&str] = &["extension"];
/// Types that languages with namespaces declare inside a block.
const NESTING: &[&str] = &["class", "struct", "interface", "enum", "trait", "protocol"];
/// Words for a place that many documents may be in; it is none's own.
const COMMON_GROUND: &[&str] = &["namespace", "module", "mod", "package"];
/// A line with one of these before the declarer brings a name in.
const BRINGERS: &[&str] = &["import", "use", "from", "using", "require", "return"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Says what something looks like.
    Type,
    /// A type that also makes or holds something when the program runs.
    Class,
    Function,
    Value,
}

#[derive(Clone, Debug)]
pub struct Declared {
    pub name: String,
    pub line: u32,
    pub kind: Kind,
    /// The type it is declared inside of.
    pub under: Option<String>,
    /// Of a type: the names inside it.
    pub inside: BTreeSet<String>,
    /// All names from here to the next declaration for others.
    pub speaks: BTreeSet<String>,
}

/// The first place where a name is mentioned.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mention {
    pub line: u32,
    /// What it is reached through: `idb` in `idb.openStore`, empty when that
    /// is not a plain name.
    pub through: Option<String>,
    /// Mentioned by a statement that brings names in.
    pub brought: bool,
    /// Mentioned by the code itself too, not only by such a statement.
    pub used: bool,
    /// The words that say where it is brought from: `component` in
    /// `use crate::component::types`, however many lines that takes.
    pub from: Vec<String>,
}

/// `Guid OrderId`, `Total float64`.
pub struct Beside {
    pub first: String,
    pub second: String,
    pub begins_line: bool,
    /// The first is a word of the language: `string Name`, but also `new Name`.
    pub is_keyword: bool,
    /// All there is between brackets or commas: `(string name, int size)`.
    pub is_slot: bool,
}

#[derive(Default)]
pub struct Naming {
    /// At the outermost level, so that others can use them.
    pub declared: Vec<Declared>,
    /// Declared at any level: here they mean something of this document.
    pub bound: HashSet<String>,
    pub mentions: HashMap<String, Mention>,
    /// Every word of the statements that bring names in.
    pub sources: HashSet<String>,
    /// Documents it names by where they are: path from here, line, and what
    /// is taken from them.
    pub near: Vec<(String, u32, Vec<String>)>,
    /// Places it spells out in its imports, by the name they have here.
    pub spelled: HashMap<String, String>,
    /// Words side by side. One of the two says what the other is.
    pub beside: Vec<Beside>,
    /// Name of the language: each has its own way of bringing names in.
    pub language: &'static str,
}

impl Naming {
    /// Every name the document declares or mentions, some more than once.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.declared.iter().map(|d| d.name.as_str()).chain(self.mentions.keys().map(String::as_str))
    }

    /// The line on which a name is declared for others.
    pub fn declared_at(&self, name: &str) -> Option<u32> {
        self.declared.iter().find(|d| d.name == name).map(|d| d.line)
    }

    /// `user_model "shop/models/user"`: a name given here to what is brought
    /// in.
    pub fn is_alias(&self, name: &str) -> bool {
        self.spelled.get(name).is_some_and(|path| path.rsplit('/').next() != Some(name))
    }

    /// The libraries for this matter that the document brings in, or names
    /// outright where a language needs no import (`Mysql2::Client.new`).
    /// `SQLite` alone may be the name of a choice.
    pub fn libraries(&self, matter: &Matter) -> BTreeSet<&'static str> {
        let known = |w: &str| {
            let lower = w.to_ascii_lowercase();
            matter.drivers.iter().find(|d| **d == lower).copied()
        };
        let outright = self.mentions.iter().filter(|(n, m)| n.starts_with(|c: char| c.is_ascii_uppercase()) && m.through.is_none() && !self.bound.contains(*n) && self.declared.iter().all(|d| d.name != **n));
        self.sources.iter().filter_map(|w| known(w)).chain(outright.filter_map(|(n, _)| known(n)).filter(|w| !matter.proofs.contains(w))).collect()
    }
}

pub fn read(text: &str, lang: &Lang) -> Naming {
    let mut out = Naming { language: lang.name, ..Naming::default() };
    let imports = Imports::find(text, lang);
    let bytes = text.as_bytes();
    let (mut line, mut counted_to, mut line_start) = (1u32, 0usize, 0usize);
    let mut declarer: Option<(&'static str, bool, usize)> = None;
    let mut brings = false;
    // `type (` holds a list of types, each `Name struct {` on a line.
    let mut listing = false;
    // Where the last statement that brings names in began.
    let mut statement = 0usize;
    let mut previous: Option<(usize, String)> = None;
    // Types that are open here, with how far they are indented.
    let mut around: Vec<(usize, String)> = vec![];
    let mut last: Option<(usize, usize, String)> = None;
    scanner::scan(text, lang, |ident, origin, at| {
        if origin != Origin::Code {
            return;
        }
        for (i, b) in bytes[counted_to..at].iter().enumerate() {
            if *b == b'\n' {
                line += 1;
                line_start = counted_to + i + 1;
                brings = false;
            }
        }
        counted_to = at;
        if let Some((start, end, word)) = last.replace((at, at + ident.len(), ident.to_string())) {
            let gap = &text[end..at];
            if gap.contains(' ') && gap.chars().all(|c| " ?[]>*&".contains(c)) && !imports.contains(at) {
                out.beside.push(Beside {
                    begins_line: text[line_start..start.max(line_start)].trim().is_empty(),
                    is_keyword: lang.is_keyword(&word),
                    is_slot: text[..start].trim_end().ends_with(['(', ',']) && text[at + ident.len()..].starts_with([',', ')']),
                    first: word,
                    second: ident.to_string(),
                });
            }
        }
        let opens = text[line_start..at].chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || "()_".contains(c));
        if opens && BRINGERS.contains(&ident) {
            brings = true;
            statement = line_start;
        }
        if text[line_start..].starts_with(')') || !text[line_start..].starts_with([' ', '\t']) {
            listing = false;
        }
        if ident == "type" && line_start == at && text[at + 4..].trim_start_matches(' ').starts_with("(\n") {
            listing = true;
            declarer = None;
            previous = None;
            return;
        }
        if listing && text[line_start..at] == *"\t" && !lang.is_keyword(ident) && ["struct", "interface", "func"].iter().any(|w| text[at + ident.len()..].trim_start_matches(' ').strip_prefix(w).is_some_and(|n| n.starts_with([' ', '{', '(']))) {
            declarer = Some(("type", true, at));
        }
        if let Some(word) = DECLARERS.iter().chain(BINDERS).find(|d| **d == ident && !EXTENDERS.contains(d)) {
            let outermost = !text[line_start..].starts_with([' ', '\t']);
            declarer = (opens && !brings).then_some((*word, outermost, at + ident.len()));
            previous = None;
            return;
        }
        if lang.is_keyword(ident) && declarer.is_none() {
            previous = None;
            return;
        }
        // `import { App as Shell }`: a name given here, whatever it is there.
        if imports.contains(at) && text[..at].trim_end().ends_with(" as") {
            out.bound.insert(ident.to_string());
            previous = None;
            return;
        }
        // `func (s *Store) OpenOrder(`: what stands in brackets says whose it
        // is. Such a name is reached through its owner only.
        let owner = declarer.filter(|d| CALLABLES.contains(&d.0)).map(|d| text[d.2..at].trim_start()).filter(|t| t.starts_with('('));
        if owner.is_some_and(|t| t.trim_end().ends_with(')') && t.matches(')').count() == 1) {
            declarer = None;
            previous = None;
            out.bound.insert(ident.to_string());
            return;
        }
        let waits = declarer.filter(|_| owner.is_some_and(|t| !t.contains([')', '{', '\n'])));
        // The name comes right after: `type="text" onChange` declares nothing.
        let follows = |end: usize| text[end..at].trim_start().trim_start_matches("::").chars().all(|c| c.is_whitespace() || c == '*');
        if let Some((word, outermost, _)) = declarer.take().filter(|d| follows(d.2)) {
            let kind = match word {
                w if BINDERS.contains(&w) => Kind::Value,
                w if CALLABLES.contains(&w) => Kind::Function,
                "class" | "struct" | "enum" | "actor" | "object" | "record" => Kind::Class,
                _ => Kind::Type,
            };
            if lang.is_keyword(ident) {
                // `const enum X`, `let mut x`
                declarer = Some((word, outermost, at + ident.len()));
                return;
            }
            // `const metal::Buffer &x`, `const Rows *y`: a type is mentioned.
            let next = text[at + ident.len()..].trim_start_matches(' ');
            if BINDERS.contains(&word) && ["::", "&", "*"].iter().any(|t| next.starts_with(t)) {
                return;
            }
            // `type Order struct {` makes something, `type Order interface {` does not.
            let made = ["struct", "class", "enum"].iter().any(|w| next.strip_prefix(w).is_some_and(|n| n.starts_with([' ', '{'])));
            let kind = if word == "type" && made { Kind::Class } else { kind };
            // `class Billing::Invoice` declares an `Invoice`.
            if matches!(kind, Kind::Class | Kind::Type) && next.strip_prefix("::").is_some_and(|n| n.starts_with(char::is_alphabetic)) {
                declarer = Some((word, outermost, at + ident.len()));
                return;
            }
            out.bound.insert(ident.to_string());
            if kind == Kind::Function && !outermost {
                // Nobody's link, but a name this document speaks of.
                out.mentions.entry(ident.to_string()).or_insert_with(|| Mention { line, ..Mention::default() });
            }
            if !COMMON_GROUND.contains(&word) && (outermost || NESTING.contains(&word)) {
                let depth = text[line_start..].len() - text[line_start..].trim_start().len();
                around.retain(|a| a.0 < depth);
                let under = around.last().map(|a| a.1.clone());
                if matches!(kind, Kind::Type | Kind::Class) {
                    around.push((depth, ident.to_string()));
                }
                out.declared.push(Declared {
                    name: ident.to_string(),
                    line,
                    kind,
                    under,
                    inside: if matches!(kind, Kind::Type | Kind::Class) { inside(imports.code(), at + ident.len(), lang) } else { BTreeSet::new() },
                    speaks: BTreeSet::new(),
                });
            }
        } else {
            declarer = waits;
            if let Some(d) = out.declared.last_mut().filter(|d| d.name != ident) {
                d.speaks.insert(ident.to_string());
            }
            let through = match previous.take() {
                Some((end, name)) if matches!(&bytes[end..at], b"." | b"::") => Some(name),
                _ if at > 0 && bytes[at - 1] == b'.' && !text[..at].ends_with("..") => Some(String::new()),
                _ => None,
            };
            let brought = imports.contains(at);
            // `utils::functions::verify` brings `verify`; the rest is the way.
            let rest = &text[at + ident.len()..];
            let is_way = |sep: &str| rest.strip_prefix(sep).is_some_and(|r| r.starts_with(|c: char| c.is_alphanumeric() || "_{(".contains(c)));
            if brought && ["::", "\\", "."].iter().any(|sep| is_way(sep)) {
                previous = Some((at + ident.len(), ident.to_string()));
                return;
            }
            let after = text[at + ident.len()..].trim_start_matches([' ', '?', '!']);
            // `total: u32`, `{ total: 3 }`: something of this document's own.
            // `LIMIT = 3` at the outermost level needs no word to declare it.
            if at == line_start && !brought && gives_value(after) && out.declared.iter().all(|d| d.name != ident) {
                out.bound.insert(ident.to_string());
                out.declared.push(Declared { name: ident.to_string(), line, kind: Kind::Value, under: None, inside: BTreeSet::new(), speaks: BTreeSet::new() });
            }
            // `ChannelInfo,` and nothing else on the line, as an enum lists its
            // members: a name of here, or no sign of whose it is.
            let line_end = text[at..].find('\n').map_or(text.len(), |n| at + n);
            if !brought && through.is_none() && text[line_start..at].trim().is_empty() && text[at + ident.len()..line_end].trim() == "," {
                previous = None;
                return;
            }
            // `total=3`: a value given here, to a name of here.
            let own = after.starts_with(':') && !after.starts_with("::") || gives_value(after) || text[line_start..at].trim().is_empty() && begins_body(after);
            if !brought && through.is_none() && own {
                out.bound.insert(ident.to_string());
            }
            let from = match brought {
                true => way(&text[statement..], at - statement, ident),
                false => vec![],
            };
            let mention = Mention { line, through: through.filter(|_| !brought), brought, used: !brought, from };
            // A mention on its own says more than one behind a dot, and one
            // that brings the name in says most.
            let says = |m: &Mention| (m.brought, m.through.is_none());
            let entry = out.mentions.entry(ident.to_string()).or_insert_with(|| mention.clone());
            let used = entry.used || mention.used;
            if says(&mention) > says(entry) {
                *entry = mention;
            }
            entry.used = used;

        }
        previous = Some((at + ident.len(), ident.to_string()));
    });
    out.near = imports
        .relative()
        .map(|(at, path, words)| (path.to_string(), 1 + bytes[..at].iter().filter(|b| **b == b'\n').count() as u32, words.into_iter().map(String::from).collect()))
        .collect();
    out.spelled = imports.spelled().map(|(name, path)| (name.unwrap_or(path.rsplit('/').next().unwrap_or(path)).to_string(), path.to_string())).collect();
    out.sources = imports.into_words();
    // `my_shop_billing` points at `billing`.
    let parts: Vec<String> = out.sources.iter().flat_map(|w| w.split('_')).filter(|p| !p.is_empty()).map(String::from).collect();
    out.sources.extend(parts);
    out
}

/// The words of a statement that say where the name at `at` comes from:
/// `a b` for `d` in `use a::{b::{c, d}, e}`, and what follows the brackets in
/// `import { d } from './a/b'`.
fn way(statement: &str, at: usize, name: &str) -> Vec<String> {
    let mut so_far: Vec<&str> = vec![];
    let mut open: Vec<usize> = vec![];
    let mut word = 0;
    let mut end = statement.len();
    let mut closed = at + name.len();
    for (i, c) in statement.char_indices() {
        if c.is_alphanumeric() || c == '_' {
            continue;
        }
        if i > word && i <= at {
            so_far.push(&statement[word..i]);
        }
        word = i + c.len_utf8();
        match c {
            '{' | '(' => open.push(if i < at { so_far.len() } else { usize::MAX }),
            '}' | ')' => {
                let before = open.pop();
                if i < at {
                    so_far.truncate(before.unwrap_or(0));
                } else {
                    closed = i;
                }
            }
            ',' if i < at => so_far.truncate(open.last().copied().unwrap_or(so_far.len())),
            '\n' | ';' if open.is_empty() && i >= at => {
                end = i;
                break;
            }
            _ => {}
        }
    }
    let after = statement.get(closed..end).filter(|a| !a.trim_start().starts_with(',')).unwrap_or("");
    let after = after.split(|c: char| !c.is_alphanumeric() && c != '_').filter(|w| !w.is_empty());
    so_far.into_iter().chain(after).filter(|w| *w != name).map(String::from).collect()
}

/// `= 3`, but not `== 3` or `=> 3`.
fn gives_value(after: &str) -> bool {
    after.strip_prefix('=').is_some_and(|r| !r.starts_with(['=', '>']))
}

/// `() {`: a function that needs no word to declare it.
fn begins_body(after: &str) -> bool {
    let line = after.lines().next().unwrap_or("");
    line.starts_with('(') && line.trim_end().ends_with('{') && !line.contains("=>") && line.contains(')')
}

/// The names in the body of the type whose name ends at `from`: what is in its
/// brackets, or, without any, its statement or indented block.
fn inside(code: &str, from: usize, lang: &Lang) -> BTreeSet<String> {
    let rest = &code[from..];
    // The body may open on the line below.
    let below = |at: usize| rest[at..].trim_start().starts_with('{').then(|| at + rest[at..].find('{').unwrap_or(0));
    let stop = rest.find(['{', ';', '\n']).map(|at| if rest.as_bytes()[at] == b'\n' { below(at).unwrap_or(at) } else { at });
    let end = match stop {
        Some(open) if rest.as_bytes()[open] == b'{' => from + open + closed(&rest[open..]),
        Some(stop) if rest.as_bytes()[stop] == b';' => from + stop,
        // Whatever follows and is indented, or closes what is open.
        Some(_) => {
            let lines = rest.split_inclusive('\n').skip(1);
            // Indented more than the line it began on.
            let depth = |l: &str| l.len() - l.trim_start().len();
            let began = code[..from].rfind('\n').map_or(0, |n| n + 1);
            let least = depth(&code[began..from]);
            let body = lines.take_while(|l| l.trim().is_empty() || depth(l) > least || depth(l) == least && l.trim_start().starts_with([')', '}', '|']));
            from + rest.split_inclusive('\n').next().map_or(0, str::len) + body.map(str::len).sum::<usize>()
        }
        None => code.len(),
    };
    let mut names = BTreeSet::new();
    scanner::scan(&code[from..end], lang, |ident, _, _| {
        if !lang.is_keyword(ident) {
            names.insert(ident.to_string());
        }
    });
    names
}

/// Length of the text up to the bracket that closes the first one.
fn closed(text: &str) -> usize {
    let mut depth = 0i32;
    let end = text.char_indices().find(|(_, c)| {
        depth += i32::from(*c == '{') - i32::from(*c == '}');
        depth == 0
    });
    end.map_or(text.len(), |e| e.0 + 1)
}

/// Would somebody else come up with this name for something else? One plain
/// word (`run`, `Button`) is likely to be.
pub fn is_distinctive(name: &str) -> bool {
    let mut parts = vec![];
    split_ident(name, &mut parts);
    parts.len() >= 2 && name.len() >= 6
}

#[cfg(test)]
mod tests {
    use super::*;

    const LANG: Lang = Lang { name: "any", line_comments: &["//"], block_comments: &[], quotes: b"\"'", triple_quotes: false, keywords: &["export", "import", "function", "type", "const", "mut", "return"] };

    #[test]
    fn declares_and_mentions() {
        let n = read(
            "import { type OrderId, loadOrder } from './orders'\nexport type OrderLine = { id: OrderId }\nexport function sumOrder() {\n  const localSum = idb.openStore(a.otherThing)\n  return loadOrder('noName')\n}\n<input\n  type=\"text\" onChange />",
            &LANG,
        );
        assert_eq!(n.declared.iter().map(|d| (d.name.as_str(), d.line, d.kind)).collect::<Vec<_>>(), [("OrderLine", 2, Kind::Type), ("sumOrder", 3, Kind::Function)]);
        assert!(n.bound.contains("localSum") && !n.bound.contains("OrderId") && !n.bound.contains("onChange"));
        assert_eq!(n.mentions["loadOrder"], Mention { line: 1, through: None, brought: true, used: n.mentions["loadOrder"].used, from: n.mentions["loadOrder"].from.clone() });
        assert_eq!(n.mentions["openStore"], Mention { line: 4, through: Some("idb".into()), brought: false, used: true, from: vec![] });
        assert_eq!(n.declared[0].inside, ["OrderId", "id"].map(String::from).into());
        assert!(!n.mentions.contains_key("noName"));
    }

    #[test]
    fn owned_and_renamed_names_are_not_for_others() {
        let n = read("import { App as Shell } from '@shell/app'\nfunc (s *Store) OpenOrder(id OrderId) {\n}\nclass Billing::Invoice\nmodule Shop\n", &Lang { keywords: &["import", "as", "from", "func", "class", "module"], ..LANG });
        assert_eq!(n.declared.iter().map(|d| d.name.as_str()).collect::<Vec<_>>(), ["Invoice"]);
        assert!(n.bound.contains("OpenOrder") && n.bound.contains("Shell"));
        assert_eq!(n.mentions["App"].from.iter().filter(|w| *w == "shell").count(), 1);
    }

    #[test]
    fn the_way_to_a_name() {
        let nested = "use a::{\n  b::{c, d},\n  e,\n};\nuse x::y;";
        assert_eq!(way(nested, nested.find('d').unwrap(), "d"), ["use", "a", "b"]);
        assert_eq!(way(nested, nested.find("e,").unwrap(), "e"), ["use", "a"]);
        let from = "import { b,\n d } from './a/f'\nlet g";
        assert_eq!(way(from, from.find('d').unwrap(), "d"), ["import", "from", "a", "f"]);
    }
}
