//! Documents as source text in five languages. The text is only ever scanned,
//! never compiled or run.

use crate::generate::{paths, Case, Doc, Function, Layout, Step, Tongue};

/// How the text is laid out. Loose text differs only in white space.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dress {
    Tidy,
    Loose,
}

/// Every document as (path, text), by document.
pub fn render(case: &Case, layout: Layout, dress: Dress) -> Vec<(String, String)> {
    let places = paths(case, layout);
    let texts = case.docs.iter().enumerate().map(|(i, d)| document(d, &places[i], &uses(case, d, &places), dress));
    places.iter().cloned().zip(texts).collect()
}

/// (path, type name) of each import; only documents in the same language.
fn uses(case: &Case, doc: &Doc, places: &[String]) -> Vec<(String, String)> {
    doc.uses.iter().filter(|&&u| case.docs[u].tongue == doc.tongue).map(|&u| (places[u].clone(), type_name(&case.docs[u]))).collect()
}

fn type_name(d: &Doc) -> String {
    let role = format!("{:?}", d.role);
    pascal(&[&d.subject, &role])
}

fn capital(w: &str) -> String {
    w[..1].to_ascii_uppercase() + &w[1..]
}

fn pascal(words: &[&str]) -> String {
    words.iter().map(|w| capital(w)).collect()
}

fn camel(words: &[&str]) -> String {
    words[0].to_string() + &pascal(&words[1..])
}

fn document(d: &Doc, path: &str, uses: &[(String, String)], dress: Dress) -> String {
    let t = d.tongue;
    let place = path.strip_prefix("src/").unwrap_or(path);
    let place = &place[..place.rfind('.').unwrap_or(place.len())];
    let home = &place[..place.rfind('/').unwrap_or(0)];
    let kind = type_name(d);
    let mut out = String::new();
    let mut line = |indent: usize, text: String| {
        out.push_str(&" ".repeat(indent * if dress == Dress::Loose { 3 } else { 4 }));
        out.push_str(&text);
        out.push_str(if dress == Dress::Loose { " \n\n" } else { "\n" });
    };
    match t {
        Tongue::Java => line(0, format!("package app.{};", home.replace('/', "."))),
        Tongue::Go => line(0, format!("package {}", home.rsplit('/').next().unwrap_or("app"))),
        _ => {}
    }
    for (from, name) in uses {
        let from = &from.strip_prefix("src/").unwrap_or(from)[..];
        let from = &from[..from.rfind('.').unwrap_or(from.len())];
        line(0, match t {
            Tongue::Python => format!("from app.{} import {name}", from.replace('/', ".")),
            Tongue::TypeScript => format!("import {{ {name} }} from \"{}{from}\";", "../".repeat(home.split('/').count())),
            Tongue::Go => format!("import \"app/{}\"", from.rsplit_once('/').map_or(from, |x| x.0)),
            Tongue::Rust => format!("use crate::{}::{name};", from.replace('/', "::")),
            Tongue::Java => format!("import app.{};", from.replace('/', ".")),
        });
    }
    // Only Java and Python keep their functions inside the type.
    let depth = match t {
        Tongue::Python => {
            line(0, format!("class {kind}:"));
            1
        }
        Tongue::Java => {
            line(0, format!("public class {kind} {{"));
            1
        }
        Tongue::TypeScript => {
            line(0, format!("export interface {kind} {{ id: string }}"));
            0
        }
        Tongue::Go => {
            line(0, format!("type {kind} struct {{}}"));
            0
        }
        Tongue::Rust => {
            line(0, format!("pub struct {kind};"));
            0
        }
    };
    for f in &d.functions {
        function(f, t, depth, &mut line);
    }
    if t == Tongue::Java {
        line(0, "}".into());
    }
    out
}

fn function(f: &Function, t: Tongue, depth: usize, line: &mut impl FnMut(usize, String)) {
    let snake = matches!(t, Tongue::Python | Tongue::Rust);
    let name = |words: &[&str]| if snake { words.join("_") } else { camel(words) };
    let own = name(&[&f.verb, &f.object]);
    let hash = if t == Tongue::Python { "#" } else { "//" };
    line(depth, format!("{hash} {}", f.note.join(" ")));
    let typed = |sep: &str, before: bool| {
        let one = |w: &String| if before { format!("{} {w}", capital(w)) } else { format!("{w}{sep}{}", capital(w)) };
        f.takes.iter().map(one).collect::<Vec<_>>().join(", ")
    };
    line(depth, match t {
        Tongue::Python => format!("def {own}(self, {}):", f.takes.join(", ")),
        Tongue::TypeScript => format!("export function {own}({}) {{", typed(": ", false)),
        Tongue::Go => format!("func {}({}) {{", capital(&own), typed(" ", false)),
        Tongue::Rust => format!("pub fn {own}({}) {{", typed(": &", false)),
        Tongue::Java => format!("public void {own}({}) {{", typed("", true)),
    });
    let end = if matches!(t, Tongue::Python | Tongue::Go) { "" } else { ";" };
    let bind = match t {
        Tongue::Python => "",
        Tongue::TypeScript => "const ",
        Tongue::Rust => "let ",
        Tongue::Java => "var ",
        Tongue::Go => "",
    };
    let is = if t == Tongue::Go { ":=" } else { "=" };
    for (i, step) in f.steps.iter().enumerate() {
        let x = format!("v{i}");
        line(depth + 1, match step {
            Step::Take(on, field) => format!("{bind}{x} {is} {on}.{field}{end}"),
            Step::Guard(on, field) => match t {
                Tongue::Python => format!("if not {on}.{field}: return"),
                Tongue::Go | Tongue::Rust => format!("if !{on}.{field} {{ return }}"),
                _ => format!("if (!{on}.{field}) return;"),
            },
            Step::Call(verb, object, on) => format!("{}({on}){end}", name(&[verb, object])),
            Step::Machine(a, b, on) => format!("{bind}{x} {is} {}({on}){end}", name(&[a, b])),
        });
    }
    let log = match t {
        Tongue::Rust => "info!",
        _ => "log",
    };
    line(depth + 1, format!("{log}(\"{}\"){end}", f.message.join(" ")));
    if t != Tongue::Python {
        line(depth, "}".into());
    }
}
