//! What a macro is given. The grammar leaves it as loose tokens, so names,
//! members and paths are put together here. Reading it again as code would
//! find a little more and cost a parse for every macro.

use crate::meaning::{join, spelled};
use lexis_sitter::{Node, Walk};
use lexis_tree::Kind;

/// `made` is the struct these braces fill in.
pub fn tokens(tree: Node, made: Option<&str>, w: &mut Walk) {
    let mut cursor = tree.walk();
    let all: Vec<Node> = tree.children(&mut cursor).collect();
    let is = |i: usize, kind: &str| all.get(i).is_some_and(|t| t.kind() == kind);
    let opens = |i: usize, with: &str, w: &Walk| is(i, "token_tree") && w.text(all[i]).starts_with(with);
    let mut i = 0;
    while i < all.len() {
        let t = all[i];
        if !is_name(t) {
            if t.kind() == "token_tree" {
                tokens(t, None, w);
            } else if t.is_named() {
                w.visit(t);
            }
            i += 1;
            continue;
        }
        // A member of something that has no name of its own.
        let loose = i > 0 && is(i - 1, ".");
        let mut chain = vec![t];
        let mut dotted = false;
        while (is(i + 1, "::") || is(i + 1, ".")) && all.get(i + 2).is_some_and(|n| is_name(*n)) {
            dotted |= is(i + 1, ".");
            chain.push(all[i + 2]);
            i += 2;
        }
        i += 1;
        if loose {
            continue;
        }
        let last = chain[chain.len() - 1];
        if let Some(whole) = made.filter(|_| chain.len() == 1 && (is(i, ":") || is(i, ",") || i + 1 >= all.len())) {
            w.add(Kind::Access, w.text(last), whole, last, |_| {});
            if is(i, ":") {
                continue;
            }
        }
        let called = opens(i, "(", w);
        let fills = w.text(last).starts_with(|c: char| c.is_uppercase()) && opens(i, "{", w);
        let via = mention(&chain, dotted, called, w);
        if fills {
            tokens(all[i], Some(&join(&via, w.text(last))), w);
            i += 1;
        }
    }
}

fn is_name(t: Node) -> bool {
    matches!(t.kind(), "identifier" | "self" | "super" | "crate")
}

/// Add what a chain such as `self.order.total` or `Kind::Paid` mentions, and
/// say what leads to its last name.
fn mention(chain: &[Node], dotted: bool, called: bool, w: &mut Walk) -> String {
    let last = chain[chain.len() - 1];
    if chain.len() == 1 {
        if last.kind() == "identifier" {
            let kind = if called { Kind::Call } else { Kind::Name };
            w.add(kind, w.text(last), "", last, |_| {});
        }
        return String::new();
    }
    let steps: Vec<&str> = chain.iter().map(|n| w.text(*n)).collect();
    let (before, name) = (&steps[..steps.len() - 1], steps[steps.len() - 1]);
    let via = if dotted {
        before.iter().map(|s| if *s == "self" { "this" } else { s }).collect::<Vec<_>>().join(".")
    } else {
        spelled(before, last, w)
    };
    // What is gone through on the way is used too.
    for (i, step) in before.iter().enumerate().skip(1) {
        if dotted || step.starts_with(|c: char| c.is_uppercase()) {
            let through: Vec<&str> = before[..i].iter().map(|s| if *s == "self" { "this" } else { s }).collect();
            let kind = if dotted { Kind::Access } else { Kind::Name };
            w.add(kind, step, &through.join("."), chain[i], |_| {});
        }
    }
    if !dotted && before[0] != "Self" && before[0].starts_with(|c: char| c.is_uppercase()) {
        w.add(Kind::Name, before[0], "", chain[0], |_| {});
    } else if dotted && chain[0].kind() == "identifier" {
        w.add(Kind::Name, before[0], "", chain[0], |_| {});
    }
    let kind = match (called, dotted) {
        (true, _) => Kind::Call,
        (false, true) => Kind::Access,
        (false, false) => Kind::Name,
    };
    w.add(kind, name, &via, last, |_| {});
    via
}
