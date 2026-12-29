//! How a repository leans, in one line, to compare many:
//! `cargo run --release --example rings -- DIR...`

use lexis::adapters::checkout::Checkout;
use lexis::adapters::lexicon::builtin;
use lexis_insight::rings::Rings;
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
    fn outside(&self, module: &str) -> Option<String> {
        builtin::client(module).map(String::from)
    }
}

fn main() {
    println!("lines\tparts\tsteps\tuses\tagainst%\tparts_outside\tdepth_outside\tdepth_rest\tfree%\tname");
    for dir in std::env::args().skip(1) {
        let (files, sources) = Checkout::open(dir.as_ref(), false);
        let model = Model::read(sources, &files, &[&lexis_lang_typescript::TypeScript, &lexis_lang_rust::Rust, &lexis_lang_python::Python, &lexis_lang_go::Go]);
        let r = Rings::of(&model, &Words);
        let deepest = r.parts.iter().map(|p| p.step).max().unwrap_or(0).max(1) as f32;
        // How far in, from 0 at the rim to 1 in the middle, by lines.
        let depth = |outside: bool| {
            let of = || r.parts.iter().filter(move |p| p.outside.is_empty() != outside);
            of().map(|p| p.step as f32 / deepest * p.lines as f32).sum::<f32>() / of().map(|p| p.lines as f32).sum::<f32>().max(1.0)
        };
        let (with, against) = r.ways();
        println!("{}\t{}\t{}\t{}\t{:.1}\t{}\t{:.2}\t{:.2}\t{:.0}\t{}", r.lines, r.parts.len(), deepest, with + against, 100.0 * against as f32 / (with + against).max(1) as f32,
            r.parts.iter().filter(|p| !p.outside.is_empty()).count(), depth(true), depth(false), 100.0 * r.free as f32 / r.lines.max(1) as f32, dir.rsplit('/').next().unwrap_or(&dir));
    }
}
