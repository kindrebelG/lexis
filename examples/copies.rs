//! What is written more than once, for reading by hand:
//! `cargo run --release --example copies -- REPO...`

use lexis::adapters::checkout::Checkout;
use lexis_insight::copies::copies;
use lexis_model::Model;
use lexis_tree::Language;

const LANGUAGES: &[&dyn Language] = &[&lexis_lang_typescript::TypeScript, &lexis_lang_rust::Rust, &lexis_lang_python::Python, &lexis_lang_go::Go];

fn main() {
    for repo in std::env::args().skip(1) {
        let (files, sources) = Checkout::open(std::path::Path::new(&repo), false);
        let model = Model::read(sources, &files, LANGUAGES);
        let began = std::time::Instant::now();
        let found = copies(&model);
        let took = began.elapsed().as_millis();
        println!("## {repo}: {} copied, {} of them no longer the same, {took} ms", found.len(), found.iter().filter(|c| !c.same).count());
        for c in &found {
            let at: Vec<String> = c.at.iter().map(|p| format!("{}:{}", model.paths[p.file as usize], model.line(*p))).collect();
            let (first, last) = model.units[c.at[0].file as usize].nodes[c.at[0].node as usize].lines;
            println!("{}\t{}\t{}\t{}", if c.same { "same" } else { "drifted" }, model.name(c.at[0]), last + 1 - first, at.join(" "));
        }
    }
}
