//! What a later version of lexis measures on the same cases, next to the
//! published tables. Reads tables and computes nothing else: the later run is
//! no new evidence about unseen cases, only about what changed.

use anyhow::{ensure, Context, Result};
use std::collections::BTreeMap;
use std::fmt::Write;
use std::path::Path;

/// Split, and the label of its published table.
pub const PUBLISHED: [(&str, &str); 3] = [("dev", "after-fix"), ("held", "after-fix"), ("recheck", "final")];

/// The arms people see: `scan`, the reading `check` starts from, and `check`.
const ARMS: [(&str, &str); 3] = [("current", "`scan`"), ("strict", "strict"), ("proposed", "`check`")];

type Row = BTreeMap<String, String>;

fn table(file: &Path) -> Result<Vec<Row>> {
    let text = std::fs::read_to_string(file).with_context(|| format!("no table {}", file.display()))?;
    let mut lines = text.lines();
    let names: Vec<&str> = lines.next().context("an empty table")?.split('\t').collect();
    Ok(lines.map(|l| names.iter().map(|n| n.to_string()).zip(l.split('\t').map(String::from)).collect()).collect())
}

fn number(row: &Row, name: &str) -> Option<f64> {
    row[name].parse().ok()
}

fn mean(xs: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = xs.fold((0, 0.0), |(n, sum), x| (n + 1, sum + x));
    sum / f64::from(n.max(1))
}

/// `a → b`, or one value when nothing changed.
fn change(a: String, b: String) -> String {
    if a == b { a } else { format!("{a} → **{b}**") }
}

/// `results` holds the published tables and those of the later run, `label`.
pub fn report(results: &Path, label: &str) -> Result<String> {
    let mut out = String::from(
        "Written by `study delta`; do not edit. `a → b`: published → later run. One value: no change.\n\n\
         | split | arm | ARI where contexts exist | cases with contexts and no proposal | proposes although it should abstain | proposes on scrambled text | same after 10% dropped | rows that differ |\n|---|---|---|---|---|---|---|---|\n",
    );
    let mut checks = String::from("\n| split | planted found | gone after repair | false alarms | notes | same after a cosmetic edit | cases that differ |\n|---|---|---|---|---|---|---|\n");
    let mut cases = String::from("\n`check`, every case whose groups or agreement differ:\n\n| case | right answer | true contexts | groups | ARI |\n|---|---|---|---|---|\n");
    for (split, published) in PUBLISHED {
        let read = |l: &str, kind: &str| table(&results.join(format!("{split}-{l}{kind}.tsv")));
        let (old, new) = (read(published, "")?, read(label, "")?);
        ensure!(old.len() == new.len() && old.iter().zip(&new).all(|(a, b)| (&a["case"], &a["arm"]) == (&b["case"], &b["arm"])), "{split}: not the same cases");
        for (arm, name) in ARMS {
            let of = |t: &[Row]| t.iter().filter(|r| r["arm"] == arm).cloned().collect::<Vec<Row>>();
            let (a, b) = (of(&old), of(&new));
            let both = |f: &dyn Fn(&[Row]) -> String| change(f(&a), f(&b));
            let count = |expect: &'static str, wrong: &'static dyn Fn(f64) -> bool| {
                move |t: &[Row]| {
                    let cases: Vec<&Row> = t.iter().filter(|r| r["expect"] == expect).collect();
                    format!("{}/{}", cases.iter().filter(|r| number(r, "groups").is_some_and(wrong)).count(), cases.len())
                }
            };
            let _ = writeln!(
                out,
                "| {split} | {name} | {} | {} | {} | {} | {} | {}/{} |",
                both(&|t| format!("{:.3}", mean(t.iter().filter(|r| r["expect"] == "Propose").filter_map(|r| number(r, "ari"))))),
                both(&count("Propose", &|g| g < 2.0)),
                both(&count("Abstain", &|g| g > 1.0)),
                both(&|t| format!("{}/{}", t.iter().filter(|r| number(r, "scrambled_groups").is_some_and(|g| g > 1.0)).count(), t.len())),
                both(&|t| format!("{:.2}", mean(t.iter().filter_map(|r| number(r, "drop_mean"))))),
                a.iter().zip(&b).filter(|(x, y)| x != y).count(),
                a.len()
            );
            if arm == "proposed" {
                for (x, y) in a.iter().zip(&b).filter(|(x, y)| x["groups"] != y["groups"] || x["ari"] != y["ari"]) {
                    let _ = writeln!(cases, "| {} | {} | {} | {} | {} |", x["case"], x["expect"].to_lowercase(), x["classes"], change(x["groups"].clone(), y["groups"].clone()), change(x["ari"].clone(), y["ari"].clone()));
                }
            }
        }
        let (old, new) = (read(published, "-checks")?, read(label, "-checks")?);
        ensure!(old.len() == new.len(), "{split}: not the same cases");
        let both = |f: &dyn Fn(&[Row]) -> String| change(f(&old), f(&new));
        let listed = |t: &[Row], column: &str, value: &str| t.iter().flat_map(|r| r[column].split(',').map(String::from).collect::<Vec<_>>()).filter(|x| x == value).count();
        let planted = |t: &[Row]| t.iter().flat_map(|r| r["planted"].split(',')).filter(|x| !x.is_empty()).count();
        let alarms = |t: &[Row]| t.iter().flat_map(|r| r["false_alarms"].split(',')).filter_map(|x| x.rsplit_once(':')?.1.parse::<usize>().ok()).sum::<usize>();
        let _ = writeln!(
            checks,
            "| {split} | {} | {} | {} | {} | {} | {}/{} |",
            both(&|t| format!("{}/{}", listed(t, "found", "true"), planted(t))),
            both(&|t| format!("{}/{}", listed(t, "gone", "true"), listed(t, "found", "true"))),
            both(&|t| alarms(t).to_string()),
            both(&|t| t.iter().filter_map(|r| number(r, "notes")).sum::<f64>().to_string()),
            both(&|t| format!("{}/{}", listed(t, "cosmetic_same", "true"), t.len())),
            old.iter().zip(&new).filter(|(x, y)| x != y).count(),
            old.len()
        );
    }
    Ok(out + &checks + &cases)
}
