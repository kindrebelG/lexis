//! Rust.

mod bindings;
mod macros;
mod meaning;
mod modules;

use lexis_tree::{Files, Language, Outside, Resolver, Unit};

pub struct Rust;

impl Language for Rust {
    fn name(&self) -> &'static str {
        "rust"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["rs"]
    }

    fn read(&self, _path: &str, source: &str) -> Option<Unit> {
        lexis_sitter::read(source, &tree_sitter_rust::LANGUAGE.into(), &meaning::Script)
    }

    fn resolver<'a>(&self, files: &'a dyn Files) -> Box<dyn Resolver + 'a> {
        Box::new(modules::Modules::new(files))
    }

    fn outside(&self) -> Outside {
        Outside {
            modules: &["std.fs", "std.net", "std.process", "std.env", "std.io.stdin", "std.io.stdout", "tokio.fs", "tokio.net", "tokio.process", "async_std.fs", "async_std.net"],
            names: &[],
            host: &[],
        }
    }
}
