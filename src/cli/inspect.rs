//! `lexis explain`, `dict` and `vocab`: look at the classifier directly.

use super::wiring::{dictionary, LANGUAGES};
use anyhow::Result;
use lexis::application::intake::read_corpus;
use lexis::core::reading::profile::Weights;
use lexis::core::vocabulary::dictionary::{Class, Dict};
use lexis::core::vocabulary::words::split_ident;
use lexis::ports::SourceRepository;

pub fn explain(idents: &[String], d: &Dict) -> Result<()> {
    for ident in idents {
        println!("{ident}");
        let mut parts = vec![];
        split_ident(ident, &mut parts);
        for p in parts {
            let mut hits = vec![];
            d.classify(&p.to_ascii_lowercase(), &mut hits);
            if hits.is_empty() {
                println!("  {p:<16} (ignored)");
            }
            for (term, class) in hits {
                println!("  {p:<16} → {term:<16} {} [{:?}]", d.class_name(class), d.layer(class));
            }
        }
    }
    Ok(())
}

pub fn categories(d: &Dict) -> Result<()> {
    println!("{} terms in {} categories", d.n_terms(), d.categories.len());
    for (i, c) in d.categories.iter().enumerate() {
        println!("  {:<14} {:?}", c, d.layer(Class::Tech(i as u16)));
    }
    Ok(())
}

/// The classified vocabulary as TSV, heaviest first.
pub fn vocabulary(source: &dyn SourceRepository, top: usize) -> Result<()> {
    let c = read_corpus(source, LANGUAGES, dictionary(&[])?, &Weights::default())?;
    let v = &c.vocab;
    let mut ids: Vec<usize> = (0..v.len()).collect();
    ids.sort_by(|&a, &b| v.total[b].total_cmp(&v.total[a]));
    println!("term\tlayer\tcategory\tfiles\tweight");
    for i in ids.into_iter().take(top) {
        println!("{}\t{:?}\t{}\t{}\t{:.1}", v.terms[i], v.layer[i], c.cat_names[v.cat[i] as usize], v.df[i], v.total[i]);
    }
    Ok(())
}
