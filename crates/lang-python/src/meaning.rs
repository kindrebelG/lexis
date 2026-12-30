//! What Python syntax means.

use lexis_sitter::{lines, Meaning, Node, Walk};
use lexis_tree::Kind;

pub struct Script;

impl Meaning for Script {
    fn node(&self, n: Node, w: &mut Walk) {
        match n.kind() {
            "comment" | "string_content" => {}
            "integer" | "float" | "true" | "false" | "none" => w.add_value(n),
            "string" if w.out.current() == Kind::Weigh && lexis_sitter::child(n, "interpolation").is_none() => w.add_value(n),
            "boolean_operator" | "binary_operator" => w.add_weighing(n, sign(w.part(n, "operator"))),
            "not_operator" => w.add_weighing(n, "!"),
            "comparison_operator" => {
                let first = n.child_by_field_name("operators").map_or("", |o| w.text(o));
                w.add_weighing(n, sign(first));
            }
            "import_statement" => import(n, w),
            "import_from_statement" => import_from(n, w),
            "class_definition" => {
                declare(Kind::Type, n, w, |w| {
                    if let Some(parents) = n.child_by_field_name("superclasses") {
                        let mut cursor = parents.walk();
                        for c in parents.named_children(&mut cursor).filter(|c| c.kind() != "keyword_argument") {
                            let of = if c.kind() == "subscript" { c.child_by_field_name("value").unwrap_or(c) } else { c };
                            let (name, via) = target(of, w);
                            w.add(Kind::Parent, name, &via, c, |_| {});
                        }
                    }
                    w.inside_but(n, &["name", "superclasses", "type_parameters"]);
                });
            }
            "function_definition" => {
                // A module that answers for names it does not declare.
                if w.part(n, "name") == "__getattr__" && !w.out.is_within(|k| matches!(k, Kind::Function | Kind::Type)) {
                    w.out.mark_partial();
                }
                declare(Kind::Function, n, w, |w| {
                    promise(n, w);
                    if let Some(p) = n.child_by_field_name("parameters") {
                        parameters(p, w);
                    }
                    w.inside_but(n, &["name", "parameters", "type_parameters"]);
                });
            }
            "lambda" => {
                w.add(Kind::Closure, "", "", n, |w| {
                    if let Some(p) = n.child_by_field_name("parameters") {
                        parameters(p, w);
                    }
                    w.inside_but(n, &["parameters"]);
                });
            }
            "type" => types(n, w),
            "assignment" => assign(n, w),
            "augmented_assignment" => {
                let (name, via) = n.child_by_field_name("left").map(|l| target(l, w)).unwrap_or_default();
                w.add(Kind::Change, name, &via, n, |w| w.inside(n));
            }
            "call" => {
                if w.part(n, "function") == "globals" {
                    w.out.mark_partial();
                }
                call(n, w)
            }
            "subscript" if w.text(n) == "sys.modules[__name__]" => {
                w.out.mark_partial();
                w.inside(n);
            }
            "attribute" => {
                let (name, via) = target(n, w);
                w.add(Kind::Access, name, &via, n, |w| w.inside_but(n, &["attribute"]));
            }
            "keyword_argument" => w.inside_but(n, &["name"]),
            "if_statement" | "elif_clause" | "conditional_expression" => step(Kind::Branch, n, w),
            "match_statement" => step(Kind::Match, n, w),
            "for_statement" => {
                step(Kind::Loop, n, w);
            }
            "while_statement" | "list_comprehension" | "set_comprehension" | "dictionary_comprehension" | "generator_expression" => step(Kind::Loop, n, w),
            "return_statement" | "yield" => step(Kind::Return, n, w),
            "raise_statement" => step(Kind::Raise, n, w),
            "try_statement" => step(Kind::Guard, n, w),
            "await" => step(Kind::Wait, n, w),
            "identifier" => {
                w.add(Kind::Name, w.text(n), "", n, |_| {});
            }
            _ => w.inside(n),
        }
    }
}

fn sign(written: &str) -> &str {
    match written {
        "and" => "&&",
        "or" => "||",
        "is" => "==",
        "is not" => "!=",
        other => other,
    }
}

fn step(kind: Kind, n: Node, w: &mut Walk) {
    w.add(kind, "", "", n, |w| w.inside(n));
}

fn declare(kind: Kind, n: Node, w: &mut Walk, fill: impl FnOnce(&mut Walk)) {
    let name = w.part(n, "name");
    let id = w.add(kind, name, "", n, fill);
    if is_open(name) {
        w.out.publish(id);
    }
}

fn is_open(name: &str) -> bool {
    !name.starts_with('_') || name.starts_with("__") && name.ends_with("__")
}

/// Callers may use the names of parameters, so they are part of it.
fn promise(n: Node, w: &mut Walk) {
    let mut takes = vec![];
    if let Some(p) = n.child_by_field_name("parameters") {
        let mut cursor = p.walk();
        for c in p.named_children(&mut cursor).filter(|c| c.kind() != "comment") {
            let written = match c.kind() {
                "default_parameter" => format!("{}?", w.part(c, "name")),
                "typed_default_parameter" => format!("{}: {}?", w.part(c, "name"), w.part(c, "type")),
                _ => w.text(c).to_string(),
            };
            takes.push(written);
        }
    }
    w.out.promise(&takes, w.part(n, "return_type"));
}

