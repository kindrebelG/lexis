//! The modules, interfaces, programs and packages a file declares, read from
//! its words alone: instances are linked by these names across all files.

pub fn declared(source: &str) -> Vec<String> {
    let mut out = vec![];
    let mut before = "";
    let mut wanted = false;
    for word in words(source) {
        if wanted {
            // `module automatic m`
            if matches!(word, "static" | "automatic") {
                continue;
            }
            if word.starts_with(|c: char| c.is_alphabetic() || c == '_') {
                out.push(word.to_string());
            }
            wanted = false;
        } else if matches!(word, "module" | "macromodule" | "interface" | "program" | "package") {
            // Not `virtual interface bus vif`, `extern module m`, or a port.
            wanted = !matches!(before, "virtual" | "extern" | "(" | ",");
        }
        before = word;
    }
    out
}

/// Words and single signs, without comments and texts.
fn words(source: &str) -> impl Iterator<Item = &str> {
    let bytes = source.as_bytes();
    let mut at = 0;
    let part_of_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_' || b == b'$';
    std::iter::from_fn(move || loop {
        let &first = bytes.get(at)?;
        let start = at;
        let rest = &bytes[at..];
        if rest.starts_with(b"//") {
            at += rest.iter().position(|b| *b == b'\n').unwrap_or(rest.len());
        } else if rest.starts_with(b"/*") {
            at += rest.windows(2).skip(2).position(|w| w == b"*/").map_or(rest.len(), |n| n + 4);
        } else if first == b'"' {
            at += 1;
            while at < bytes.len() && bytes[at] != b'"' && bytes[at] != b'\n' {
                at += if bytes[at] == b'\\' { 2 } else { 1 };
            }
            at += 1;
        } else if part_of_word(first) {
            at += rest.iter().position(|b| !part_of_word(*b)).unwrap_or(rest.len());
            return source.get(start..at);
        } else {
            at += 1;
            if first.is_ascii_punctuation() {
                return source.get(start..at);
            }
        }
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn declarations_and_not_what_only_mentions_one() {
        let source = "// module no\n/* module no */\nmodule automatic a(interface port); endmodule\n\
                      $display(\"module no\"); virtual interface bus vif; package p; endpackage interface i; endinterface";
        assert_eq!(super::declared(source), ["a", "p", "i"]);
    }
}
