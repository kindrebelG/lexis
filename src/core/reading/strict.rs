//! Telling code from everything else, or refusing to. For packets, where a
//! word of prose counted as an identifier is worse than a file left out. The
//! plain scanner is the other way round: it always goes on somehow.
//!
//! This is a lexer, not a parser. It knows how comments, strings, characters,
//! patterns and templates begin and end, blanks them, and refuses a file when
//! it meets something it cannot place. It does not know what the code means:
//! an identifier may itself be a name somebody wants to keep private.

use crate::core::reading::language::Lang;
use crate::core::reading::scanner::{blanked, Bare, Origin};
use std::ops::Range;

/// A kind of quoted text.
pub struct Quote {
    pub open: &'static str,
    pub close: &'static str,
    /// A backslash takes the next character with it.
    pub escapes: bool,
    /// May go on over lines.
    pub lines: bool,
    pub holes: Holes,
}

/// Places inside a string that hold code again.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Holes {
    None,
    /// `${ … }`
    Dollar,
    /// `{ … }`, but only after a prefix with an `f` or a `t`.
    Prefixed,
    /// `\{ … }`: not followed, so the file is refused.
    Escaped,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Markup {
    Never,
    /// Elements may stand where a value is expected.
    AsValue,
    /// Elements may be the argument of a macro.
    InMacros,
}

/// How a language separates code from the rest.
pub struct Grammar {
    pub lang: &'static Lang,
    pub line_comment: &'static str,
    /// `/* … */`, and whether one may contain another.
    pub block_comments: Option<bool>,
    /// The first that fits is taken.
    pub quotes: &'static [Quote],
    /// Letters that may stand directly before a quote and belong to it.
    pub prefixes: &'static str,
    /// `r#"…"#` with any number of hashes.
    pub hashed: bool,
    /// A single quote begins a character or a lifetime.
    pub lifetimes: bool,
    /// A slash divides or begins a pattern.
    pub patterns: bool,
    pub markup: Markup,
    /// A backslash at the end of a line joins it with the next.
    pub joins: bool,
    /// `"` counts as the character itself, everywhere.
    pub early_escapes: bool,
}

/// Why a file cannot be told apart.
pub type Refusal = &'static str;

/// The text with everything blanked that is not code.
pub fn code(text: &str, grammar: &Grammar) -> Result<Bare, Refusal> {
    let mut lexer = Lexer { text: text.as_bytes(), at: 0, grammar, regions: vec![], silent: 0 };
    if grammar.early_escapes && escapes_syntax(text) {
        return Err("an escape that stands for syntax");
    }
    lexer.head()?;
    lexer.code(false)?;
    let bare = blanked(text, &lexer.regions, false);
    // Names of branches stand beside these without quotes.
    if bare.code.lines().any(|l| ["<<<<<<<", ">>>>>>>", "|||||||"].iter().any(|m| l.starts_with(m))) {
        return Err("a merge conflict");
    }
    Ok(bare)
}

/// (identifier, place) in blanked code. Splits like the plain scanner.
pub fn identifiers(code: &str, mut emit: impl FnMut(&str, usize)) {
    let b = code.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let start = i;
        if b[i].is_ascii_alphabetic() || b[i] == b'_' || b[i] == b'$' {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_' || b[i] == b'$') {
                i += 1;
            }
            emit(&code[start..i], start);
        } else if b[i].is_ascii_digit() {
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b"_$.".contains(&b[i])) {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
}

/// Does the text write a quote, a backslash, a comment mark or a line break
/// as `\u….`?
fn escapes_syntax(text: &str) -> bool {
    text.match_indices("\\u").any(|(at, _)| {
        let hex = text[at + 1..].trim_start_matches('u');
        ["0022", "0027", "005c", "002a", "002f", "000a", "000d"].iter().any(|h| hex.get(..4).is_some_and(|x| x.eq_ignore_ascii_case(h)))
    })
}

/// What came before, as far as a slash or a `<` depends on it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Before {
    /// Something that has a value: a name, a number, a closing bracket.
    Value,
    /// Something that waits for a value, or nothing.
    Open,
    /// `.`, so that the next word is a member and not a keyword.
    Dot,
    /// `}` of a block or an object, and `x++`: could be either.
    Unclear,
}

/// Words after which a value is expected.
const EXPECTING: &[&str] = &[
    "return", "typeof", "case", "in", "of", "delete", "void", "instanceof", "new", "throw", "do", "else", "yield", "await", "default", "extends",
];
/// Words whose brackets are followed by a statement, not an operator.
const CONTROL: &[&str] = &["if", "while", "for", "with"];

