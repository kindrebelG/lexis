//! Several sources presented as one, each under its own path prefix.
//! Used to build "planted" monorepos for grading context discovery.

use crate::ports::SourceRepository;

pub struct MultiSource {
    name: String,
    parts: Vec<(String, Box<dyn SourceRepository>)>,
}

impl MultiSource {
    pub fn new(name: &str) -> Self {
        MultiSource { name: name.into(), parts: vec![] }
    }

    pub fn with(mut self, prefix: &str, source: Box<dyn SourceRepository>) -> Self {
        self.parts.push((prefix.trim_end_matches('/').to_string(), source));
        self
    }
}

impl SourceRepository for MultiSource {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn location(&self) -> String {
        self.parts.iter().map(|(_, s)| s.location()).collect::<Vec<_>>().join(" + ")
    }

    fn list(&self) -> anyhow::Result<Vec<String>> {
        let mut out = vec![];
        for (prefix, s) in &self.parts {
            out.extend(s.list()?.into_iter().map(|p| format!("{prefix}/{p}")));
        }
        out.sort();
        Ok(out)
    }

    fn read(&self, path: &str) -> Option<String> {
        let (prefix, rest) = path.split_once('/')?;
        self.parts.iter().find(|(p, _)| p == prefix).and_then(|(_, s)| s.read(rest))
    }
}
