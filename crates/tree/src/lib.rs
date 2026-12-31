//! What code says, whatever language it is written in. A language plugin turns
//! one file into a [`Unit`]; the engine knows units and nothing about syntax.
//!
//! Nodes lie flat in reading order, each followed by everything inside it, so a
//! subtree is a slice and a whole repository stays cheap to walk.

mod build;
mod outline;

pub use build::Builder;
pub use outline::outline;

/// What a node is, in words that hold for every language.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum Kind {
    // Declarations
    /// The file itself, or a namespace inside it.
    Space,
    /// A class, struct or record.
    Type,
    /// An interface, trait or protocol: what others must provide.
    Contract,
    /// An enum or tagged union.
    Choice,
    /// Another name for a type.
    Alias,
    Function,
    Field,
    Variant,
    Param,
    /// A named value outside any function.
    Constant,
    /// A named value inside a function.
    Local,
    /// More of a type that is declared elsewhere, by its name: an `impl`, a
    /// Go method, an extension.
    Extension,
    // Steps
    /// A function without a name of its own.
    Closure,
    Call,
    /// Making an instance of a type.
    Make,
    Branch,
    /// A choice between many cases.
    Match,
    Loop,
    Return,
    Raise,
    /// Code that deals with failure.
    Guard,
    Wait,
    /// Giving something that exists a new value.
    Change,
    // Mentions
    /// A type named where a type is expected.
    TypeUse,
    /// A type this one extends or fulfils.
    Parent,
    /// A member read from something.
    Access,
    /// Any other name that is read.
    Name,
    /// Values weighed or worked out: `&&`, `==`, `+`, named by its sign, which
    /// is written the same for every language. What it works on lies inside.
    Weigh,
    /// A value written into a weighing: a text, a number, a truth.
    Value,
}

impl Kind {
    pub fn is_declaration(self) -> bool {
        self <= Kind::Local
    }

    /// Something others could refer to from another file.
    pub fn is_definition(self) -> bool {
        matches!(self, Kind::Type | Kind::Contract | Kind::Choice | Kind::Alias | Kind::Function | Kind::Constant)
    }

    pub fn is_step(self) -> bool {
        self > Kind::Extension && self < Kind::TypeUse
    }
}

/// `via` of a part taken out of a value: in `let { id } = order`, the local
/// `id` holds an access of `id` through the declaration around it.
pub const AROUND: &str = "^";

/// `via` of a name that is a module written where a value is expected, as in
/// `await import("./x")`: it stands for all of the module.
pub const MODULE: &str = "'";

/// A piece of the unit's `text`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Word {
    pub(crate) at: u32,
    pub(crate) len: u32,
}

impl Word {
    pub const NONE: Word = Word { at: 0, len: 0 };