/// Strings within holes of strings. Nobody writes this many, and each takes
/// room on the stack.
const DEEPEST: usize = 40;

struct Lexer<'a> {
    text: &'a [u8],
    at: usize,
    grammar: &'a Grammar,
    regions: Vec<(Range<usize>, Origin)>,
    /// Inside the hole of a string, which is blanked as a whole.
    silent: usize,
}

fn starts_word(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'$' || b >= 0x80
}

fn in_word(b: u8) -> bool {
    starts_word(b) || b.is_ascii_digit()
}

impl<'a> Lexer<'a> {
    fn here(&self, mark: &str) -> bool {
        self.text[self.at..].starts_with(mark.as_bytes())
    }

    fn byte(&self, ahead: usize) -> Option<u8> {
        self.text.get(self.at + ahead).copied()
    }

    /// Where a mark comes next, from `from` on.
    fn find(&self, mark: &str, from: usize) -> Option<usize> {
        let rest = self.text.get(from..)?;
        rest.windows(mark.len()).position(|w| w == mark.as_bytes()).map(|n| from + n)
    }

    fn line_end(&self) -> usize {
        self.find("\n", self.at).unwrap_or(self.text.len())
    }

    fn region(&mut self, from: usize, origin: Origin) {
        if self.silent == 0 {
            self.regions.push((from..self.at, origin));
        }
    }

    /// A byte order mark, a `#!` line and a manifest in front of the code.
    fn head(&mut self) -> Result<(), Refusal> {
        if self.here("\u{feff}") {
            self.at = "\u{feff}".len();
            self.region(0, Origin::Comment);
        }
        if self.here("#!") && !self.here("#![") {
            let from = self.at;
            self.at = self.line_end();
            self.region(from, Origin::Comment);
        }
        let rest = &self.text[self.at..];
        let first = rest.iter().position(|b| !b.is_ascii_whitespace()).unwrap_or(rest.len());
        if rest[first..].starts_with(b"---") { Err("a manifest before the code") } else { Ok(()) }
    }

    /// Code up to the end, or up to and with the bracket that closes a hole.
    fn code(&mut self, hole: bool) -> Result<(), Refusal> {
        let g = self.grammar;
        let mut before = Before::Open;
        // For every open `(`: is it that of an `if` or a loop?
        let mut brackets: Vec<bool> = vec![];
        let mut control = false;
        let mut depth = 0usize;
        while let Some(c) = self.byte(0) {
            let from = self.at;
            if c.is_ascii_whitespace() {
                self.at += 1;
                continue;
            }
            if self.comment()? {
                continue;
            }
            if g.hashed && b"rbc".contains(&c) && self.hashed()? {
                before = Before::Value;
                continue;
            }
            if starts_word(c) {
                while self.byte(0).is_some_and(in_word) {
                    self.at += 1;
                }
                let word = std::str::from_utf8(&self.text[from..self.at]).unwrap_or("");
                if self.prefixes(word) {
                    self.quoted(from, word)?;
                    before = Before::Value;
                    continue;
                }
                let member = before == Before::Dot;
                control = !member && (CONTROL.contains(&word) || control && word == "await");
                before = if !member && EXPECTING.contains(&word) { Before::Open } else { Before::Value };
                if g.markup == Markup::InMacros && self.here("!") && self.element_in_macro() {
                    return Err("markup in a macro");
                }
                continue;
            }
            let after_control = std::mem::take(&mut control);
            if c.is_ascii_digit() {
                while self.byte(0).is_some_and(|b| in_word(b) || b == b'.') {
                    self.at += 1;
                }
                before = Before::Value;
                continue;
            }
            if g.lifetimes && c == b'\'' {
                self.character()?;
                before = Before::Value;
                continue;
            }
            if g.quotes.iter().any(|q| self.here(q.open)) {
                self.quoted(from, "")?;
                before = Before::Value;
                continue;
            }
            before = match c {
                b'/' if g.patterns => match before {
                    Before::Value => Before::Open,
                    Before::Open => {
                        self.pattern()?;
                        before = Before::Value;
                        continue;
                    }
                    _ => return Err("a slash that may divide or begin a pattern"),
                },
                b'<' if g.patterns && self.here("<!--") => return Err("an HTML comment"),
                b'<' if g.markup == Markup::AsValue && before != Before::Value && self.byte(1).is_some_and(|b| starts_word(b) || b == b'>') => {
                    return Err("markup");
                }
                b'(' => {
                    brackets.push(after_control);
                    Before::Open
                }
                b')' => {
                    if brackets.pop().unwrap_or(false) { Before::Open } else { Before::Value }
                }
                b'{' => {
                    depth += 1;
                    Before::Open
                }
                b'}' if hole && depth == 0 => {
                    self.at += 1;
                    return Ok(());
                }
                b'}' => {
                    depth = depth.saturating_sub(1);
                    Before::Unclear
                }
                b']' => Before::Value,
                b'.' if self.here("...") => {
                    self.at += 2;
                    Before::Open
                }
                b'.' => Before::Dot,
                // `x!` asserts, `!x` negates.
                b'!' if before == Before::Value && self.byte(1) != Some(b'=') => Before::Value,
                b'+' | b'-' if self.byte(1) == Some(c) => {
                    self.at += 1;
                    if before == Before::Value { Before::Unclear } else { Before::Open }
                }
                b'\\' if g.joins && matches!(self.byte(1), Some(b'\n' | b'\r')) => before,
                b'\\' => return Err("an escape outside a string"),
                _ => Before::Open,
            };
            self.at += 1;
        }
        if hole { Err("a string that is never closed") } else { Ok(()) }
    }

