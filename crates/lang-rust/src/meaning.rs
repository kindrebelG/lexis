//! What Rust syntax means.

use crate::bindings::{give, let_binding, match_arm, parameter, pattern, source};
use crate::macros;
use lexis_sitter::{child, lines, Meaning, Node, Walk};
use lexis_tree::Kind;

pub struct Script;

impl Meaning for Script {
    fn node(&self, n: Node, w: &mut Walk) {
        match n.kind() {
            "binary_expression" => w.add_weighing(n, w.part(n, "operator")),
            "unary_expression" if w.text(n).starts_with('!') => w.add_weighing(n, "!"),
            "string_literal" | "integer_literal" | "float_literal" | "boolean_literal" | "char_literal" => w.add_value(n),
            "line_comment" | "block_comment" | "raw_string_literal" | "attribute_item" | "inner_attribute_item" | "lifetime" => {}
            "use_declaration" => {
                if let Some(tree) = n.child_by_field_name("argument") {
                    uses(tree, "", is_open(n), w);
                }
            }
            // The older way to bring a crate in, and to pass it on under another name.
            "extern_crate_declaration" => {
                let name = w.part(n, "name");
                let known = n.child_by_field_name("alias").map_or(name, |a| w.text(a));
                if name != "self" && known != "_" {
                    w.out.import(name, &[("*", known)], lines(n).0, is_open(n));
                }
            }
            "mod_item" if n.child_by_field_name("body").is_none() => {
                let name = w.part(n, "name");
                // Declared inside an inline module, its file lies below that.
                let mut module = vec!["self"];
                module.extend(w.out.names_within(Kind::Space));
                module.push(name);
                let module = module.join("::");
                w.out.import(&module, &[("*", name)], lines(n).0, true);
            }
            "mod_item" => declare(Kind::Space, n, w),
            "struct_item" | "union_item" => declare(Kind::Type, n, w),
            "enum_item" => declare(Kind::Choice, n, w),
            "trait_item" => declare(Kind::Contract, n, w),
            "type_item" | "associated_type" => declare(Kind::Alias, n, w),
            "const_item" | "static_item" => declare(Kind::Constant, n, w),
            "function_item" | "function_signature_item" | "macro_definition" => declare(Kind::Function, n, w),
            "field_declaration" => declare(Kind::Field, n, w),
            "enum_variant" => declare(Kind::Variant, n, w),
            "impl_item" => {
                let of = n.child_by_field_name("type").map(|t| base(t, w)).unwrap_or_default();
                w.add(Kind::Extension, of.0, &of.1, n, |w| {
                    // The type it adds to is used here.
                    if let Some(t) = n.child_by_field_name("type").filter(|_| !of.0.is_empty() && of.0 != "this") {
                        w.add(Kind::TypeUse, of.0, &of.1, t, |_| {});
                    }
                    if let Some(t) = n.child_by_field_name("trait") {
                        let (name, via) = base(t, w);
                        w.add(Kind::Parent, name, &via, t, |_| {});
                    }
                    w.inside_but(n, &["type", "trait", "type_parameters"]);
                });
            }
            "trait_bounds" => {
                let kind = if w.out.current() == Kind::Contract { Kind::Parent } else { Kind::TypeUse };
                let mut cursor = n.walk();
                for c in n.named_children(&mut cursor).filter(|c| c.kind() != "lifetime") {
                    let (name, via) = base(c, w);
                    w.add(kind, name, &via, c, |_| {});
                }
            }
            "self_parameter" => {}
            "parameter" => parameter(n, w),
            "let_declaration" => let_binding(n, w),
            "let_condition" => {
                let value = source(n.child_by_field_name("value"), w);
                if let Some(p) = n.child_by_field_name("pattern") {
                    pattern(p, value, w);
                }
            }
            "for_expression" => {
                w.add(Kind::Loop, "", "", n, |w| {
                    let value = source(n.child_by_field_name("value"), w);
                    if let Some(p) = n.child_by_field_name("pattern") {
                        pattern(p, value, w);
                    }
                    w.inside_but(n, &["pattern", "value"]);
                });
            }
            "match_expression" => {
                w.add(Kind::Match, "", "", n, |w| {
                    let value = source(n.child_by_field_name("value"), w);
                    if let Some(body) = n.child_by_field_name("body") {
                        each(body, |arm| match_arm(arm, value, w));
                    }
                });
            }
            "closure_expression" => closure(n, None, w),
            "call_expression" => call(n, w),
            "macro_invocation" => macro_call(n, w),
            "struct_expression" => make(n, w),
            "if_expression" => step(Kind::Branch, n, w),
            "while_expression" | "loop_expression" => step(Kind::Loop, n, w),
            "return_expression" => step(Kind::Return, n, w),
            "await_expression" => step(Kind::Wait, n, w),
            "assignment_expression" | "compound_assignment_expr" => {
                let (name, via) = n.child_by_field_name("left").map(|l| path(l, w)).unwrap_or_default();
                w.add(Kind::Change, name, &via, n, |w| w.inside(n));
            }
            "field_expression" => {
                let (name, via) = path(n, w);
                w.add(Kind::Access, name, &via, n, |w| w.inside_but(n, &["field"]));
            }
            "scoped_identifier" => {
                let (name, via) = path(n, w);
                w.add(Kind::Name, name, &via, n, |w| qualifiers(n, w));
            }
            "type_identifier" | "scoped_type_identifier" => {
                let (name, via) = base(n, w);
                w.add(Kind::TypeUse, name, &via, n, |w| qualifiers(n, w));
            }
            "identifier" => {
                w.add(Kind::Name, w.text(n), "", n, |_| {});
            }
            _ => w.inside(n),
        }
    }
}

