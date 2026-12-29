//! How well lexis graded, as text.

use crate::core::analysis::Analysis;
use crate::core::grading::agreement::Agreement;
use crate::core::grading::gold::{Confusion, Verdict, VERDICTS};
use crate::core::grading::partition::Score;
use crate::core::vocabulary::dictionary::Layer;
use std::fmt::{Debug, Write};

fn letter(v: Verdict) -> char {
    match v {
        Some(Layer::Domain) => 'D',
        Some(Layer::Generic) => 'G',
        Some(Layer::Technical) => 'T',
        None => '-',
    }
}

/// Words graded against their labels; `verbose` adds each miss.
pub fn words(c: &Confusion, verbose: bool) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "accuracy  {:.1}%  ({}/{})", 100.0 * c.accuracy(), c.right(), c.total());
    let _ = writeln!(o, "domain    precision {:.1}%  recall {:.1}%", 100.0 * c.precision(Layer::Domain), 100.0 * c.recall(Layer::Domain));
    let _ = writeln!(o, "\n  gold \\ got    D    G    T    -");
    for (v, row) in VERDICTS.iter().zip(&c.cells) {
        let _ = writeln!(o, "  {}          {:>4} {:>4} {:>4} {:>4}", letter(*v), row[0], row[1], row[2], row[3]);
    }
    if verbose {
        let _ = writeln!(o, "\nmisses");
        for m in &c.misses {
            let _ = writeln!(o, "  {:<16} gold {}  got {}  ({})", m.term, letter(m.truth), letter(m.got), m.origin);
        }
    }
    o
}

/// Contexts against a truth; `unknown` files are not in it.
pub fn score(s: &Score, unknown: usize) -> String {
    let shown = |x: Option<f64>| x.map_or("undefined".into(), |x| format!("{x:.3}"));
    format!(
        "files {:>5}  classes {:>3}  contexts {:>3}  coverage {:.2}  ARI {}  with unplaced {}  false splits {}  false merges {}  largest {:.2}  singletons {:.2}{}{}\n",
        s.items, s.classes, s.groups, s.coverage, shown(s.ari), shown(s.ari_all), shown(s.false_splits), shown(s.false_merges), s.largest, s.singletons,
        if s.degenerate() { "  DEGENERATE" } else { "" },
        if unknown > 0 { format!("  ({unknown} files not in the truth)") } else { String::new() }
    )
}

/// Contexts against the partition by directories; `tried` is what was set.
pub fn agreement(a: &Analysis, classes: usize, g: &Agreement, tried: &impl Debug) -> String {
    format!(
        "files {:>5}  classes {:>3}  contexts {:>3}  coverage {:.2}  purity {:.2}  completeness {:.2}  NMI {:.3}   ({tried:?})\n",
        a.corpus.files.len(), classes, a.contexts.contexts.len(), g.coverage, g.purity, g.completeness, g.nmi
    )
}

/// What each context is made of, one a line.
pub fn composition(a: &Analysis, composition: &[Vec<(String, usize)>]) -> String {
    let mut o = String::new();
    for (context, composition) in a.contexts.contexts.iter().zip(composition) {
        let label = a.corpus.names(&context.label, 6).join(" · ");
        let _ = writeln!(o, "  {:>3} files  {label:<60}  {composition:?}", context.files.len());
    }
    o
}