    fn comment(&mut self) -> Result<bool, Refusal> {
        let from = self.at;
        if self.here(self.grammar.line_comment) {
            self.at = self.line_end();
        } else if let Some(nested) = self.grammar.block_comments.filter(|_| self.here("/*")) {
            self.at += 2;
            let mut depth = 1;
            while depth > 0 {
                if self.at >= self.text.len() {
                    return Err("a comment that is never closed");
                }
                let step = if self.here("*/") {
                    depth -= 1;
                    2
                } else if nested && self.here("/*") {
                    depth += 1;
                    2
                } else {
                    1
                };
                self.at += step;
            }
        } else {
            return Ok(false);
        }
        self.region(from, Origin::Comment);
        Ok(true)
    }

    /// Is this word, just read, the prefix of a string that follows?
    fn prefixes(&self, word: &str) -> bool {
        let quote = self.grammar.quotes.iter().any(|q| self.here(q.open));
        quote && word.len() <= 2 && word.chars().all(|c| self.grammar.prefixes.contains(c))
    }

    /// `r"…"`, `br##"…"##`. False when it is something else.
    fn hashed(&mut self) -> Result<bool, Refusal> {
        let from = self.at;
        let letters = if self.here("br") || self.here("cr") { 2 } else { 1 };
        if letters == 1 && !self.here("r") {
            return Ok(false);
        }
        let hashes = self.text[from + letters..].iter().take_while(|b| **b == b'#').count();
        if self.byte(letters + hashes) != Some(b'"') {
            return Ok(false);
        }
        let close = format!("\"{}", "#".repeat(hashes));
        let end = self.find(&close, from + letters + hashes + 1).ok_or("a string that is never closed")?;
        self.at = end + close.len();
        self.region(from, Origin::Str);
        Ok(true)
    }

    /// `'x'`, `'\n'` and `'\u{1F}'` are characters; `'a` is a lifetime, which
    /// is a name.
    fn character(&mut self) -> Result<(), Refusal> {
        let from = self.at;
        let next = self.byte(1).ok_or("a quote at the end")?;
        if next == b'\\' {
            // The character after the backslash may be a quote itself.
            let end = self.find("'", from + 3).filter(|e| *e < self.line_end()).ok_or("a character that is never closed")?;
            self.at = end + 1;
            self.region(from, Origin::Str);
            return Ok(());
        }
        let length = match next {
            0..0x80 => 1,
            0x80..0xe0 => 2,
            0xe0..0xf0 => 3,
            _ => 4,
        };
        if self.byte(1 + length) == Some(b'\'') {
            self.at += length + 2;
            self.region(from, Origin::Str);
        } else if starts_word(next) {
            self.at += 1;
        } else {
            return Err("a quote that begins nothing");
        }
        Ok(())
    }

    /// A pattern and its flags. They are text, not names.
    fn pattern(&mut self) -> Result<(), Refusal> {
        let from = self.at;
        let mut class = false;
        self.at += 1;
        loop {
            match self.byte(0) {
                None | Some(b'\n') => return Err("a slash that may divide or begin a pattern"),
                Some(b'\\') => self.at += 1,
                Some(b'[') => class = true,
                Some(b']') => class = false,
                Some(b'/') if !class => break,
                _ => {}
            }
            self.at += 1;
        }
        self.at += 1;
        while self.byte(0).is_some_and(in_word) {
            self.at += 1;
        }
        self.region(from, Origin::Str);
        Ok(())
    }

