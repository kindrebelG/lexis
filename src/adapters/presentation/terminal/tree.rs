//! Which modules the summary lists, and the branches drawn before them.

use super::View;
use crate::adapters::presentation::model::Report;

/// Modules in tree order, largest first, limited by depth and row count.
pub fn module_rows(r: &Report, view: &View) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    // Collapse a single top-level directory (e.g. everything under src/).
    let mut start = 0;
    while r.modules[start].children.len() == 1 && r.modules[start].files.len() == r.modules[r.modules[start].children[0]].files.len() {
        start = r.modules[start].children[0];
    }
    let base_depth = r.modules[start].depth;
    let adj = View { depth: view.depth + base_depth, rows: view.rows, details: view.details };
    walk_from(r, start, &adj, &mut out, base_depth);
    out
}

fn walk_from(r: &Report, mi: usize, view: &View, out: &mut Vec<(usize, String)>, base: usize) {
    fn rec(r: &Report, mi: usize, prefix: &str, view: &View, out: &mut Vec<(usize, String)>, base: usize) {
        let m = &r.modules[mi];
        let mut kids: Vec<usize> = m.children.iter().copied().filter(|k| r.modules[*k].depth <= view.depth).collect();
        kids.sort_by(|a, b| r.modules[*b].lines.cmp(&r.modules[*a].lines));
        let n = kids.len();
        for (i, k) in kids.into_iter().enumerate() {
            if out.len() >= view.rows {
                return;
            }
            let last = i + 1 == n;
            let top = r.modules[k].depth == base + 1;
            let branch = if top { String::new() } else { format!("{prefix}{}", if last { "└ " } else { "├ " }) };
            out.push((k, branch));
            let next = if top { String::new() } else { format!("{prefix}{}", if last { "  " } else { "│ " }) };
            rec(r, k, &next, view, out, base);
        }
    }
    rec(r, mi, "", view, out, base);
}