fn step(kind: Kind, n: Node, w: &mut Walk) {
    w.add(kind, "", "", n, |w| w.inside(n));
}

fn is_open(n: Node) -> bool {
    child(n, "visibility_modifier").is_some()
}

fn declare(kind: Kind, n: Node, w: &mut Walk) {
    let id = w.add(kind, w.part(n, "name"), "", n, |w| {
        promise(kind, n, w);
        w.inside_but(n, &["name", "type_parameters"]);
    });
    if is_open(n) || matches!(w.out.current(), Kind::Contract | Kind::Choice) {
        w.out.publish(id);
    }
}

fn promise(kind: Kind, n: Node, w: &mut Walk) {
    match kind {
        Kind::Function => {
            let mut takes = vec![];
            if let Some(p) = n.child_by_field_name("parameters") {
                each(p, |c| match c.kind() {
                    "parameter" => takes.push(w.part(c, "type").to_string()),
                    "self_parameter" => takes.push(w.text(c).to_string()),
                    _ => {}
                });
            }
            w.out.promise(&takes, w.part(n, "return_type"));
        }
        Kind::Field | Kind::Constant | Kind::Alias => w.out.promise(&[], w.part(n, "type")),
        Kind::Variant => w.out.promise(&[], w.part(n, "body")),
        _ => {}
    }
}

pub fn each(n: Node, mut f: impl FnMut(Node)) {
    let mut cursor = n.walk();
    n.named_children(&mut cursor).for_each(&mut f);
}

/// `like` stands for what the closure is called with.
fn closure(n: Node, like: Option<u32>, w: &mut Walk) {
    w.add(Kind::Closure, "", "", n, |w| {
        if let Some(p) = n.child_by_field_name("parameters") {
            each(p, |c| match c.kind() {
                "parameter" => w.visit(c),
                "identifier" => give(Kind::Param, c, like, w),
                _ => pattern(c, like, w),
            });
        }
        w.inside_but(n, &["parameters"]);
    });
}

/// Methods of the standard library after which we still mean the same thing:
/// its type names what it holds, and that is what we go by.
const SAME: [&str; 40] = [
    "unwrap", "expect", "unwrap_or", "unwrap_or_default", "unwrap_or_else", "clone", "cloned", "copied", "as_ref", "as_mut",
    "as_deref", "as_deref_mut", "borrow", "borrow_mut", "lock", "read", "write", "ok", "ok_or", "ok_or_else",
    "map_err", "context", "with_context", "iter", "iter_mut", "into_iter", "filter", "take", "skip", "rev",
    "get", "get_mut", "first", "last", "next", "find", "to_vec", "as_slice", "upgrade", "values",
];

/// Methods that hand what they are called on, or what it holds, to a closure.
const HANDS_ON: [&str; 26] = [
    "map", "filter", "filter_map", "flat_map", "for_each", "any", "all", "find", "find_map", "position", "map_or", "is_some_and",
    "is_none_or", "is_ok_and", "and_then", "take_while", "skip_while", "inspect", "max_by_key", "min_by_key", "max_by", "min_by",
    "sort_by_key", "sort_by", "retain", "partition_point",
];