fn parameters(n: Node, w: &mut Walk) {
    let mut cursor = n.walk();
    for c in n.named_children(&mut cursor) {
        let name = match c.kind() {
            "identifier" => w.text(c),
            "default_parameter" | "typed_default_parameter" => w.part(c, "name"),
            // Whatever else is given has no name of its own.
            "list_splat_pattern" | "dictionary_splat_pattern" => "",
            "typed_parameter" => c.named_child(0).map_or("", |i| w.text(i)),
            _ => continue,
        };
        if matches!(name, "self" | "cls") {
            continue;
        }
        w.add(Kind::Param, if name.starts_with('*') { "" } else { name }, "", c, |w| {
            for part in ["type", "value"] {
                if let Some(p) = c.child_by_field_name(part) {
                    w.visit(p);
                }
            }
        });
    }
}

/// Every name in an annotation is a type.
fn types(n: Node, w: &mut Walk) {
    match n.kind() {
        "identifier" => {
            w.add(Kind::TypeUse, w.text(n), "", n, |_| {});
        }
        "attribute" => {
            let (name, via) = target(n, w);
            w.add(Kind::TypeUse, name, &via, n, |_| {});
        }
        // `"Order"`, for a type that is not there yet.
        "string" => {
            let name = w.text(n).trim_matches(['"', '\'']);
            if !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') {
                w.add(Kind::TypeUse, name, "", n, |_| {});
            }
        }
        _ => {
            let mut cursor = n.walk();
            for c in n.named_children(&mut cursor) {
                types(c, w);
            }
        }
    }
}

fn assign(n: Node, w: &mut Walk) {
    let Some(left) = n.child_by_field_name("left") else { return w.inside(n) };
    if !w.out.is_within(|k| matches!(k, Kind::Function | Kind::Closure | Kind::Type)) {
        unpacked(left, w);
    }
    let (name, via) = target(left, w);
    let fill = |w: &mut Walk| {
        w.inside_but(n, &["left"]);
    };
    let inside = w.out.is_within(|k| matches!(k, Kind::Function | Kind::Closure));
    let kind = match (left.kind(), w.out.current()) {
        ("identifier", Kind::Type) => Kind::Field,
        ("identifier", _) if inside => Kind::Local,
        ("identifier", _) => Kind::Constant,
        // What `__init__` gives the instance are its fields.
        ("attribute", _) if via == "this" && w.out.is_named_within(Kind::Function, "__init__") => Kind::Field,
        _ => {
            w.add(Kind::Change, name, &via, n, |w| w.inside(n));
            return;
        }
    };
    let id = w.add(kind, name, "", n, fill);
    if is_open(name) {
        w.out.publish(id);
    }
}

fn call(n: Node, w: &mut Walk) {
    let Some(function) = n.child_by_field_name("function") else { return w.inside(n) };
    let (name, via) = target(function, w);
    w.add_call(n, function, "object", name, &via);
}

/// A name, and what it is reached through when that is a plain name too.
fn target<'a>(n: Node, w: &Walk<'a>) -> (&'a str, String) {
    match n.kind() {
        "identifier" => (w.text(n), String::new()),
        "attribute" => {
            let via = n.child_by_field_name("object").and_then(|o| plain(o, w)).unwrap_or_default();
            (w.part(n, "attribute"), via)
        }
        _ => ("", String::new()),
    }
}

/// `self.orders` as `this.orders`; nothing for what is not a plain name.
fn plain(n: Node, w: &Walk) -> Option<String> {
    match n.kind() {
        "identifier" => Some(match w.text(n) {
            "self" | "cls" => "this".into(),
            name => name.into(),
        }),
        "attribute" => Some(format!("{}.{}", plain(n.child_by_field_name("object")?, w)?, w.part(n, "attribute"))),
        "call" if w.part(n, "function") == "super" => Some("super".into()),
        _ => None,
    }
}

/// Whatever a module brings in, others can take from it.
/// `a, b = …` gives a module both names.
fn unpacked(n: Node, w: &mut Walk) {
    if !matches!(n.kind(), "pattern_list" | "tuple_pattern" | "list_pattern") {
        return;
    }
    let mut cursor = n.walk();
    for c in n.named_children(&mut cursor) {
        let c = if c.kind() == "list_splat_pattern" { c.named_child(0).unwrap_or(c) } else { c };
        if c.kind() == "identifier" {
            let name = w.text(c);
            let id = w.add(Kind::Constant, name, "", c, |_| {});
            if is_open(name) {
                w.out.publish(id);
            }
        } else {
            unpacked(c, w);
        }
    }
}

fn passes_on(w: &Walk) -> bool {
    !w.out.is_within(|k| matches!(k, Kind::Function | Kind::Type))
}

fn import(n: Node, w: &mut Walk) {
    let mut cursor = n.walk();
    for c in n.named_children(&mut cursor) {
        let (module, here) = match c.kind() {
            "aliased_import" => (w.part(c, "name"), w.part(c, "alias")),
            _ => (w.text(c), w.text(c)),
        };
        w.out.import(module, &[("*", here)], lines(n).0, passes_on(w));
    }
}

fn import_from(n: Node, w: &mut Walk) {
    let module = w.part(n, "module_name");
    let mut names = vec![];
    let mut cursor = n.walk();
    for c in n.children_by_field_name("name", &mut cursor) {
        match c.kind() {
            "aliased_import" => names.push((w.part(c, "name"), w.part(c, "alias"))),
            _ => names.push((w.text(c), w.text(c))),
        }
    }
    if lexis_sitter::child(n, "wildcard_import").is_some() {
        names.push(("*", ""));
    }
    w.out.import(module, &names, lines(n).0, passes_on(w));
}
