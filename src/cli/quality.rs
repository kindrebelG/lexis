//! `lexis grade` and `grade-contexts`: measure lexis itself.

use super::args::ContextGradeArgs;
use super::wiring::{self, dictionary, directory, processor, read, LANGUAGES};
use anyhow::{bail, Result};
use lexis::adapters::presentation::grading;
use lexis::application::analyze::Analyzer;
use lexis::application::evaluate;
use lexis::core::grading::gold;
use lexis::ports::SourceRepository;
use std::path::Path;

pub fn words(terms: &Path, verbose: bool, ppm: Option<u32>, keyness: Option<f32>, repos: Option<&Path>) -> Result<()> {
    let text = read(terms)?;
    let gold = gold::parse(&text);
    let mut dict = dictionary(&[])?;
    dict.background_ppm = ppm.unwrap_or(dict.background_ppm);
    dict.keyness = keyness.map_or(dict.keyness, |k| if k <= 0.0 { f32::INFINITY } else { k });
    let confusion = match repos {
        Some(root) => {
            evaluate::grade_words_in_context(&gold, &dict, LANGUAGES, |name| Box::new(directory(&root.join(name), false)))?
        }
        None => evaluate::grade_words(&gold, &dict),
    };
    print!("{}", grading::words(&confusion, verbose));
    Ok(())
}

pub fn contexts(a: ContextGradeArgs) -> Result<()> {
    let mut dict = dictionary(&[])?;
    let source: Box<dyn SourceRepository> = match &a.dirs {
        Some(d) => Box::new(directory(d, false)),
        None => {
            let (mix, names) = wiring::mixed(&a.mix);
            names.iter().for_each(|n| dict.ignore_name(n));
            Box::new(mix)
        }
    };
    let depth = if a.dirs.is_some() { a.depth } else { 1 };
    let settings = a.settings();
    if a.dirs.is_some() && a.truth.is_none() && settings.weights.path > 0.0 {
        eprintln!("lexis: circular: the truth is the directory names, and path words are weighted {} (use --truth, or --path 0)", settings.weights.path);
    }
    let (params, weights) = (settings.contexts.clone(), settings.weights);
    let embeddings = if params.embed > 0.0 { wiring::embeddings()? } else { None };
    let ports = wiring::ports(source.as_ref(), processor());
    let analysis = Analyzer::new(ports, dict, settings).with_embeddings(embeddings.as_ref()).run()?;
    if let Some(file) = &a.truth {
        let root = a.dirs.as_deref().expect("clap requires --dirs");
        if file.canonicalize()?.starts_with(root.canonicalize()?) {
            bail!("the truth must be kept outside the scanned directory");
        }
        let text = read(file)?;
        let (score, unknown) = evaluate::grade_against(&analysis, &gold::parse_files(&text));
        print!("{}", grading::score(&score, unknown));
        return Ok(());
    }
    let grade = evaluate::grade_contexts(&analysis, depth);
    print!("{}", grading::agreement(&analysis, grade.classes, &grade.agreement, &(params, weights)));
    if a.show {
        print!("{}", grading::composition(&analysis, &grade.composition));
    }
    Ok(())
}