fn call(n: Node, w: &mut Walk) {
    let Some(mut function) = n.child_by_field_name("function") else { return w.inside(n) };
    let mut types = None;
    if function.kind() == "generic_function" {
        types = function.child_by_field_name("type_arguments");
        function = function.child_by_field_name("function").unwrap_or(function);
    }
    let (name, via) = path(function, w);
    let method = function.kind() == "field_expression";
    let mut receiver = None;
    let id = w.add(Kind::Call, name, &via, n, |w| {
        if method {
            receiver = source(function.child_by_field_name("value"), w);
            // Without it, an argument would be taken for what is called on.
            if receiver.is_none() && via.is_empty() {
                w.add(Kind::Name, "", "", function, |_| {});
            }
        } else if name.is_empty() {
            w.visit(function);
        } else {
            qualifiers(function, w);
        }
        if let Some(types) = types {
            w.visit(types);
        }
        let hands_on = method && HANDS_ON.contains(&name);
        if let Some(arguments) = n.child_by_field_name("arguments") {
            each(arguments, |a| match a.kind() {
                "closure_expression" if hands_on => closure(a, receiver, w),
                _ => w.visit(a),
            });
        }
    });
    if via.is_empty() && method {
        w.out.reached(id);
    }
    if let Some(receiver) = receiver.filter(|_| SAME.contains(&name)) {
        w.out.like(id, receiver);
    }
}

fn macro_call(n: Node, w: &mut Walk) {
    let Some(of) = n.child_by_field_name("macro") else { return w.inside(n) };
    let (name, via) = path(of, w);
    w.add(Kind::Call, name, &via, n, |w| {
        qualifiers(of, w);
        if let Some(given) = child(n, "token_tree") {
            macros::tokens(given, None, w);
        }
    });
}

/// `Order { id, total: 0 }` uses the type and each of its fields.
fn make(n: Node, w: &mut Walk) {
    let of = n.child_by_field_name("name");
    let (name, via) = of.map(|t| base(t, w)).unwrap_or_default();
    let whole = join(&via, name);
    w.add(Kind::Make, name, &via, n, |w| {
        if let Some(of) = of {
            qualifiers(of, w);
        }
        let Some(body) = n.child_by_field_name("body") else { return };
        each(body, |f| match f.kind() {
            "field_initializer" => {
                if let Some(field) = f.child_by_field_name("field") {
                    w.add(Kind::Access, w.text(field), &whole, field, |_| {});
                }
                w.inside_but(f, &["field", "name"]);
            }
            "shorthand_field_initializer" => {
                if let Some(value) = child(f, "identifier") {
                    w.add(Kind::Access, w.text(value), &whole, value, |_| {});
                    w.visit(value);
                }
            }
            // `..Default::default()` asks the type being made for its own.
            "base_field_initializer" if f.named_child(0).is_some_and(|c| w.text(c) == "Default::default()") => {
                if let Some(rest) = f.named_child(0) {
                    w.add(Kind::Call, "default", &whole, rest, |_| {});
                }
            }
            _ => w.visit(f),
        });
    });
}

/// The types a written-out path goes through are used as well: `Order` in
/// `Order::new`.
pub fn qualifiers(n: Node, w: &mut Walk) {
    let Some(before) = n.child_by_field_name("path") else { return };
    let name = match before.kind() {
        "identifier" => Some(before),
        "scoped_identifier" => before.child_by_field_name("name"),
        "generic_type" => return w.visit(before),
        _ => None,
    };
    // Modules are imports, and `Self` names nobody.
    if name.is_some_and(|c| w.text(c) != "Self" && w.text(c).starts_with(|c: char| c.is_uppercase())) {
        let (name, via) = path(before, w);
        w.add(Kind::Name, name, &via, before, |w| qualifiers(before, w));
    }
}

/// The type at the heart of `&mut Vec<Order>`: `Vec`.
pub fn base<'a>(n: Node, w: &mut Walk<'a>) -> (&'a str, String) {
    match n.kind() {
        "type_identifier" | "identifier" => {
            let name = w.text(n);
            if name == "Self" { own_type(w) } else { (name, String::new()) }
        }
        "scoped_type_identifier" | "scoped_identifier" => path(n, w),
        "generic_type" => n.child_by_field_name("type").map(|t| base(t, w)).unwrap_or_default(),
        "reference_type" | "pointer_type" | "dynamic_type" | "abstract_type" => {
            let inner = n.child_by_field_name("type").or(n.child_by_field_name("trait"));
            inner.map(|t| base(t, w)).unwrap_or_default()
        }
        _ => ("", String::new()),
    }
}

/// `Self` is reached through the type the code belongs to.
fn own_type<'a>(_: &Walk<'a>) -> (&'a str, String) {
    ("this", String::new())
}

