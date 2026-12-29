//! Print the levels inside each file, to compare with readers' ratings:
//! `[path, level, mixes, [[name, line, sum of grades, graded names, subject names, machine names]]]`.
use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::lexicon::builtin;
use lexis::adapters::sources::{admission::SourcePolicy, filesystem::FsSource};
use lexis::core::abstraction;
use lexis::core::vocabulary::words::{singular, split_ident};

fn main() {
    let source = FsSource::confined(std::env::args().nth(1).expect("a directory"), SourcePolicy { include_tests: false }, 512 * 1024);
    let audit = lexis::application::audit::run(&source, &BuiltinLanguages, builtin::dictionary(), Default::default(), vec![], true).expect("an audit");
    let measured = abstraction::measure(&audit.corpus, &audit.links.namings);
    let level = |name: &str| -> Option<f32> {
        let mut parts = vec![];
        split_ident(name, &mut parts);
        let g: Vec<f32> = parts.iter().filter_map(|p| abstraction::grade(&audit.corpus, &singular(&p.to_ascii_lowercase()))).map(|g| g as f32).collect();
        (!g.is_empty()).then(|| g.iter().sum::<f32>() / g.len() as f32)
    };
    let mut out = vec![];
    for (f, naming) in audit.links.namings.iter().enumerate() {
        let parts: Vec<_> = naming.declared.iter().map(|d| {
            let levels: Vec<f32> = d.speaks.iter().filter_map(|n| level(n)).collect();
            (d.name.clone(), d.line, levels.iter().sum::<f32>(), levels.len(), levels.iter().filter(|&&l| l >= 3.0).count(), levels.iter().filter(|&&l| l < 1.0).count(), measured.files[f].subject.iter().filter(|n| d.speaks.contains(*n)).count(), measured.files[f].machine.iter().filter(|n| d.speaks.contains(*n)).count())
        }).collect();
        out.push((audit.corpus.files[f].path.clone(), measured.files[f].altitude(), measured.files[f].is_mixed(), measured.files[f].subject.len(), measured.files[f].machine.len(), parts));
    }
    println!("{}", serde_json::to_string(&out).expect("strings"));
}
