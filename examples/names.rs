//! Print what each file declares and mentions, with what lexis takes the
//! words for: raw material for trying out measures.
use lexis::adapters::languages::BuiltinLanguages;
use lexis::adapters::sources::{admission::SourcePolicy, filesystem::FsSource};
use lexis::core::reading::naming::Kind;
use serde_json::{json, Map, Value};

fn main() -> anyhow::Result<()> {
    let source = FsSource::confined(std::env::args().nth(1).expect("a directory"), SourcePolicy { include_tests: false }, 512 * 1024);
    let audited = lexis::application::audit::run(&source, &BuiltinLanguages, lexis::adapters::lexicon::builtin::dictionary(), Default::default(), vec![], true)?;
    let (c, l) = (&audited.corpus, &audited.links);
    let files: Vec<Value> = c.files.iter().enumerate().map(|(f, file)| {
        let n = &l.namings[f];
        let uses: Vec<usize> = l.uses.range((f, 0)..(f + 1, 0)).map(|u| u.0 .1).collect();
        json!({
            "path": file.path, "lang": n.language, "lines": file.lines,
            "declared": n.declared.iter().map(|d| json!([d.name, match d.kind { Kind::Type => "t", Kind::Class => "c", Kind::Function => "f", Kind::Value => "v" }, d.inside.len()])).collect::<Vec<_>>(),
            "mentions": n.mentions.iter().map(|(name, m)| json!([name, m.brought, m.through, m.from])).collect::<Vec<_>>(),
            "bound": n.bound, "uses": uses, "users": l.users(f).count(),
        })
    }).collect();
    let words: Map<String, Value> = c.vocab.terms.iter().enumerate().map(|(t, w)| (w.clone(), json!([c.vocab.layer[t] as usize, c.cat_names[c.vocab.cat[t] as usize]]))).collect();
    println!("{}", json!({ "files": files, "words": words }));
    Ok(())
}
