//! Python.

mod meaning;
mod modules;

use lexis_tree::{Files, Language, Outside, Resolver, Unit};

pub struct Python;

impl Language for Python {
    fn name(&self) -> &'static str {
        "python"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["py", "pyi"]
    }

    fn read(&self, _path: &str, source: &str) -> Option<Unit> {
        lexis_sitter::read(source, &tree_sitter_python::LANGUAGE.into(), &meaning::Script)
    }

    fn resolver<'a>(&self, files: &'a dyn Files) -> Box<dyn Resolver + 'a> {
        Box::new(modules::Modules { files })
    }

    fn outside(&self) -> Outside {
        Outside {
            modules: &["subprocess", "socket", "sqlite3", "urllib.request", "http.client", "http.server", "shutil", "smtplib", "ftplib", "tempfile", "os.environ", "os.system"],
            names: &["open"],
            host: &[],
        }
    }
}
