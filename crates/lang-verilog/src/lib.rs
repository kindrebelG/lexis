//! Verilog and SystemVerilog.
//!
//! A module or interface is a type, an instance of it is a part of the module
//! that holds it and makes one. Packages are namespaces. Macros, gates,
//! assertions, constraints, coverage and modports are left out.

mod meaning;
mod names;
mod units;

use lexis_tree::{Files, Language, Outside, Resolver, Unit};

pub struct Verilog;

const ENDINGS: &[&str] = &["v", "sv", "vh", "svh"];

impl Language for Verilog {
    fn name(&self) -> &'static str {
        "verilog"
    }

    fn extensions(&self) -> &'static [&'static str] {
        ENDINGS
    }

    fn read(&self, _path: &str, source: &str) -> Option<Unit> {
        let here = names::declared(source);
        // `.v` is also the ending of other languages, such as Coq: a file that
        // declares nothing, has no directive and cannot be parsed is not ours.
        let foreign = here.is_empty() && !source.contains('`');
        let script = meaning::Script::new(here);
        let mut unit = lexis_sitter::read(source, &tree_sitter_systemverilog::LANGUAGE.into(), &script)?;
        if foreign && unit.partial {
            return None;
        }
        unit.bare_variants = true;
        Some(unit)
    }

    fn resolver<'a>(&self, files: &'a dyn Files) -> Box<dyn Resolver + 'a> {
        Box::new(units::Units::new(files))
    }

    /// The system tasks that open files, and code in C reached through DPI.
    /// The pins of a chip are not seen: nothing in the language marks them.
    fn outside(&self) -> Outside {
        Outside {
            host: &[],
            modules: &["DPI-C", "DPI"],
            names: meaning::FILE_TASKS,
        }
    }
}