    pub fn is_none(self) -> bool {
        self.len == 0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Node {
    pub kind: Kind,
    /// Others may use it: exported, public, or whatever the language calls it.
    /// A parameter that is open is a field of the type as well.
    pub open: bool,
    pub name: Word,
    /// What it was reached through: `orders` in `orders.find()`. Always parted
    /// by dots, and `this` is always the instance the code belongs to.
    /// [`AROUND`] when it is a part of the declaration around it.
    pub via: Word,
    /// Reached through something that has no name, such as the outcome of a
    /// call. That something is then the first node inside.
    pub reached: bool,
    /// A node whose value this one stands for when nothing else says what it
    /// is: what a name was bound to, or what a call hands back unchanged.
    /// 0 is none.
    pub like: u32,
    pub parent: u32,
    /// How many nodes lie inside it; they follow it directly.
    pub inside: u32,
    /// First and last line, from 1.
    pub lines: (u32, u32),
}

/// A name brought in from elsewhere.
#[derive(Clone, Copy, Debug)]
pub struct Bound {
    /// Its name where it is defined; `*` for everything, `default` for the
    /// one thing a module is mainly about.
    pub name: Word,
    /// Its name here.
    pub here: Word,
}

#[derive(Clone, Debug)]
pub struct Import {
    /// The module as written; only the plugin knows what it means.
    pub module: Word,
    pub names: Vec<Bound>,
    pub line: u32,
    /// Handed on to whoever imports this file.
    pub passed_on: bool,
}

/// What a definition says about itself to whoever uses it, as it is written:
/// what a function takes and gives back, or the type of a field.
#[derive(Clone, Debug)]
pub struct Promise {
    pub node: u32,
    /// One for each parameter; ends in `?` when it can be left out.
    pub takes: Vec<Word>,
    pub gives: Word,
}

/// One file, read.
#[derive(Clone, Debug, Default)]
pub struct Unit {
    pub(crate) text: String,
    /// The first is the file itself.
    pub nodes: Vec<Node>,
    pub imports: Vec<Import>,
    /// In order of their nodes.
    pub promises: Vec<Promise>,
    /// What others get when they ask for the file and not for a name in it: a
    /// declaration, or the mention of one.
    pub main: Option<u32>,
    /// A program wrote it, so there is no use in changing it.
    pub generated: bool,
    /// Some of the file could not be understood and is missing here.
    pub partial: bool,
    /// The variants of a choice are known by their bare names wherever the
    /// choice is, as C's enums are.
    pub bare_variants: bool,
    /// Names given to parts of a value that have no node of their own.
    pub(crate) taken: Vec<Word>,
}

impl Unit {
    pub fn word(&self, w: Word) -> &str {
        &self.text[w.at as usize..(w.at + w.len) as usize]
    }

    pub fn name(&self, node: u32) -> &str {
        self.word(self.nodes[node as usize].name)
    }

    /// What was written about a definition, if its language has a way to.
    pub fn promise(&self, node: u32) -> Option<&Promise> {
        self.promises.binary_search_by_key(&node, |p| p.node).ok().map(|i| &self.promises[i])
    }

    /// Everything inside a node, in reading order.
    pub fn within(&self, node: u32) -> std::ops::Range<u32> {
        node + 1..node + 1 + self.nodes[node as usize].inside
    }

    /// The nodes directly inside a node.
    pub fn children(&self, node: u32) -> impl Iterator<Item = u32> + '_ {
        let all = self.within(node);
        let mut next = all.start;
        std::iter::from_fn(move || {
            (next < all.end).then(|| {
                let this = next;
                next += 1 + self.nodes[this as usize].inside;
                this
            })
        })
    }
}

/// The files of a repository, for finding what an import means.
pub trait Files: Sync {
    fn has(&self, path: &str) -> bool;
    fn read(&self, path: &str) -> Option<String>;
    /// Every path that ends in this file name.
    fn named(&self, file: &str) -> Vec<String>;
    /// Every path that lies directly in this directory.
    fn inside(&self, dir: &str) -> Vec<String>;
    /// Every path with this ending, for languages whose names say nothing of
    /// the files they are in.
    fn ending(&self, _end: &str) -> Vec<String> {
        vec![]
    }
}

/// What would have to be there for a relative import to lead somewhere, as
/// paths from the root. One that is outside the root starts with `..`, and one
/// that is a directory ends in `/`.
#[derive(Clone, Debug, Default)]
pub struct Wanted {
    /// Where its source would be written by hand.
    pub source: Vec<String>,
    /// What would do as well.
    pub other: Vec<String>,
}

/// Turns module names into the files behind them. Made once per repository, so
/// that configuration is read once.
pub trait Resolver: Sync + Send {
    /// Empty when it lives outside the repository.
    fn files(&self, module: &str, from: &str) -> Vec<String>;

    /// The files behind a member of a module that is a module itself.
    fn inner(&self, _module: &str, _name: &str, _from: &str) -> Vec<String> {
        vec![]
    }

