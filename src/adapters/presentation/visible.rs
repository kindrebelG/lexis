//! What comes from the scanned source, made safe to show.

/// Names and paths come from the scanned source. Control characters could
/// drive a terminal and direction marks could reorder a line, so they are
/// shown as their code.
pub fn visible(s: &str) -> String {
    let hidden = |c: char| c.is_control() && c != '\n' || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    if !s.contains(hidden) {
        return s.into();
    }
    s.chars().map(|c| if hidden(c) { format!("\\u{{{:x}}}", c as u32) } else { c.to_string() }).collect()
}
