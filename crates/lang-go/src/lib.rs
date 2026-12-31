//! Go.

mod meaning;
mod packages;

use lexis_tree::{Files, Language, Outside, Resolver, Unit};

pub struct Go;

impl Language for Go {
    fn name(&self) -> &'static str {
        "go"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["go"]
    }

    fn read(&self, _path: &str, source: &str) -> Option<Unit> {
        lexis_sitter::read(source, &tree_sitter_go::LANGUAGE.into(), &meaning::Script)
    }

    fn resolver<'a>(&self, files: &'a dyn Files) -> Box<dyn Resolver + 'a> {
        Box::new(packages::Packages::new(files))
    }

    fn outside(&self) -> Outside {
        Outside {
            modules: &["os", "net", "net.http", "database.sql", "io.ioutil"],
            names: &[],
            host: &[],
        }
    }
}
