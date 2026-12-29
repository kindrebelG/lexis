use crate::{Kind, Unit};
use std::fmt::Write;

/// The unit as pseudo code: the same for the same idea in any language.
pub fn outline(unit: &Unit) -> String {
    let mut out = String::new();
    for i in &unit.imports {
        let names: Vec<&str> = i.names.iter().map(|n| unit.word(n.name)).collect();
        let _ = writeln!(out, "{} {} from {}", if i.passed_on { "pass on" } else { "use" }, names.join(", "), unit.word(i.module));
    }
    for child in unit.children(0) {
        write_node(unit, child, 0, &mut out);
    }
    out
}

fn write_node(unit: &Unit, id: u32, depth: usize, out: &mut String) {
    let node = &unit.nodes[id as usize];
    let label = match node.kind {
        // Mentions carry no structure of their own.
        Kind::Name | Kind::Access | Kind::TypeUse | Kind::Weigh | Kind::Value => {
            return unit.children(id).for_each(|c| write_node(unit, c, depth, out));
        }
        Kind::Space => "space",
        Kind::Extension => "more of",
        Kind::Type => "type",
        Kind::Contract => "contract",
        Kind::Choice => "choice",
        Kind::Alias => "alias",
        Kind::Function => "function",
        Kind::Field => "field",
        Kind::Variant => "variant",
        Kind::Param => "takes",
        Kind::Constant => "constant",
        Kind::Local => "let",
        Kind::Closure => "do",
        Kind::Call => "call",
        Kind::Make => "make",
        Kind::Branch => "if",
        Kind::Match => "match",
        Kind::Loop => "each",
        Kind::Return => "return",
        Kind::Raise => "fail",
        Kind::Guard => "guard",
        Kind::Wait => "wait",
        Kind::Change => "change",
        Kind::Parent => "is a",
    };
    let _ = write!(out, "{}{}{label}", "  ".repeat(depth), if node.open { "open " } else { "" });
    let (name, via) = (unit.word(node.name), unit.word(node.via));
    match (name, via) {
        ("", _) => {}
        (_, "") => { let _ = write!(out, " {name}"); }
        _ => { let _ = write!(out, " {via}.{name}"); }
    }
    // More of a type names it once already.
    let said = |c: &u32| node.kind == Kind::Extension && unit.name(*c) == name;
    let types: Vec<&str> = unit.children(id).filter(|c| unit.nodes[*c as usize].kind == Kind::TypeUse && !said(c)).map(|c| unit.name(c)).collect();
    if !types.is_empty() {
        let _ = write!(out, ": {}", types.join(" "));
    }
    out.push('\n');
    unit.children(id).for_each(|c| write_node(unit, c, depth + 1, out));
}
