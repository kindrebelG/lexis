//! Filesystem source: walks a directory honouring .gitignore and the domain's
//! source policy, and reads files as (lossy) UTF-8.

use crate::adapters::sources::admission::SourcePolicy;
use crate::ports::SourceRepository;
use anyhow::bail;
use std::path::{Path, PathBuf};

pub struct FsSource {
    root: PathBuf,
    policy: SourcePolicy,
    include_hidden: bool,
    max_bytes: u64,
    /// Walk everything (vendored and ignored code too): for library corpora.
    raw: bool,
    /// The root with all links resolved, when nothing outside it may be read.
    confines: Option<PathBuf>,
}

impl FsSource {
    pub fn new(root: impl Into<PathBuf>, policy: SourcePolicy, include_hidden: bool, max_bytes: u64) -> Self {
        FsSource { root: root.into(), policy, include_hidden, max_bytes, raw: false, confines: None }
    }

    /// A source that ignores .gitignore and skip lists: used to read
    /// third-party library code as a background corpus.
    pub fn raw(root: impl Into<PathBuf>, max_bytes: u64) -> Self {
        FsSource { root: root.into(), policy: SourcePolicy { include_tests: true }, include_hidden: false, max_bytes, raw: true, confines: None }
    }

    /// A source that reads nothing outside its root: links that lead out are
    /// not followed, and ignore files of parent directories or of the user do
    /// not count. Its own `.gitignore` does, with or without a repository. So
    /// the same tree reads the same wherever it is.
    pub fn confined(root: impl Into<PathBuf>, policy: SourcePolicy, max_bytes: u64) -> Self {
        let root = root.into();
        // A root that cannot be resolved fails when it is listed.
        let confines = Some(root.canonicalize().unwrap_or_else(|_| root.clone()));
        FsSource { root, policy, include_hidden: false, max_bytes, raw: false, confines }
    }

    /// May this file be read? Asked for every file, also for one that is
    /// read by name and never listed.
    fn admits(&self, file: &Path) -> bool {
        let Some(root) = &self.confines else { return true };
        let regular = std::fs::metadata(file).is_ok_and(|m| m.is_file() && m.len() <= self.max_bytes);
        regular && file.canonicalize().is_ok_and(|p| p.starts_with(root))
    }

    fn rel(&self, p: &Path) -> String {
        p.strip_prefix(&self.root).unwrap_or(p).to_string_lossy().replace('\\', "/")
    }
}

impl SourceRepository for FsSource {
    fn name(&self) -> String {
        self.root
            .canonicalize()
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_else(|| self.root.to_string_lossy().into_owned())
    }

    fn location(&self) -> String {
        self.root.to_string_lossy().into_owned()
    }

    fn list(&self) -> anyhow::Result<Vec<String>> {
        if !self.root.is_dir() {
            bail!("{} is not a directory", self.root.display());
        }
        let policy = self.policy;
        let (raw, confined) = (self.raw, self.confines.is_some());
        let mut walker = ignore::WalkBuilder::new(&self.root);
        walker
            .hidden(!self.include_hidden)
            .git_ignore(!raw)
            .git_exclude(!raw && !confined)
            .git_global(!confined)
            .require_git(!confined)
            .ignore(!raw)
            .parents(!raw && !confined)
            .filter_entry(move |e| {
                let name = e.file_name().to_string_lossy();
                match e.file_type() {
                    Some(t) if t.is_dir() => raw || e.depth() == 0 || policy.admits_dir(&name),
                    _ => policy.admits_file(&name),
                }
            });
        let max = self.max_bytes;
        let mut out: Vec<String> = walker
            .build()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_some_and(|t| t.is_file()))
            .filter(|e| e.metadata().map(|m| m.len() > 0 && m.len() <= max).unwrap_or(false))
            .map(|e| self.rel(e.path()))
            .collect();
        out.sort();
        Ok(out)
    }

    fn read(&self, path: &str) -> Option<String> {
        let file = self.root.join(path);
        if !self.admits(&file) {
            return None;
        }
        let bytes = std::fs::read(file).ok()?;
        // A mark some editors put before the first character.
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").map(<[u8]>::to_vec).unwrap_or(bytes);
        Some(String::from_utf8(bytes).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
    }
}
