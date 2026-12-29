//! A tiny, language-aware text scanner. No AST: it only tracks whether the
//! cursor is in code, a comment, or a string literal, and emits every
//! identifier-shaped run together with where it was found.

use crate::core::reading::language::Lang;
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Code,
    Comment,
    Str,
}

#[derive(Clone, Copy)]
enum State {
    Code,
    Line,
    Block(usize),
    Str(u8),
    Triple(u8),
}

#[inline]
fn ident_start(b: u8) -> bool {
    b.is_ascii_alphabetic() || b == b'_' || b == b'$'
}

#[inline]
fn ident_char(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'$'
}

/// Scan `src`, calling `emit(identifier, origin, byte_offset)` for every
/// identifier.
pub fn scan(src: &str, lang: &Lang, emit: impl FnMut(&str, Origin, usize)) {
    walk(src, lang, emit, |_, _| {});
}

/// The text with comments blanked, and the text with comments and strings
/// blanked. Both keep every line break and every byte's place; a string keeps
/// a quote where it began, so that `from "x"` still shows that something
/// follows.
pub struct Bare {
    pub without_comments: String,
    pub code: String,
}

pub fn bare(src: &str, lang: &Lang) -> Bare {
    let mut marks = vec![(0, Origin::Code)];
    walk(src, lang, |_, _, _| {}, |at, origin| marks.push((at.min(src.len()), origin)));
    let ends = marks.iter().skip(1).map(|m| m.0).chain([src.len()]);
    let regions: Vec<(Range<usize>, Origin)> = marks.iter().zip(ends).map(|(&(from, origin), to)| (from..to, origin)).collect();
    blanked(src, &regions, true)
}

/// Blank the comments and strings among these regions; the rest is code. Line
/// breaks in them stay when `lines` says so.
pub fn blanked(src: &str, regions: &[(Range<usize>, Origin)], lines: bool) -> Bare {
    let (mut without_comments, mut code) = (src.as_bytes().to_vec(), src.as_bytes().to_vec());
    let blank = |text: &mut [u8]| text.iter_mut().filter(|b| !lines || **b != b'\n').for_each(|b| *b = b' ');
    for (region, origin) in regions {
        if *origin == Origin::Comment {
            blank(&mut without_comments[region.clone()]);
        }
        if *origin != Origin::Code {
            blank(&mut code[region.clone()]);
        }
        if *origin == Origin::Str && !region.is_empty() {
            code[region.start] = b'"';
        }
    }
    // Regions begin and end at ASCII marks, so no character is cut in two.
    let text = |bytes: Vec<u8>| String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned());
    Bare { without_comments: text(without_comments), code: text(code) }
}

/// The scanner itself. `enter(byte_offset, origin)` is called where code, a
/// comment or a string begins; its opening and closing marks belong to it.
fn walk(src: &str, lang: &Lang, mut emit: impl FnMut(&str, Origin, usize), mut enter: impl FnMut(usize, Origin)) {
    let b = src.as_bytes();
    let n = b.len();
    let mut i = 0;
    let mut state = State::Code;

    while i < n {
        let c = b[i];
        match state {
            State::Code => {
                if let Some(lc) = lang.line_comments.iter().find(|m| b[i..].starts_with(m.as_bytes())) {
                    state = State::Line;
                    enter(i, Origin::Comment);
                    i += lc.len();
                    continue;
                }
                if let Some((k, (open, _))) = lang
                    .block_comments
                    .iter()
                    .enumerate()
                    .find(|(_, (o, _))| b[i..].starts_with(o.as_bytes()))
                {
                    state = State::Block(k);
                    enter(i, Origin::Comment);
                    i += open.len();
                    continue;
                }
                if lang.quotes.contains(&c) {
                    enter(i, Origin::Str);
                    if lang.triple_quotes && i + 2 < n && b[i + 1] == c && b[i + 2] == c {
                        state = State::Triple(c);
                        i += 3;
                    } else {
                        state = State::Str(c);
                        i += 1;
                    }
                    continue;
                }
                if ident_start(c) {
                    let s = i;
                    while i < n && ident_char(b[i]) {
                        i += 1;
                    }
                    emit(&src[s..i], Origin::Code, s);
                    continue;
                }
                if c.is_ascii_digit() {
                    while i < n && (ident_char(b[i]) || b[i] == b'.') {
                        i += 1;
                    }
                    continue;
                }
                i += 1;
            }
            State::Line => {
                if c == b'\n' {
                    state = State::Code;
                    enter(i, Origin::Code);
                    i += 1;
                } else {
                    i = take_word(src, i, Origin::Comment, &mut emit);
                }
            }
            State::Block(k) => {
                let close = lang.block_comments[k].1.as_bytes();
                if b[i..].starts_with(close) {
                    state = State::Code;
                    i += close.len();
                    enter(i, Origin::Code);
                } else {
                    i = take_word(src, i, Origin::Comment, &mut emit);
                }
            }
            State::Str(q) => {
                if c == b'\\' {
                    // A line that goes on, however the file ends its lines.
                    i += if b[i + 1..].starts_with(b"\r\n") { 3 } else { 2 };
                } else if c == q {
                    state = State::Code;
                    i += 1;
                    enter(i, Origin::Code);
                } else if c == b'\n' && q != b'`' {
                    // Unterminated single-line string: recover at line end.
                    state = State::Code;
                    enter(i, Origin::Code);
                    i += 1;
                } else {
                    i = take_word(src, i, Origin::Str, &mut emit);
                }
            }
            State::Triple(q) => {
                if c == b'\\' {
                    // A line that goes on, however the file ends its lines.
                    i += if b[i + 1..].starts_with(b"\r\n") { 3 } else { 2 };
                } else if c == q && i + 2 < n && b[i + 1] == q && b[i + 2] == q {
                    state = State::Code;
                    i += 3;
                    enter(i, Origin::Code);
                } else {
                    i = take_word(src, i, Origin::Str, &mut emit);
                }
            }
        }
    }
}

