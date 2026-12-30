//! What plugins built on tree-sitter share: parsing, and walking a syntax tree
//! while building a unit. A plugin only says what each piece of syntax means.

use lexis_tree::{Builder, Kind, Unit};
pub use tree_sitter::{Language, Node};

/// Deeper than people write; generated code can go on until the stack ends.
const DEEPEST: u32 = 600;

/// What a language's syntax means.
pub trait Meaning {
    /// Called for every named node the plugin reaches. Go on with
    /// [`Walk::inside`], or leave it out to skip what lies inside.
    fn node(&self, node: Node, walk: &mut Walk);
}

pub struct Walk<'a> {
    pub source: &'a str,
    pub out: Builder,
    meaning: &'a dyn Meaning,
    depth: u32,
}

impl<'a> Walk<'a> {
    pub fn text(&self, node: Node) -> &'a str {
        &self.source[node.byte_range()]
    }

    /// The text of a named part of a node, or nothing.
    pub fn part(&self, node: Node, field: &str) -> &'a str {
        node.child_by_field_name(field).map_or("", |n| self.text(n))
    }

    pub fn visit(&mut self, node: Node) {
        if self.depth == DEEPEST {
            return self.out.mark_partial();
        }
        self.depth += 1;
        self.meaning.node(node, self);
        self.depth -= 1;
    }

    /// Visit everything directly inside a node.
    pub fn inside(&mut self, node: Node) {
        self.inside_but(node, &[]);
    }

    /// The same, leaving out some of its parts, such as its own name.
    pub fn inside_but(&mut self, node: Node, left_out: &[&str]) {
        let mut cursor = node.walk();
        if !cursor.goto_first_child() {
            return;
        }
        loop {
            let child = cursor.node();
            if child.is_named() && !cursor.field_name().is_some_and(|f| left_out.contains(&f)) {
                self.visit(child);
            }
            if !cursor.goto_next_sibling() {
                return;
            }
        }
    }

    /// Add a call of `function`, which goes by `name` and is reached through
    /// `via`. `object` is the part of a member access that holds the object.
    pub fn add_call(&mut self, node: Node, function: Node, object: &str, name: &str, via: &str) {
        let object = function.child_by_field_name(object);
        let id = self.add(Kind::Call, name, via, node, |w| {
            // What a method is called on may itself be a call.
            if let Some(object) = object {
                w.visit(object);
            } else if name.is_empty() {
                w.visit(function);
            }
            w.inside_but(node, &["function"]);
        });
        if via.is_empty() && object.is_some() {
            self.out.reached(id);
        }
    }

    /// Add values weighed against each other under a sign.
    pub fn add_weighing(&mut self, node: Node, sign: &str) {
        self.add(Kind::Weigh, sign, "", node, |w| w.inside(node));
    }

    /// Add a value, which only counts where it is weighed.
    pub fn add_value(&mut self, node: Node) {
        if self.out.current() == Kind::Weigh {
            self.add(Kind::Value, self.text(node).trim_matches(['"', '\'', '`']), "", node, |_| {});
        }
    }

    /// Add a node, with what `fill` adds inside it.
    pub fn add(&mut self, kind: Kind, name: &str, via: &str, node: Node, fill: impl FnOnce(&mut Self)) -> u32 {
        let id = self.out.open(kind, name, via, lines(node));
        fill(self);
        self.out.close(id);
        id
    }
}

pub fn child<'t>(node: Node<'t>, kind: &str) -> Option<Node<'t>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).find(|c| c.kind() == kind)
}

/// The directory a path lies in.
pub fn parent(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(dir, _)| dir)
}

/// `path` as seen from `dir`, without `.` and `..`.
pub fn join(dir: &str, path: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for p in path.split('/') {
        match p {
            "" | "." => {}
            ".." => { parts.pop(); }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

/// As `join`, but what leads out of the root keeps saying so.
pub fn reach(dir: &str, path: &str) -> String {
    let mut parts: Vec<&str> = dir.split('/').filter(|p| !p.is_empty()).collect();
    for p in path.split('/') {
        match p {
            "" | "." => {}
            ".." if parts.last().is_some_and(|l| *l != "..") => { parts.pop(); }
            p => parts.push(p),
        }
    }
    parts.join("/")
}

pub fn lines(node: Node) -> (u32, u32) {
    (node.start_position().row as u32 + 1, node.end_position().row as u32 + 1)
}

pub fn read(source: &str, language: &Language, meaning: &dyn Meaning) -> Option<Unit> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(language).ok()?;
    let tree = parser.parse(source, None)?;
    let root = tree.root_node();
    let mut walk = Walk { source, out: Builder::new(source.lines().count() as u32), meaning, depth: 0 };
    if root.has_error() {
        walk.out.mark_partial();
    }
    walk.inside(root);
    Some(walk.out.finish())
}
