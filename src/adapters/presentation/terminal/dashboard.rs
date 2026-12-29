//! Every measure on one screen: altitude, words, modules, contexts, claims.

use super::paint::*;
use super::tree::module_rows;
use super::View;
use crate::adapters::presentation::model::{ModuleOut, Report, TermW};
use crate::core::audit::links::places::file_name;
use crate::core::audit::Audit;
use std::fmt::Write;

pub(super) fn every_measure(o: &mut String, r: &Report, audit: Option<&Audit>, st: &Style, view: &View) {
    altitude(o, r, st);
    separation(o, r, st);
    vocabulary(o, r, st);
    modules(o, r, st, view);
    contexts(o, r, st);
    if let Some(audit) = audit {
        boundaries(o, audit, st, view);
    }
}

fn join_terms(st: &Style, terms: &[TermW], n: usize, color: Rgb, budget: usize) -> String {
    let words = terms.iter().take(n).map(|t| (t.0.as_str(), t.0.chars().count(), color));
    st.listed_within(words, budget).0
}

fn altitude(o: &mut String, r: &Report, st: &Style) {
    let w = st.width;
    let total = r.names.iter().sum::<u32>().max(1) as f32;
    let pct = |i: usize| r.names[i] as f32 / total * 100.0;
    if let Some(a) = r.altitude {
        let bw = 32.min(w.saturating_sub(60)).max(16);
        let _ = writeln!(
            o,
            "  {}  {}{}  {}   {} {}  {}  {}  {}",
            st.dim("altitude"),
            st.fg(alt_color(a), &bar(a, bw)),
            st.dim("▕"),
            st.bold(&st.fg(alt_color(a), &format!("{:>3.0}", a * 100.0))),
            st.dim("names"),
            st.fg(AMBER, &format!("business {:.0}%", pct(0))),
            st.fg(VIOLET, &format!("both {:.0}%", pct(1))),
            st.fg(CYAN, &format!("machine {:.0}%", pct(2))),
            st.dim(&format!("plain {:.0}%", pct(3))),
        );
    }
}

/// How many files do the subject's work and the machine's together.
fn separation(o: &mut String, r: &Report, st: &Style) {
    let Some(apart) = r.apart else { return };
    let files = r.mixed.len();
    let _ = writeln!(
        o,
        "  {}     {} {}",
        st.dim("apart"),
        st.bold(&st.fg(fit_color(apart), &format!("{:.0}%", apart * 100.0))),
        st.dim(&format!("of files keep business and machine work apart; {files} seem{} to do both", if files == 1 { "s" } else { "" })),
    );
}

fn vocabulary(o: &mut String, r: &Report, st: &Style) {
    let w = st.width;
    let root = &r.modules[0];
    let _ = writeln!(o, "\n  {}", st.bold("vocabulary"));
    let budget = w.saturating_sub(16);
    let _ = writeln!(o, "    {}  {}", st.dim("domain "), join_terms(st, &root.top, 12, AMBER, budget));
    let _ = writeln!(o, "    {}  {}", st.dim("machine"), join_terms(st, &root.tech, 10, CYAN, budget));
    let tech_total: f32 = root.cats.iter().map(|c| c.1).sum::<f32>().max(1e-6);
    let mut stack = String::new();
    let mut used = 0;
    for (cat, wgt) in root.cats.iter().take(7) {
        let f = wgt / tech_total;
        if f < 0.03 {
            break;
        }
        let name = &r.categories[*cat as usize].name;
        let blocks = ((f * 16.0).round() as usize).max(1);
        let seg = format!("{name} {} {:.0}%   ", "▮".repeat(blocks), f * 100.0);
        if used + seg.chars().count() > budget {
            break;
        }
        used += seg.chars().count();
        let _ = write!(stack, "{} {} {}   ", st.fg(TEXT, name), st.fg(CYAN, &"▮".repeat(blocks)), st.dim(&format!("{:.0}%", f * 100.0)));
    }
    let _ = writeln!(o, "    {}  {}", st.dim("stack  "), stack.trim_end());
}

