//! State changed from another directory: `cargo run --release --example channels -- DIR...`
use lexis::adapters::checkout::Checkout;
use lexis_insight::{shared::shared, Modules};
use lexis_model::Model;

fn main() {
    for dir in std::env::args().skip(1) {
        let (files, paths) = Checkout::open(std::path::Path::new(&dir), false);
        let model = Model::read(paths, &files, &[&lexis_lang_typescript::TypeScript, &lexis_lang_rust::Rust, &lexis_lang_python::Python, &lexis_lang_go::Go]);
        let found = shared(&model, &Modules::of(&model));
        println!("== {} {}", dir.trim_end_matches('/').rsplit('/').next().unwrap(), found.len());
        let at = |p: &lexis_model::Place| format!("{}:{}", model.paths[p.file as usize], model.line(*p));
        for s in found {
            println!("  {} {}  written {}x {}  read {}x {}", model.name(s.state), at(&s.state), s.writes.len(), at(&s.writes[0]), s.reads.len(), at(&s.reads[0]));
        }
    }
}
