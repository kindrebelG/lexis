//! Raw rows as TSV and their summary as Markdown.

use crate::generate::Expect;
use crate::measure::{mean, Row};
use std::fmt::Write;

fn opt(x: Option<f64>) -> String {
    x.map_or("–".into(), |x| format!("{:.2}", if x.abs() < 0.005 { 0.0 } else { x }))
}

pub fn raw(rows: &[Row]) -> String {
    let mut out = String::from(
        "case\tfamily\tdocs\texpect\tarm\tclasses\tgroups\tcoverage\tari\tari_all\tfalse_splits\tfalse_merges\tlargest\tsingletons\tari_layered\tari_shuffled\trelayout\tdrop_mean\tdrop_worst\tcosmetic\tfollowed\tscrambled_groups\trepeatable\n",
    );
    for r in rows {
        let n = &r.native;
        let _ = writeln!(
            out,
            "{}\t{}\t{}\t{:?}\t{}\t{}\t{}\t{:.2}\t{}\t{}\t{}\t{}\t{:.2}\t{:.2}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            r.case, r.family, r.scale, r.expect, r.arm, n.classes, n.groups, n.coverage, opt(n.ari), opt(n.ari_all), opt(n.false_splits),
            opt(n.false_merges), n.largest, n.singletons, opt(r.layered.ari), opt(r.shuffled.ari), opt(r.relayout), opt(r.drop_mean),
            opt(r.drop_worst), opt(r.cosmetic), r.followed.map_or("–".into(), |f| f.to_string()), r.scrambled_groups, r.repeatable
        );
    }
    out
}

fn arms(rows: &[Row]) -> Vec<&'static str> {
    let mut names = vec![];
    for r in rows {
        if !names.contains(&r.arm) {
            names.push(r.arm);
        }
    }
    names
}

/// Agreement lost when the layout changes, over the pairs where both sides
/// are real partitions of a truth that has classes.
fn losses(rows: &[&Row]) -> Vec<f64> {
    rows.iter()
        .flat_map(|r| [&r.layered, &r.shuffled].map(|other| (&r.native, other)))
        .filter(|(a, b)| !a.degenerate() && !b.degenerate())
        .filter_map(|(a, b)| Some(a.ari? - b.ari?))
        .collect()
}

pub fn summary(rows: &[Row]) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "### Grouping, cases with contexts to find (`Propose`)\n");
    let _ = writeln!(out, "| arm | ARI | ARI incl. unplaced | coverage | false splits | false merges | count error | largest | alone | degenerate |");
    let _ = writeln!(out, "|---|---|---|---|---|---|---|---|---|---|");
    for arm in arms(rows) {
        let of: Vec<&Row> = rows.iter().filter(|r| r.arm == arm && r.expect == Expect::Propose).collect();
        let m = |f: &dyn Fn(&Row) -> Option<f64>| opt(mean(of.iter().filter_map(|r| f(r))));
        let _ = writeln!(
            out,
            "| {arm} | {} | {} | {} | {} | {} | {} | {} | {} | {}/{} |",
            m(&|r| r.native.ari), m(&|r| r.native.ari_all), m(&|r| Some(r.native.coverage)), m(&|r| r.native.false_splits),
            m(&|r| r.native.false_merges), m(&|r| Some(r.native.count_error() as f64)), m(&|r| Some(r.native.largest)),
            m(&|r| Some(r.native.singletons)), of.iter().filter(|r| r.native.degenerate()).count(), of.len()
        );
    }
    let _ = writeln!(out, "\n### Stability and sensitivity, all cases\n");
    let _ = writeln!(out, "| arm | ARI lost to layout: mean (worst), valid pairs | same after relayout | same after 10% dropped (worst) | same after cosmetic edit | real change followed | repeatable | ms |");
    let _ = writeln!(out, "|---|---|---|---|---|---|---|---|");
    for arm in arms(rows) {
        let of: Vec<&Row> = rows.iter().filter(|r| r.arm == arm).collect();
        let lost = losses(&of);
        let m = |f: &dyn Fn(&Row) -> Option<f64>| opt(mean(of.iter().filter_map(|r| f(r))));
        let followed: Vec<bool> = of.iter().filter_map(|r| r.followed).collect();
        let _ = writeln!(
            out,
            "| {arm} | {} ({}), {}/{} | {} | {} ({}) | {} | {}/{} | {}/{} | {:.0} |",
            opt(mean(lost.iter().copied())), opt(lost.iter().copied().reduce(f64::max)), lost.len(), 2 * of.len(), m(&|r| r.relayout),
            m(&|r| r.drop_mean), opt(of.iter().filter_map(|r| r.drop_worst).reduce(f64::min)), m(&|r| r.cosmetic),
            followed.iter().filter(|f| **f).count(), followed.len(), of.iter().filter(|r| r.repeatable).count(), of.len(),
            mean(of.iter().map(|r| r.ms)).unwrap_or(0.0)
        );
    }
    let _ = writeln!(out, "\n### Proposing and abstaining (two or more groups = proposes)\n");
    let _ = writeln!(out, "| arm | proposes when it should | proposes when it should abstain | proposes on scrambled text | when either is fine |");
    let _ = writeln!(out, "|---|---|---|---|---|");
    for arm in arms(rows) {
        let count = |expect: Expect| {
            let of: Vec<&Row> = rows.iter().filter(|r| r.arm == arm && r.expect == expect).collect();
            format!("{}/{}", of.iter().filter(|r| r.native.groups > 1).count(), of.len())
        };
        let all: Vec<&Row> = rows.iter().filter(|r| r.arm == arm).collect();
        let noise = all.iter().filter(|r| r.scrambled_groups > 1).count();
        let _ = writeln!(out, "| {arm} | {} | {} | {noise}/{} | {} |", count(Expect::Propose), count(Expect::Abstain), all.len(), count(Expect::Either));
    }
    let _ = writeln!(out, "\n### By family: ARI native / layered / shuffled (groups found; true contexts)\n");
    let mut families = vec![];
    rows.iter().for_each(|r| if !families.contains(&r.family) { families.push(r.family) });
    let _ = writeln!(out, "| arm | {} |", families.join(" | "));
    let _ = writeln!(out, "|---|{}", "---|".repeat(families.len()));
    for arm in arms(rows).into_iter().filter(|a| !["each-alone", "all-in-one"].contains(a)) {
        let cells: Vec<String> = families
            .iter()
            .map(|family| {
                let of: Vec<&Row> = rows.iter().filter(|r| r.arm == arm && r.family == *family).collect();
                let m = |f: &dyn Fn(&Row) -> Option<f64>| opt(mean(of.iter().filter_map(|r| f(r))));
                format!(
                    "{} / {} / {} ({}; {})",
                    m(&|r| r.native.ari), m(&|r| r.layered.ari), m(&|r| r.shuffled.ari),
                    mean(of.iter().map(|r| r.native.groups as f64)).map_or(0.0, |x| (x * 10.0).round() / 10.0),
                    mean(of.iter().map(|r| r.native.classes as f64)).map_or(0.0, |x| (x * 10.0).round() / 10.0)
                )
            })
            .collect();
        let _ = writeln!(out, "| {arm} | {} |", cells.join(" | "));
    }
    out
}