    /// For a module that is no file: the files on the way to it, and the
    /// steps left to take through what they declare.
    fn nearest(&self, _module: &str, _from: &str) -> Option<(Vec<String>, Vec<String>)> {
        None
    }

    /// Whether `from` may use even what `of` only brought in for itself.
    fn sees(&self, _from: &str, _of: &str) -> bool {
        false
    }

    /// What a relative module names. `None` when it is not relative, or does
    /// not name code: an asset, or what a tool makes up as it builds.
    fn wanted(&self, _module: &str, _from: &str) -> Option<Wanted> {
        None
    }

    /// Files whose names can be used without importing them.
    fn beside(&self, _from: &str) -> Vec<String> {
        vec![]
    }
}

/// Ways to files, networks and other programs that come with a language.
#[derive(Clone, Copy, Default)]
pub struct Outside {
    /// Modules, their steps parted by dots.
    pub modules: &'static [&'static str],
    /// Names that are there without an import.
    pub names: &'static [&'static str],
    /// The same, for what a program runs in: its page, screen, sound and video.
    pub host: &'static [&'static str],
}

/// What a file uses of the program around it is told apart by this beginning:
/// a screen that draws on its page is not a screen that opens a database.
pub const HOST: &str = "browser ";

impl Outside {
    /// Those a file uses.
    pub fn used_by(&self, unit: &Unit) -> std::collections::BTreeSet<String> {
        let dotted = |text: &str| text.trim_start_matches("node:").replace("::", ".").replace('/', ".");
        let known = |path: &str| self.modules.iter().find(|m| path.strip_prefix(**m).is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))).map(|m| m.to_string());
        // A name the file gives something of its own is not the language's.
        let own = |name: &str| {
            unit.nodes.iter().any(|n| n.kind.is_declaration() && unit.word(n.name) == name) || unit.imports.iter().any(|i| i.names.iter().any(|n| unit.word(n.here) == name)) || unit.taken.iter().any(|w| unit.word(*w) == name)
        };
        let mut found = std::collections::BTreeSet::new();
        for i in &unit.imports {
            let module = dotted(unit.word(i.module));
            found.extend(known(&module));
            found.extend(i.names.iter().filter_map(|n| known(&format!("{module}.{}", unit.word(n.name)))));
        }
        for n in unit.nodes.iter().filter(|n| n.kind.is_step() || n.kind >= Kind::TypeUse) {
            let (name, via) = (unit.word(n.name), unit.word(n.via));
            if !via.is_empty() && !n.reached {
                let via = dotted(via);
                found.extend(known(&via).or_else(|| known(&format!("{via}.{name}"))));
                found.extend(self.names.iter().find(|x| **x == via).map(|x| x.to_string()));
                found.extend(self.host.iter().find(|x| **x == via && !own(x)).map(|x| format!("{HOST}{x}")));
            } else if matches!(n.kind, Kind::Call | Kind::Make) && via.is_empty() && !n.reached && self.host.contains(&name) && !own(name) {
                found.insert(format!("{HOST}{name}"));
            } else if matches!(n.kind, Kind::Call | Kind::Make) && via.is_empty() && !n.reached && self.names.contains(&name) {
                found.insert(name.to_string());
            } else if n.kind == Kind::Name && via.is_empty() && !n.reached && self.names.contains(&name) && !own(name) {
                // Handed on, to be used through another name.
                found.insert(name.to_string());
            }
        }
        found
    }
}

/// A language plugin.
pub trait Language: Sync {
    fn name(&self) -> &'static str;
    /// File extensions, without the dot.
    fn extensions(&self) -> &'static [&'static str];
    /// `None` when nothing in it could be understood.
    fn read(&self, path: &str, source: &str) -> Option<Unit>;
    fn resolver<'a>(&self, files: &'a dyn Files) -> Box<dyn Resolver + 'a>;
    /// What its own library has for dealing with the world outside.
    fn outside(&self) -> Outside {
        Outside::default()
    }
}
