//! The bare graph of a repository, for measuring what predicts later work:
//! `F file path lines generated`, `D file node kind open lines name` and
//! `U from-file to-file to-node uses` for every use that crosses files.

use lexis::adapters::checkout::Checkout;
use lexis_model::Model;
use lexis_tree::Language;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;

const LANGUAGES: &[&dyn Language] = &[&lexis_lang_typescript::TypeScript, &lexis_lang_rust::Rust, &lexis_lang_python::Python, &lexis_lang_go::Go];

fn main() -> std::io::Result<()> {
    let root = PathBuf::from(std::env::args().nth(1).expect("a path"));
    let (files, sources) = Checkout::open(&root, true);
    let model = Model::read(sources, &files, LANGUAGES);
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for (f, (path, unit)) in model.paths.iter().zip(&model.units).enumerate() {
        writeln!(out, "F\t{f}\t{path}\t{}\t{}", unit.nodes[0].lines.1, unit.generated as u8)?;
        for (n, node) in unit.nodes.iter().enumerate().skip(1) {
            if node.kind.is_definition() && !node.name.is_none() {
                writeln!(out, "D\t{f}\t{n}\t{:?}\t{}\t{}\t{}", node.kind, node.open as u8, node.lines.1 + 1 - node.lines.0, unit.name(n as u32))?;
            }
        }
    }
    let mut uses: BTreeMap<(u32, u32, u32), u32> = BTreeMap::new();
    for l in model.links.iter().filter(|l| l.from.file != l.to.file) {
        *uses.entry((l.from.file, l.to.file, l.to.node)).or_default() += 1;
    }
    for ((from, to, node), n) in uses {
        writeln!(out, "U\t{from}\t{to}\t{node}\t{n}")?;
    }
    out.flush()
}
