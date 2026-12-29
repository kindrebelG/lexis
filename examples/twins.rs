//! Parts that seem to do the same job, for each repository given:
//! `cargo run --release --example twins -- DIR...`

use lexis::adapters::checkout::Checkout;
use lexis::adapters::lexicon::builtin;
use lexis_insight::twins::twins;
use lexis_insight::Vocabulary;
use lexis_model::Model;

struct Words;

impl Vocabulary for Words {
    fn words(&self, _: &str) -> Vec<String> {
        vec![]
    }
    fn is_subject(&self, _: &str) -> bool {
        false
    }
    fn usual(&self, name: &str) -> f32 {
        builtin::usual(name)
    }
}

fn main() {
    for dir in std::env::args().skip(1) {
        let (files, sources) = Checkout::open(dir.as_ref(), false);
        let model = Model::read(sources, &files, &[&lexis_lang_typescript::TypeScript, &lexis_lang_rust::Rust, &lexis_lang_python::Python, &lexis_lang_go::Go]);
        let found = twins(&model, &Words);
        println!("## {} {} files, {} pairs", dir.rsplit('/').next().unwrap_or(&dir), model.paths.len(), found.len());
        for t in found.iter() {
            let names: Vec<&str> = t.shared.iter().take(8).map(|(a, _)| model.name(*a)).collect();
            println!("{:.2}\t{}\t{}\t{}\t{}\t{}\t{}{}\t{}", t.alike, t.shared.len(), t.users.len(), t.of[0], t.lines[0], t.of[1], t.lines[1], if t.named { " NAMED" } else { "" }, names.join(" "));
        }
    }
}