fn modules(o: &mut String, r: &Report, st: &Style, view: &View) {
    let w = st.width;
    let rows = module_rows(r, view);
    if !rows.is_empty() {
        let name_w = (w / 3).clamp(22, 44);
        let bw = 18;
        let _ = writeln!(
            o,
            "\n  {}{}{}",
            st.bold(&pad("modules", name_w + 2)),
            st.dim(&rpad("files", 6)),
            st.dim(&format!("   {}   {}   speaks", pad("altitude", bw + 4), "mixed"))
        );
        let speak_budget = w.saturating_sub(name_w + bw + 32);
        for (mi, prefix) in rows {
            let m = &r.modules[mi];
            let leaf = file_name(&m.path);
            let altcol = m.altitude.map(alt_color).unwrap_or(GREY);
            let alt_bar = m.altitude.map(|a| bar(a, bw)).unwrap_or_else(|| " ".repeat(bw));
            let alt_num = m.altitude.map(|a| format!("{:>3.0}", a * 100.0)).unwrap_or_else(|| "  ·".into());
            let speaks = speaks(st, m, speak_budget);
            let prefix_len = prefix.chars().count();
            let name_col = format!("{}{}", st.dim(&prefix), st.fg(TEXT, &pad(leaf, name_w.saturating_sub(prefix_len))));
            let mixed = match m.mixed {
                0 => st.dim("    ·"),
                n => st.fg(m.apart.map_or(GREY, fit_color), &format!("{n:>5}")),
            };
            let _ = writeln!(
                o,
                "    {}{}   {} {}   {}   {}",
                name_col,
                st.dim(&rpad(&m.files.len().to_string(), 6)),
                st.fg(altcol, &alt_bar),
                st.fg(altcol, &alt_num),
                mixed,
                speaks
            );
        }
    }
}

fn contexts(o: &mut String, r: &Report, st: &Style) {
    let w = st.width;
    if !r.contexts.is_empty() {
        let _ = writeln!(o, "\n  {}  {}", st.bold("contexts"), st.dim("the directories that keep links and shared words together"));
        for c in r.contexts.iter().take(10) {
            let hue = CONTEXT_HUES[c.id % CONTEXT_HUES.len()];
            let label_budget = w.saturating_sub(52);
            let words = c.label.iter().take(6).enumerate().map(|(i, t)| (t.as_str(), t.len(), if i == 0 { hue } else { TEXT }));
            let (label, used) = st.listed_within(words, label_budget);
            let pad_n = label_budget.saturating_sub(used);
            let home = if c.home.is_empty() { "." } else { &c.home };
            let _ = writeln!(
                o,
                "    {} {}{}{} {}  {}",
                st.fg(hue, "◆"),
                label,
                " ".repeat(pad_n),
                st.dim(&rpad(&format!("{} files", c.files.len()), 10)),
                st.dim(&format!("cohesion {:.2}", c.cohesion)),
                st.dim(&pad(&format!("{home}{}", if c.spread > 1 { format!(" +{}", c.spread - 1) } else { String::new() }), 28)),
            );
        }
        if r.contexts.len() > 10 {
            let _ = writeln!(o, "    {}", st.dim(&format!("+ {} more in the report", r.contexts.len() - 10)));
        }
    }
}

/// The claims of the audit, one line each.
fn boundaries(o: &mut String, audit: &Audit, st: &Style, view: &View) {
    let _ = writeln!(o, "\n  {}  {}", st.bold("boundaries"), st.dim("where they do not hold; `lexis audit` shows the lines"));
    if audit.claims.is_empty() {
        let _ = writeln!(o, "    {}", st.dim("nothing found"));
    }
    // The strongest of each kind first, so that one kind cannot fill the list,
    // and what is only a hunch after all that is not.
    let rank = |i: usize| audit.claims[..i].iter().filter(|c| c.kind == audit.claims[i].kind).count();
    let mut order: Vec<usize> = (0..audit.claims.len()).collect();
    order.sort_by_key(|&i| (audit.claims[i].is_hunch(), rank(i), i));
    let most = view.rows.max(5).min(10);
    for c in order.iter().take(most).map(|&i| &audit.claims[i]) {
        let _ = writeln!(o, "    {}  {}", st.fg(VIOLET, &pad(&if c.is_hunch() { format!("{}?", c.kind.name()) } else { c.kind.name().to_string() }, 18)), st.fg(TEXT, &c.subject));
        let _ = writeln!(o, "    {:18}  {}", "", st.dim(&c.says));
    }
    if order.len() > most {
        let _ = writeln!(o, "    {}", st.dim(&format!("{:18}  + {} more", "", order.len() - most)));
    }
}

fn speaks(st: &Style, m: &ModuleOut, budget: usize) -> String {
    match m.altitude {
        Some(a) if a < 0.25 => join_terms(st, &m.tech, 4, CYAN, budget),
        _ => join_terms(st, &m.top, 4, AMBER, budget),
    }
}