/// A name and what leads to it. Modules at the front are imported on the
/// spot, which is what writing them out amounts to.
fn path<'a>(n: Node, w: &mut Walk<'a>) -> (&'a str, String) {
    match n.kind() {
        "identifier" | "type_identifier" | "field_identifier" => (if w.text(n) == "self" { "this" } else { w.text(n) }, String::new()),
        "self" => ("this", String::new()),
        "field_expression" => {
            let via = n.child_by_field_name("value").and_then(|v| plain(v, w)).unwrap_or_default();
            (w.part(n, "field"), via)
        }
        "scoped_identifier" | "scoped_type_identifier" => {
            let name = w.part(n, "name");
            let Some(before) = n.child_by_field_name("path") else { return (name, String::new()) };
            let text = w.text(before);
            if text.contains(['<', ' ', '\n']) {
                let of = if before.kind() == "generic_type" { base(before, w) } else { ("", String::new()) };
                return (name, join(&of.1, of.0));
            }
            let steps: Vec<&str> = text.split("::").collect();
            (name, spelled(&steps, n, w))
        }
        _ => ("", String::new()),
    }
}

/// The written-out steps to a name, as what it is reached through.
pub fn spelled(steps: &[&str], at: Node, w: &mut Walk) -> String {
    let modules = steps.iter().take_while(|s| s.starts_with(|c: char| c.is_lowercase())).count();
    if modules == 0 {
        return steps.iter().map(|s| if *s == "Self" { "this" } else { s }).collect::<Vec<_>>().join(".");
    }
    // From the crate or from here, the modules are one place. Anything else
    // starts at a name, which an import may already have bound.
    let modules = if matches!(steps[0], "crate" | "super" | "self") { modules } else { 1 };
    let module = steps[..modules].join("::");
    if !PRIMITIVES.contains(&steps[0]) && !w.out.binds(&module) {
        w.out.import(&settled(&module, w), &[("*", &module)], lines(at).0, false);
    }
    std::iter::once(module.as_str()).chain(steps[modules..].iter().copied()).collect::<Vec<_>>().join(".")
}

/// Types of the language itself: `u32::MAX` goes through no module.
const PRIMITIVES: [&str; 17] = ["bool", "char", "str", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize", "f32", "f64"];

pub fn join(via: &str, name: &str) -> String {
    if via.is_empty() { name.into() } else { format!("{via}.{name}") }
}

fn plain(n: Node, w: &Walk) -> Option<String> {
    match n.kind() {
        "self" => Some("this".into()),
        "identifier" => Some(w.text(n).into()),
        "field_expression" => Some(format!("{}.{}", plain(n.child_by_field_name("value")?, w)?, w.part(n, "field"))),
        "reference_expression" => plain(n.child_by_field_name("value")?, w),
        "parenthesized_expression" | "try_expression" | "index_expression" => plain(n.named_child(0)?, w),
        _ => None,
    }
}

/// A module inside a file is the file to us, so its `super` is the file too.
fn settled(module: &str, w: &Walk) -> String {
    let mut module = module;
    for _ in 0..w.out.count_within(Kind::Space) {
        module = match module.strip_prefix("super") {
            Some(rest) => rest.trim_start_matches("::"),
            None => return module.into(),
        };
    }
    match module {
        "" => "self".into(),
        m if m.starts_with("super") || m.starts_with("crate") || m.starts_with("self") => m.into(),
        m => m.into(),
    }
}

/// Every name a `use` brings in.
fn uses(n: Node, before: &str, open: bool, w: &mut Walk) {
    let under = |name: &str| if before.is_empty() { name.to_string() } else { format!("{before}::{name}") };
    match n.kind() {
        "use_list" => {
            let mut cursor = n.walk();
            for c in n.named_children(&mut cursor) {
                uses(c, before, open, w);
            }
        }
        "scoped_use_list" => {
            let path = under(w.part(n, "path"));
            if let Some(list) = n.child_by_field_name("list") {
                uses(list, &path, open, w);
            }
        }
        "use_wildcard" => {
            // `a::*`, or a bare `*` in a list.
            let path = match n.named_child(0) {
                Some(p) => under(w.text(p)),
                None => before.to_string(),
            };
            w.out.import(&settled(&path, w), &[("*", "")], lines(n).0, open);
        }
        "use_as_clause" => leaf(&under(w.part(n, "path")), w.part(n, "alias"), n, open, w),
        "self" => leaf(before, "", n, open, w),
        _ => leaf(&under(w.text(n)), "", n, open, w),
    }
}

fn leaf(path: &str, alias: &str, n: Node, open: bool, w: &mut Walk) {
    let (module, name) = path.rsplit_once("::").unwrap_or(("", path));
    let here = if alias.is_empty() { name } else { alias };
    if module.is_empty() {
        return w.out.import(name, &[("*", here)], lines(n).0, open);
    }
    let module = settled(module, w);
    w.out.import(&module, &[(name, here)], lines(n).0, open);
}
