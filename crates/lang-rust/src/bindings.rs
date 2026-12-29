//! The names a function gives: parameters, `let`, and patterns. Each says what
//! it stands for where that can be seen, so members can be found through it.

use crate::meaning::{base, each, join, qualifiers};
use lexis_sitter::{Node, Walk};
use lexis_tree::Kind;

/// Visit what a value is taken from, and say which node stands for it.
pub fn source(value: Option<Node>, w: &mut Walk) -> Option<u32> {
    let first = w.out.next();
    w.visit(value?);
    (w.out.next() > first).then_some(first)
}

/// A name given inside a function, standing for the value of `like`.
pub fn give(kind: Kind, n: Node, like: Option<u32>, w: &mut Walk) {
    let id = w.add(kind, w.text(n), "", n, |_| {});
    if let Some(like) = like {
        w.out.like(id, like);
    }
}

/// The names a pattern gives, and what it mentions. `like` stands for the
/// value the pattern takes apart.
pub fn pattern(n: Node, like: Option<u32>, w: &mut Walk) {
    match n.kind() {
        // By Rust's naming, a capital is something that exists already.
        "identifier" if w.text(n).starts_with(|c: char| c.is_uppercase()) => w.visit(n),
        "identifier" => give(Kind::Local, n, like, w),
        "mut_pattern" | "ref_pattern" | "reference_pattern" | "captured_pattern" | "or_pattern" | "slice_pattern" => {
            each(n, |c| pattern(c, like, w));
        }
        "tuple_pattern" => each(n, |c| pattern(c, None, w)),
        "tuple_struct_pattern" => {
            let Some(of) = n.child_by_field_name("type") else { return };
            let first = w.out.next();
            let like = match w.text(of) {
                // What the standard wrappers hold is what their type names.
                "Some" | "Ok" => like,
                "Err" => None,
                _ => {
                    w.visit(of);
                    Some(first)
                }
            };
            let mut cursor = n.walk();
            let parts: Vec<Node> = n.named_children(&mut cursor).filter(|c| c.id() != of.id()).collect();
            let like = like.filter(|_| parts.len() == 1);
            parts.into_iter().for_each(|c| pattern(c, like, w));
        }
        "struct_pattern" => {
            let (name, via) = n.child_by_field_name("type").map(|t| base(t, w)).unwrap_or_default();
            if let Some(t) = n.child_by_field_name("type") {
                w.add(Kind::TypeUse, name, &via, t, |w| qualifiers(t, w));
            }
            let whole = join(&via, name);
            each(n, |c| field_pattern(c, &whole, w));
        }
        "_" | "remaining_field_pattern" => {}
        _ => w.visit(n),
    }
}

fn field_pattern(n: Node, whole: &str, w: &mut Walk) {
    let Some(name) = n.child_by_field_name("name") else { return };
    let field = w.add(Kind::Access, w.text(name), whole, name, |_| {});
    match n.child_by_field_name("pattern") {
        Some(p) => pattern(p, Some(field), w),
        None => give(Kind::Local, name, Some(field), w),
    }
}

pub fn parameter(n: Node, w: &mut Walk) {
    let Some(mut p) = n.child_by_field_name("pattern") else { return w.inside(n) };
    while p.kind() == "mut_pattern" {
        let Some(inner) = p.named_child(p.named_child_count().saturating_sub(1) as u32) else { break };
        p = inner;
    }
    let simple = p.kind() == "identifier";
    let name = if simple { w.text(p) } else { "" };
    w.add(Kind::Param, name, "", n, |w| w.inside_but(n, &["pattern"]));
    if !simple {
        pattern(p, None, w);
    }
}

pub fn let_binding(n: Node, w: &mut Walk) {
    let Some(mut p) = n.child_by_field_name("pattern") else { return w.inside(n) };
    while p.kind() == "mut_pattern" {
        let Some(inner) = p.named_child(p.named_child_count().saturating_sub(1) as u32) else { break };
        p = inner;
    }
    if p.kind() == "identifier" {
        w.add(Kind::Local, w.text(p), "", n, |w| w.inside_but(n, &["pattern"]));
        return;
    }
    // The type is written for the whole, not for each part.
    if let Some(t) = n.child_by_field_name("type") {
        w.visit(t);
    }
    let value = source(n.child_by_field_name("value"), w);
    pattern(p, value, w);
    if let Some(other) = n.child_by_field_name("alternative") {
        w.visit(other);
    }
}

pub fn match_arm(arm: Node, value: Option<u32>, w: &mut Walk) {
    if arm.kind() != "match_arm" {
        return w.visit(arm);
    }
    if let Some(head) = arm.child_by_field_name("pattern") {
        let condition = head.child_by_field_name("condition");
        each(head, |c| {
            if condition.is_none_or(|g| g.id() != c.id()) {
                pattern(c, value, w);
            }
        });
        if let Some(condition) = condition {
            w.visit(condition);
        }
    }
    if let Some(result) = arm.child_by_field_name("value") {
        w.visit(result);
    }
}