    /// A string whose prefix began at `from` and whose quote is here.
    fn quoted(&mut self, from: usize, prefix: &str) -> Result<(), Refusal> {
        let grammar = self.grammar;
        let quote = grammar.quotes.iter().find(|q| self.here(q.open)).ok_or("a quote")?;
        let has = |letters: &str| prefix.chars().any(|c| letters.contains(c));
        let (holes, raw) = (quote.holes == Holes::Prefixed && has("fFtT"), has("rR"));
        self.at += quote.open.len();
        self.deeper()?;
        loop {
            let c = self.byte(0).ok_or("a string that is never closed")?;
            if self.here(quote.close) {
                self.at += quote.close.len();
                break;
            }
            match c {
                b'\\' if quote.escapes => {
                    if quote.holes == Holes::Escaped && self.byte(1) == Some(b'{') {
                        return Err("code inside a string");
                    }
                    // In a raw string a backslash is one, but it still keeps
                    // a quote from closing. It does not keep a hole away.
                    let hole = holes && raw && self.byte(1) == Some(b'{');
                    // `\` and a Windows line break.
                    let wide = self.byte(1) == Some(b'\r') && self.byte(2) == Some(b'\n');
                    self.at += if hole { 1 } else if wide { 3 } else { 2 };
                }
                b'\n' if !quote.lines => return Err("a string that is never closed"),
                b'$' if quote.holes == Holes::Dollar && self.byte(1) == Some(b'{') => {
                    self.at += 2;
                    self.code(true)?;
                }
                b'{' if holes && self.byte(1) == Some(b'{') => self.at += 2,
                b'{' if holes => {
                    self.at += 1;
                    self.field(quote)?;
                }
                _ => self.at += 1,
            }
        }
        self.at = self.at.min(self.text.len());
        self.silent -= 1;
        self.region(from, Origin::Str);
        Ok(())
    }

    /// The rest of a `{value:format}` field, whose brace is behind us. In the
    /// value quotes begin strings; in the format they are fillers.
    fn field(&mut self, outer: &Quote) -> Result<(), Refusal> {
        let mut depth = 0usize;
        while let Some(c) = self.byte(0) {
            let from = self.at;
            match c {
                b'}' if depth == 0 => {
                    self.at += 1;
                    return Ok(());
                }
                b':' if depth == 0 => return self.format(outer),
                b'(' | b'[' | b'{' => depth += 1,
                b')' | b']' | b'}' => depth = depth.saturating_sub(1),
                b'#' | b'\\' => return Err("a comment or an escape in a formatted string"),
                _ if starts_word(c) => {
                    while self.byte(0).is_some_and(in_word) {
                        self.at += 1;
                    }
                    let word = std::str::from_utf8(&self.text[from..self.at]).unwrap_or("");
                    if self.prefixes(word) {
                        self.quoted(from, word)?;
                    }
                    continue;
                }
                _ if self.grammar.quotes.iter().any(|q| self.here(q.open)) => {
                    self.quoted(from, "")?;
                    continue;
                }
                _ => {}
            }
            self.at += 1;
        }
        Err("a string that is never closed")
    }

    fn deeper(&mut self) -> Result<(), Refusal> {
        self.silent += 1;
        if self.silent > DEEPEST { Err("strings nested too deeply") } else { Ok(()) }
    }

    fn format(&mut self, outer: &Quote) -> Result<(), Refusal> {
        while let Some(c) = self.byte(0) {
            if self.here(outer.close) || c == b'\n' && !outer.lines {
                return Err("a formatted string");
            }
            self.at += 1;
            match c {
                b'}' => return Ok(()),
                b'{' => {
                    self.deeper()?;
                    self.field(outer)?;
                    self.silent -= 1;
                }
                _ => {}
            }
        }
        Err("a string that is never closed")
    }

    /// `name!{ <…`, with the name behind us.
    fn element_in_macro(&self) -> bool {
        let mut rest = self.text[self.at + 1..].iter().filter(|b| !b.is_ascii_whitespace());
        matches!(rest.next(), Some(b'(' | b'[' | b'{')) && rest.next() == Some(&b'<')
    }
}
