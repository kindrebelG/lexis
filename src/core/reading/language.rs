//! The lexical facts reading needs about a language: comment markers, string
//! quotes and reserved words. Which languages exist is an adapter's business.

pub struct Lang {
    pub name: &'static str,
    pub line_comments: &'static [&'static str],
    pub block_comments: &'static [(&'static str, &'static str)],
    pub quotes: &'static [u8],
    /// Recognise `"""` / `'''` triple-quoted strings.
    pub triple_quotes: bool,
    /// Reserved words and ubiquitous builtins, matched case-sensitively
    /// against whole identifiers.
    pub keywords: &'static [&'static str],
}

impl Lang {
    pub fn is_keyword(&self, ident: &str) -> bool {
        self.keywords.contains(&ident)
    }
}
