//! The formats a packet is made from: five languages in which code can be told
//! from everything else without parsing. An explicit list, because every
//! format that is not on it would have to prove that its prose, its keys and
//! its values cannot pass for identifiers. Not on it, on purpose: TSX, JSX and
//! templates (visible text stands between the tags without quotes), shells
//! (paths and words are bare), data and configuration formats, and languages
//! nobody has written down the rules for.

use crate::adapters::languages::{GO, JAVA, PYTHON, RUST, TS};
use crate::core::reading::strict::{Grammar, Holes, Markup, Quote};
use crate::ports::CodeCatalog;

pub struct PacketLanguages;

impl CodeCatalog for PacketLanguages {
    fn grammar_of(&self, path: &str) -> Option<&'static Grammar> {
        let (stem, extension) = path.rsplit('/').next()?.rsplit_once('.')?;
        if stem.is_empty() {
            return None;
        }
        Some(match extension.to_ascii_lowercase().as_str() {
            "py" | "pyi" => &PYTHON_CODE,
            // JSX is not allowed in these...
            "ts" | "mts" | "cts" => &TYPESCRIPT_CODE,
            // ...but common in these.
            "js" | "mjs" | "cjs" => &JAVASCRIPT_CODE,
            "go" => &GO_CODE,
            "rs" => &RUST_CODE,
            "java" => &JAVA_CODE,
            _ => return None,
        })
    }
}

const fn quote(open: &'static str, escapes: bool, lines: bool, holes: Holes) -> Quote {
    Quote { open, close: open, escapes, lines, holes }
}

static PYTHON_CODE: Grammar = Grammar {
    lang: &PYTHON,
    line_comment: "#",
    block_comments: None,
    quotes: &[
        quote("\"\"\"", true, true, Holes::Prefixed),
        quote("'''", true, true, Holes::Prefixed),
        quote("\"", true, false, Holes::Prefixed),
        quote("'", true, false, Holes::Prefixed),
    ],
    prefixes: "rRbBuUfFtT",
    hashed: false,
    lifetimes: false,
    patterns: false,
    markup: Markup::Never,
    joins: true,
    early_escapes: false,
};

const SCRIPT_QUOTES: &[Quote] =
    &[quote("\"", true, false, Holes::None), quote("'", true, false, Holes::None), quote("`", true, true, Holes::Dollar)];

const fn script(markup: Markup) -> Grammar {
    Grammar {
        lang: &TS,
        line_comment: "//",
        block_comments: Some(false),
        quotes: SCRIPT_QUOTES,
        prefixes: "",
        hashed: false,
        lifetimes: false,
        patterns: true,
        markup,
        joins: false,
        early_escapes: false,
    }
}

static TYPESCRIPT_CODE: Grammar = script(Markup::Never);
static JAVASCRIPT_CODE: Grammar = script(Markup::AsValue);

static GO_CODE: Grammar = Grammar {
    lang: &GO,
    line_comment: "//",
    block_comments: Some(false),
    quotes: &[quote("`", false, true, Holes::None), quote("\"", true, false, Holes::None), quote("'", true, false, Holes::None)],
    prefixes: "",
    hashed: false,
    lifetimes: false,
    patterns: false,
    markup: Markup::Never,
    joins: false,
    early_escapes: false,
};

static RUST_CODE: Grammar = Grammar {
    lang: &RUST,
    line_comment: "//",
    block_comments: Some(true),
    quotes: &[quote("\"", true, true, Holes::None)],
    prefixes: "bc",
    hashed: true,
    lifetimes: true,
    patterns: false,
    markup: Markup::InMacros,
    joins: false,
    early_escapes: false,
};

static JAVA_CODE: Grammar = Grammar {
    lang: &JAVA,
    line_comment: "//",
    block_comments: Some(false),
    quotes: &[quote("\"\"\"", true, true, Holes::Escaped), quote("\"", true, false, Holes::Escaped), quote("'", true, false, Holes::None)],
    prefixes: "",
    hashed: false,
    lifetimes: false,
    patterns: false,
    markup: Markup::Never,
    joins: false,
    early_escapes: true,
};
