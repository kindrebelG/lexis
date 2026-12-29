//! The report as a compact, coloured terminal summary: five questions, or
//! the dashboard with every measure.

mod dashboard;
pub mod paint;
mod tree;

use super::model::{present, Report};
use crate::core::analysis::Analysis;
use crate::core::audit::qualities::Standing;
use crate::core::audit::Audit;
use crate::ports::Renderer;
use paint::*;
use std::fmt::Write;

pub struct View {
    pub depth: usize,
    pub rows: usize,
    /// Every measure, instead of the five qualities.
    pub details: bool,
}

/// Renders the report as a compact, coloured terminal summary.
pub struct TerminalRenderer {
    pub style: Style,
    pub view: View,
    pub audit: Option<Audit>,
}

impl Renderer for TerminalRenderer {
    fn render(&self, a: &Analysis) -> String {
        let r = &present(a);
        let st = &self.style;
        let mut o = String::new();
        header(&mut o, r, st);
        if !self.view.details {
            if let Some(audit) = &self.audit {
                qualities(&mut o, audit, st);
                return o;
            }
        }
        dashboard::every_measure(&mut o, r, self.audit.as_ref(), st, &self.view);
        o.push('\n');
        o
    }
}

fn header(o: &mut String, r: &Report, st: &Style) {
    let total_ms: f64 = r.stats.timings.iter().map(|t| t.1).sum();
    let left = format!("  {} {}", st.bold(&st.fg(AMBER, "lexis")), st.fg(TEXT, &r.name));
    let right = format!(
        "{} files · {} lines · {} words · {:.2}s · {}",
        human(r.stats.files as u64),
        human(r.stats.lines),
        human(r.stats.vocabulary as u64),
        total_ms / 1000.0,
        r.stats.backend
    );
    let _ = writeln!(o, "\n{left}   {}\n", st.dim(&right));
}

/// Five questions about the design, how the answers compare, where to look.
fn qualities(o: &mut String, audit: &Audit, st: &Style) {
    for q in &audit.qualities {
        let colour = match q.standing {
            Standing::Better => GREEN,
            Standing::Typical => AMBER,
            Standing::Worse => RED,
            Standing::Unknown => GREY,
        };
        let _ = writeln!(o, "  {} {}  {}", st.fg(colour, "●"), st.bold(&st.fg(TEXT, &pad(q.aspect.name(), 23))), st.fg(colour, q.standing.name()));
        let _ = writeln!(o, "    {}", st.dim(q.aspect.question()));
        let _ = writeln!(o, "    {}", st.fg(TEXT, &q.summary));
        for f in q.findings.iter().take(LOOK) {
            let _ = writeln!(o, "      {} {}", st.fg(TEXT, &f.place), st.dim(&format!("{}{}", if f.hunch { "maybe: " } else { "" }, f.says)));
        }
        if q.findings.len() > LOOK {
            let _ = writeln!(o, "      {}", st.dim(&format!("+ {} more", q.findings.len() - LOOK)));
        }
        let _ = writeln!(o);
    }
    let _ = writeln!(o, "  {}\n", st.dim("Compared with 63 open-source repositories. \"maybe\" is a guess from words: look before you act.\n  --open  the same as a page    --details  every measure    lexis audit PATH  the lines"));
}

/// Places to look at first, for each quality.
const LOOK: usize = 3;
