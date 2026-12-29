//! In-memory source: documents held in a map. For tests and for embedding
//! lexis in other programs that already have the text.

use crate::adapters::sources::admission::SourcePolicy;
use crate::ports::SourceRepository;
use std::collections::BTreeMap;

pub struct MemorySource {
    name: String,
    docs: BTreeMap<String, String>,
    policy: SourcePolicy,
}

impl MemorySource {
    pub fn new(name: &str, policy: SourcePolicy) -> Self {
        MemorySource { name: name.into(), docs: BTreeMap::new(), policy }
    }

    pub fn with(mut self, path: &str, text: &str) -> Self {
        self.docs.insert(path.into(), text.into());
        self
    }
}

impl SourceRepository for MemorySource {
    fn name(&self) -> String {
        self.name.clone()
    }

    fn location(&self) -> String {
        format!("memory:{}", self.name)
    }

    fn list(&self) -> anyhow::Result<Vec<String>> {
        Ok(self
            .docs
            .keys()
            .filter(|p| {
                let mut parts: Vec<&str> = p.split('/').collect();
                let file = parts.pop().unwrap_or("");
                parts.iter().all(|d| self.policy.admits_dir(d)) && self.policy.admits_file(file)
            })
            .cloned()
            .collect())
    }

    fn read(&self, path: &str) -> Option<String> {
        self.docs.get(path).cloned()
    }
}
