//! Ports: the capabilities the application needs from the outside world.
//! The core and application depend only on these traits; the adapters
//! module implements them and the command line wires them together.

use crate::core::analysis::Analysis;
use crate::core::reading::language::Lang;
use crate::core::reading::strict::Grammar;
use crate::core::contexts::space::vector::Row;

/// A collection of source documents (a directory, an archive, memory…).
pub trait SourceRepository: Sync {
    /// Display name of the collection (e.g. the repository folder name).
    fn name(&self) -> String;
    /// Where it lives, for the report footer.
    fn location(&self) -> String;
    /// Relative, `/`-separated paths of candidate source documents, sorted.
    fn list(&self) -> anyhow::Result<Vec<String>>;
    /// Read one document as text. `None` if it cannot be read.
    fn read(&self, path: &str) -> Option<String>;
}

/// Which language a document is written in.
pub trait LanguageCatalog: Sync {
    /// `None` for documents lexis does not read.
    fn language_of(&self, path: &str) -> Option<&'static Lang>;
}

/// In which documents code can be told from everything else.
pub trait CodeCatalog: Sync {
    /// `None` for documents that must not be used where only code may be.
    fn grammar_of(&self, path: &str) -> Option<&'static Grammar>;
}

/// Cosine similarity over L2-normalised sparse rows.
pub trait SimilarityEngine: Sync {
    /// Top-`k` most similar other rows for every row, best first.
    fn knn(&self, rows: &[Row], dim: usize, k: usize) -> Vec<Row>;
    /// Full `n × n` similarity matrix, row-major.
    fn gram(&self, rows: &[Row], dim: usize) -> Vec<f32>;
    /// Human-readable description (device, thread count).
    fn describe(&self) -> String;
    /// True when the work runs on an accelerator.
    fn accelerated(&self) -> bool;
}

/// Turns an analysis into presentable text (terminal, HTML, JSON…).
pub trait Renderer {
    fn render(&self, analysis: &Analysis) -> String;
}

/// How a file got to where it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Past {
    /// Times it was edited after it came.
    pub edits: u32,
    /// Seconds: when it came, as far back as was read, and its last change.
    pub since: i64,
    pub last: i64,
}