/// Inside comments and strings: emit one word if one starts here, else step.
#[inline]
fn take_word(src: &str, mut i: usize, origin: Origin, emit: &mut impl FnMut(&str, Origin, usize)) -> usize {
    let b = src.as_bytes();
    if ident_start(b[i]) && (i == 0 || !ident_char(b[i - 1])) {
        let s = i;
        while i < b.len() && ident_char(b[i]) {
            i += 1;
        }
        emit(&src[s..i], origin, s);
        i
    } else if b[i].is_ascii_digit() {
        while i < b.len() && ident_char(b[i]) {
            i += 1;
        }
        i
    } else {
        i + 1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SLASHES: Lang =
        Lang { name: "slashes", line_comments: &["//"], block_comments: &[], quotes: b"\"", triple_quotes: false, keywords: &[] };
    const HASHES: Lang =
        Lang { name: "hashes", line_comments: &["#"], block_comments: &[], quotes: b"\"'", triple_quotes: true, keywords: &[] };

    fn collect(src: &str, lang: &Lang) -> Vec<(String, Origin)> {
        let mut v = vec![];
        scan(src, lang, |w, o, _| v.push((w.to_string(), o)));
        v
    }

    #[test]
    fn a_string_goes_on_over_a_line_end_of_either_kind() {
        let unix = "say(\"one \\\n two\", three)";
        assert_eq!(collect(unix, &SLASHES), collect(&unix.replace('\n', "\r\n"), &SLASHES));
    }

    #[test]
    fn separates_code_comments_strings() {
        let v = collect("let userName = \"hello world\"; // fetch invoice\n", &SLASHES);
        assert!(v.contains(&("userName".into(), Origin::Code)));
        assert!(v.contains(&("hello".into(), Origin::Str)));
        assert!(v.contains(&("invoice".into(), Origin::Comment)));
    }

    #[test]
    fn bare_text_keeps_lines_and_places() {
        let src = "a = \"é(\" # ü(\nb = '''x\n(''' c\n\"open\nd";
        let bare = bare(src, &HASHES);
        let places = |t: &str| t.char_indices().filter(|c| c.1 == '\n' || c.1.is_ascii_alphabetic()).map(|c| c.0).collect::<Vec<_>>();
        assert_eq!(bare.code.split_whitespace().collect::<Vec<_>>(), ["a", "=", "\"", "b", "=", "\"", "c", "\"", "d"]);
        assert_eq!(bare.without_comments.len(), src.len());
        assert!(places(&bare.code).iter().all(|p| src.is_char_boundary(*p)) && bare.code.len() == src.len());
        assert!(bare.without_comments.contains("é(") && !bare.without_comments.contains('ü'));
    }

    #[test]
    fn triple_quoted_text() {
        let v = collect("def f():\n    \"\"\"Charge the customer.\"\"\"\n    pass\n", &HASHES);
        assert!(v.contains(&("customer".into(), Origin::Str)));
        assert!(v.contains(&("pass".into(), Origin::Code)));
    }
}
