//! What Go syntax means.

use lexis_sitter::{lines, Meaning, Node, Walk};
use lexis_tree::Kind;

pub struct Script;

impl Meaning for Script {
    fn node(&self, n: Node, w: &mut Walk) {
        match n.kind() {
            "comment" | "package_clause" => {}
            "interpreted_string_literal" | "raw_string_literal" | "int_literal" | "float_literal" | "true" | "false" | "nil" => w.add_value(n),
            "binary_expression" => w.add_weighing(n, w.part(n, "operator")),
            "unary_expression" if w.part(n, "operator") == "!" => w.add_weighing(n, "!"),
            "import_spec" => {
                let module = w.part(n, "path").trim_matches(['"', '`']);
                let here = match w.part(n, "name") {
                    "" => package(module),
                    "." => "",
                    "_" => return,
                    name => name,
                };
                w.out.import(module, &[("*", here)], lines(n).0, false);
            }
            "type_spec" | "type_alias" => {
                let kind = match n.child_by_field_name("type").map(|t| t.kind()) {
                    Some("struct_type") => Kind::Type,
                    Some("interface_type") => Kind::Contract,
                    _ => Kind::Alias,
                };
                declare(kind, n, w);
            }
            "type_elem" if w.out.current() == Kind::Contract => {
                let (name, via) = n.named_child(0).map(|t| target(t, w)).unwrap_or_default();
                w.add(Kind::Parent, name, &via, n, |_| {});
            }
            "function_declaration" | "method_elem" => declare(Kind::Function, n, w),
            "method_declaration" => {
                let receiver = n.child_by_field_name("receiver").and_then(|r| r.named_child(0));
                let of = receiver.and_then(|r| r.child_by_field_name("type")).map(|t| target(t, w)).unwrap_or_default();
                w.add(Kind::Extension, of.0, &of.1, n, |w| {
                    let name = w.part(n, "name");
                    let id = w.add(Kind::Function, name, "", n, |w| {
                        // The instance goes by a name of its own here.
                        if let Some(r) = receiver {
                            w.visit(r);
                        }
                        promise(n, w);
                        w.inside_but(n, &["receiver", "name"]);
                    });
                    if is_open(name) {
                        w.out.publish(id);
                    }
                });
            }
            "field_declaration" => {
                let mut cursor = n.walk();
                let names: Vec<Node> = n.children_by_field_name("name", &mut cursor).collect();
                if names.is_empty() {
                    // An embedded type lends its members.
                    let (name, via) = n.child_by_field_name("type").map(|t| target(t, w)).unwrap_or_default();
                    w.add(Kind::Parent, name, &via, n, |_| {});
                }
                each(Kind::Field, &names, n, w);
            }
            "parameter_declaration" | "variadic_parameter_declaration" => {
                let mut cursor = n.walk();
                let names: Vec<Node> = n.children_by_field_name("name", &mut cursor).collect();
                if names.is_empty() {
                    return w.inside(n);
                }
                each(Kind::Param, &names, n, w);
            }
            "const_spec" | "var_spec" => {
                let mut cursor = n.walk();
                let names: Vec<Node> = n.children_by_field_name("name", &mut cursor).filter(|c| c.is_named()).collect();
                let kind = if w.out.is_within(|k| matches!(k, Kind::Function | Kind::Closure)) { Kind::Local } else { Kind::Constant };
                each(kind, &names, n, w);
            }
            "short_var_declaration" => {
                let left: Vec<Node> = n.child_by_field_name("left").map(|l| { let mut c = l.walk(); l.named_children(&mut c).collect() }).unwrap_or_default();
                // With several names, the first is what the call is made for.
                let Some(first) = left.first() else { return };
                w.add(Kind::Local, w.text(*first), "", n, |w| w.inside_but(n, &["left"]));
                for other in &left[1..] {
                    w.add(Kind::Local, w.text(*other), "", *other, |_| {});
                }
            }
            "func_literal" => {
                w.add(Kind::Closure, "", "", n, |w| w.inside(n));
            }
            "call_expression" => call(n, w),
            "composite_literal" => {
                let (name, via) = n.child_by_field_name("type").map(|t| target(t, w)).unwrap_or_default();
                w.add(Kind::Make, name, &via, n, |w| {
                    if name.is_empty() {
                        w.inside(n);
                    } else {
                        w.inside_but(n, &["type"]);
                    }
                });
            }
            "keyed_element" => {
                if let Some(value) = n.named_child(n.named_child_count().saturating_sub(1) as u32) {
                    w.visit(value);
                }
            }
            "if_statement" => step(Kind::Branch, n, w),
            "expression_switch_statement" | "type_switch_statement" | "select_statement" => step(Kind::Match, n, w),
            "for_statement" => step(Kind::Loop, n, w),
            "return_statement" => step(Kind::Return, n, w),
            "defer_statement" => step(Kind::Guard, n, w),
            "assignment_statement" => {
                let left = n.child_by_field_name("left").and_then(|l| l.named_child(0));
                let (name, via) = left.map(|l| target(l, w)).unwrap_or_default();
                w.add(Kind::Change, name, &via, n, |w| w.inside(n));
            }
            "selector_expression" => {
                let (name, via) = target(n, w);
                w.add(Kind::Access, name, &via, n, |w| w.inside_but(n, &["field"]));
            }
            "type_identifier" | "qualified_type" => {
                let (name, via) = target(n, w);
                w.add(Kind::TypeUse, name, &via, n, |_| {});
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

fn is_open(name: &str) -> bool {
    name.starts_with(|c: char| c.is_uppercase())
}

fn declare(kind: Kind, n: Node, w: &mut Walk) {
    let name = w.part(n, "name");
    let id = w.add(kind, name, "", n, |w| {
        if kind == Kind::Function {
            promise(n, w);
        }
        w.inside_but(n, &["name", "type_parameters"]);
    });
    if is_open(name) {
        w.out.publish(id);
    }
}

fn promise(n: Node, w: &mut Walk) {
    let mut takes = vec![];
    if let Some(p) = n.child_by_field_name("parameters") {
        let mut cursor = p.walk();
        for c in p.named_children(&mut cursor).filter(|c| c.kind().ends_with("parameter_declaration")) {
            let mut names = c.walk();
            let many = c.children_by_field_name("name", &mut names).count().max(1);
            let written = if c.kind().starts_with("variadic") { format!("...{}", w.part(c, "type")) } else { w.part(c, "type").to_string() };
            takes.extend(std::iter::repeat_n(written, many));
        }
    }
    w.out.promise(&takes, w.part(n, "result"));
}

/// `a, b int` declares two things.
fn each(kind: Kind, names: &[Node], n: Node, w: &mut Walk) {
    for name in names {
        let name = w.text(*name);
        let id = w.add(kind, name, "", n, |w| {
            if kind == Kind::Field {
                w.out.promise(&[], w.part(n, "type"));
            }
            w.inside_but(n, &["name"]);
        });
        if is_open(name) && kind != Kind::Param {
            w.out.publish(id);
        }
    }
}

fn call(n: Node, w: &mut Walk) {
    let Some(function) = n.child_by_field_name("function") else { return w.inside(n) };
    let (name, via) = target(function, w);
    w.add_call(n, function, "operand", name, &via);
}

fn target<'a>(n: Node, w: &Walk<'a>) -> (&'a str, String) {
    match n.kind() {
        "identifier" | "type_identifier" | "field_identifier" => (w.text(n), String::new()),
        "selector_expression" => (w.part(n, "field"), n.child_by_field_name("operand").and_then(|o| plain(o, w)).unwrap_or_default()),
        "qualified_type" => (w.part(n, "name"), w.part(n, "package").into()),
        "generic_type" => n.child_by_field_name("type").map(|t| target(t, w)).unwrap_or_default(),
        "pointer_type" | "parenthesized_type" | "unary_expression" | "parenthesized_expression" => n.named_child(0).map(|t| target(t, w)).unwrap_or_default(),
        _ => ("", String::new()),
    }
}

fn plain(n: Node, w: &Walk) -> Option<String> {
    match n.kind() {
        "identifier" => Some(w.text(n).into()),
        "selector_expression" => Some(format!("{}.{}", plain(n.child_by_field_name("operand")?, w)?, w.part(n, "field"))),
        "parenthesized_expression" | "unary_expression" => plain(n.named_child(0)?, w),
        _ => None,
    }
}

/// What a package is called when nobody says otherwise.
fn package(module: &str) -> &str {
    let mut parts = module.rsplit('/');
    let last = parts.next().unwrap_or(module);
    let is_version = last.len() > 1 && last.starts_with('v') && last[1..].bytes().all(|b| b.is_ascii_digit());
    let name = if is_version { parts.next().unwrap_or(last) } else { last };
    name.split(".v").next().unwrap_or(name).trim_start_matches("go-")
}
