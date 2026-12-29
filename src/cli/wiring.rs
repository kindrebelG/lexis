//! The composition root: the one place where adapters are chosen for the use
//! cases. The commands ask for what they need and do not know who provides it.

use super::args::GpuMode;
use anyhow::{Context, Result};
use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::lexicon::{builtin, embedding_file};
use lexis::adapters::packet_languages::PacketLanguages;
use lexis::adapters::similarity::cpu::CpuSimilarity;
use lexis::adapters::sources::admission::SourcePolicy;
use lexis::adapters::sources::filesystem::FsSource;
use lexis::adapters::sources::merged::MultiSource;
use lexis::application::intake::Ports;
use lexis::core::contexts::space::embedding::Embeddings;
use lexis::core::vocabulary::dictionary::Dict;
use lexis::ports::{CodeCatalog, LanguageCatalog, SimilarityEngine, SourceRepository};
use std::path::{Path, PathBuf};

/// Files above this size are data, not source.
const MAX_KB: u64 = 512;
/// Libraries surveyed for common words: shorter files say as much.
const MAX_LIBRARY_KB: u64 = 256;

pub const LANGUAGES: &dyn LanguageCatalog = &BuiltinLanguages;
/// Those in which code can be told from everything else.
pub const CODE_ONLY: &dyn CodeCatalog = &PacketLanguages;
/// The words that name a place where infrastructure is expected.
pub const TECHNICAL_ROLES: &[&str] = builtin::TECHNICAL_ROLES;

pub fn ports<'a>(source: &'a dyn SourceRepository, similarity: &'a dyn SimilarityEngine) -> Ports<'a> {
    Ports { source, languages: LANGUAGES, similarity }
}

pub fn directory(path: &Path, include_tests: bool) -> FsSource {
    chosen(path, include_tests, false, MAX_KB)
}

/// With what the user says about hidden and large files.
pub fn chosen(path: &Path, include_tests: bool, hidden: bool, max_kb: u64) -> FsSource {
    FsSource::new(path, SourcePolicy { include_tests }, hidden, max_kb * 1024)
}

/// For evidence and packets: nothing outside the directory is read.
pub fn confined(path: &Path, include_tests: bool) -> FsSource {
    FsSource::confined(path, SourcePolicy { include_tests }, MAX_KB * 1024)
}

/// A library, with nothing left out.
pub fn library(path: &Path) -> FsSource {
    FsSource::raw(path, MAX_LIBRARY_KB * 1024)
}

/// Several directories as one, under neutral prefixes, and what they are
/// called: a name must not give away where a file is from.
pub fn mixed(paths: &[PathBuf]) -> (MultiSource, Vec<String>) {
    let (mut mix, mut names) = (MultiSource::new("mix"), vec![]);
    for (i, path) in paths.iter().enumerate() {
        let part = directory(path, false);
        names.push(part.name());
        mix = mix.with(&format!("r{i}"), Box::new(part));
    }
    (mix, names)
}

pub fn processor() -> &'static dyn SimilarityEngine {
    &CpuSimilarity
}

pub fn similarity(mode: GpuMode) -> Box<dyn SimilarityEngine> {
    #[cfg(feature = "gpu")]
    if mode == GpuMode::On {
        if let Some(g) = lexis::adapters::similarity::gpu::GpuSimilarity::new() {
            return Box::new(g);
        }
        eprintln!("lexis: no GPU adapter available, using CPU");
    }
    let _ = mode;
    Box::new(CpuSimilarity)
}

/// The built-in dictionary, and what these files add to it.
pub fn dictionary(extra: &[PathBuf]) -> Result<Dict> {
    let mut d = builtin::dictionary();
    for p in extra {
        d.merge_user(&read(p)?);
    }
    Ok(d)
}

/// `None` when no word embeddings are installed.
pub fn embeddings() -> Result<Option<Embeddings>> {
    embedding_file::default_dir().map(|d| embedding_file::load(&d)).transpose()
}

pub fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))
}
