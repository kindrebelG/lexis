use crate::{Bound, Import, Kind, Node, Promise, Unit, Word};

/// Collects a unit in reading order.
pub struct Builder {
    unit: Unit,
    current: u32,
}

impl Builder {
    /// `lines` is how many the file has.
    pub fn new(lines: u32) -> Self {
        let file = Node { kind: Kind::Space, open: true, name: Word::NONE, via: Word::NONE, reached: false, like: 0, parent: 0, inside: 0, lines: (1, lines.max(1)) };
        Builder { unit: Unit { nodes: vec![file], ..Unit::default() }, current: 0 }
    }

    pub fn word(&mut self, text: &str) -> Word {
        if text.is_empty() {
            return Word::NONE;
        }
        let at = self.unit.text.len() as u32;
        self.unit.text.push_str(text);
        Word { at, len: text.len() as u32 }
    }

    /// Start a node; everything added until its `close` lies inside it.
    pub fn open(&mut self, kind: Kind, name: &str, via: &str, lines: (u32, u32)) -> u32 {
        let (name, via) = (self.word(name), self.word(via));
        let id = self.unit.nodes.len() as u32;
        self.unit.nodes.push(Node { kind, open: false, name, via, reached: false, like: 0, parent: self.current, inside: 0, lines });
        self.current = id;
        id
    }

    pub fn close(&mut self, id: u32) {
        let inside = self.unit.nodes.len() as u32 - id - 1;
        let node = &mut self.unit.nodes[id as usize];
        node.inside = inside;
        self.current = node.parent;
    }

    /// Note what the declaration that is open now takes and gives, as written.
    pub fn promise(&mut self, takes: &[String], gives: &str) {
        let node = self.current;
        if self.current() == Kind::Closure {
            return;
        }
        let mut plain = |text: &str| {
            let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
            self.word(&text)
        };
        let promise = Promise { node, takes: takes.iter().map(|t| plain(t)).collect(), gives: plain(gives) };
        self.unit.promises.push(promise);
    }

    /// A name for a part of a value, which is no declaration worth a node.
    pub fn takes(&mut self, name: &str) {
        let name = self.word(name);
        self.unit.taken.push(name);
    }

    /// Others may use this node.
    pub fn publish(&mut self, id: u32) {
        self.unit.nodes[id as usize].open = true;
    }

    /// This node was reached through something without a name.
    pub fn reached(&mut self, id: u32) {
        self.unit.nodes[id as usize].reached = true;
    }

    /// This node stands for the value of `of`, unless it says otherwise.
    pub fn like(&mut self, id: u32, of: u32) {
        self.unit.nodes[id as usize].like = of;
    }

    /// The place the next node will have.
    pub fn next(&self) -> u32 {
        self.unit.nodes.len() as u32
    }

    /// Publish the declarations from `first` on that lie directly here.
    pub fn publish_from(&mut self, first: u32) {
        let here = self.current;
        for n in self.unit.nodes[first as usize..].iter_mut().filter(|n| n.parent == here && n.kind.is_declaration()) {
            n.open = true;
        }
    }

    /// What was declared at `first` is what this file is mainly about.
    pub fn main_from(&mut self, first: u32) {
        if self.unit.nodes.get(first as usize).is_some_and(|n| n.kind.is_declaration() || n.kind == Kind::Name) {
            self.unit.main = Some(first);
        }
    }

    /// Whether we are inside a node of this kind.
    pub fn is_within(&self, mut wanted: impl FnMut(Kind) -> bool) -> bool {
        let mut at = self.current;
        while at != 0 {
            let node = &self.unit.nodes[at as usize];
            if wanted(node.kind) {
                return true;
            }
            at = node.parent;
        }
        false
    }

    /// How many nodes of this kind we are inside of.
    pub fn count_within(&self, kind: Kind) -> usize {
        let mut count = 0;
        self.is_within(|k| {
            count += usize::from(k == kind);
            false
        });
        count
    }

    /// Whether we are inside a node of this kind that has this name.
    pub fn is_named_within(&self, kind: Kind, name: &str) -> bool {
        let mut at = self.current;
        while at != 0 {
            let node = &self.unit.nodes[at as usize];
            if node.kind == kind && self.unit.word(node.name) == name {
                return true;
            }
            at = node.parent;
        }
        false
    }

    /// The names of the nodes of this kind that we are inside of, outermost
    /// first.
    pub fn names_within(&self, kind: Kind) -> Vec<&str> {
        let mut at = self.current;
        let mut names = vec![];
        while at != 0 {
            let node = &self.unit.nodes[at as usize];
            if node.kind == kind {
                names.push(self.unit.word(node.name));
            }
            at = node.parent;
        }
        names.reverse();
        names
    }

    pub fn current(&self) -> Kind {
        self.unit.nodes[self.current as usize].kind
    }

    /// Whether an import already gives this name here.
    pub fn binds(&self, here: &str) -> bool {
        let text = &self.unit.text;
        let is = |w: Word| &text[w.at as usize..(w.at + w.len) as usize] == here;
        self.unit.imports.iter().any(|i| i.names.iter().any(|b| is(b.here)))
    }

    /// `names` are (name where defined, name here).
    pub fn import(&mut self, module: &str, names: &[(&str, &str)], line: u32, passed_on: bool) {
        let names = names.iter().map(|(name, here)| Bound { name: self.word(name), here: self.word(here) }).collect();
        let module = self.word(module);
        self.unit.imports.push(Import { module, names, line, passed_on });
    }

    pub fn mark_partial(&mut self) {
        self.unit.partial = true;
    }

    pub fn finish(mut self) -> Unit {
        self.close(0);
        self.unit.promises.sort_by_key(|p| p.node);
        self.unit.promises.dedup_by_key(|p| p.node);
        self.unit
    }
}
