//! How much every function is likely to run, to hold against how often it did:
//! file, first line, last line, name, those that lead to it, those that call it.

use lexis::adapters::checkout::Checkout;
use lexis_insight::traffic::Traffic;
use lexis_model::Model;

fn main() {
    let path = std::env::args().nth(1).expect("a directory");
    let (files, sources) = Checkout::open(std::path::Path::new(&path), false);
    let model = Model::read(sources, &files, &[&lexis_lang_typescript::TypeScript, &lexis_lang_rust::Rust, &lexis_lang_python::Python, &lexis_lang_go::Go]);
    let began = std::time::Instant::now();
    let t = Traffic::of(&model);
    eprintln!("{} functions in {:?}", t.leading.len(), began.elapsed());
    let mut all: Vec<_> = t.leading.iter().collect();
    all.sort_by_key(|(p, n)| (std::cmp::Reverse(**n), **p));
    for (p, n) in all {
        let lines = model.units[p.file as usize].nodes[p.node as usize].lines;
        println!("{}\t{}\t{}\t{}\t{n}\t{}", model.paths[p.file as usize], lines.0, lines.1, model.name(*p), t.direct[p]);
    }
}
