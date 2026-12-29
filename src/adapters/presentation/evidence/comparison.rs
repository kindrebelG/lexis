//! Two snapshots compared, as plain text for people.

use super::compare::{Changes, Line};
use super::text::SHOWN;
use crate::adapters::presentation::visible::visible;
use std::fmt::Write;

pub fn text(c: &Changes) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "\nlexis compare · {} → {}", c.before, c.after);
    c.caveats.iter().for_each(|x| {
        let _ = writeln!(o, "  caution: {x}");
    });
    if c.same {
        let _ = writeln!(o, "  no difference in files, contexts, places or checks ({} remaining)", c.remaining.len());
        return visible(&o);
    }
    if c.answer[0] != c.answer[1] {
        let _ = writeln!(o, "  answer: {} → {}", c.answer[0], c.answer[1]);
    }
    if let [Some(x), Some(y)] = c.agreement_with_layout {
        let _ = writeln!(o, "  directories agree with contexts: {x:.2} → {y:.2}");
    }
    let mut lines = |title: &str, of: &[Line]| {
        if !of.is_empty() {
            let _ = writeln!(o, "  {title} ({})", of.len());
            of.iter().take(SHOWN).for_each(|l| {
                let _ = writeln!(o, "    {}  {}\n      {}", l.level, l.id, l.claim);
            });
        }
    };
    lines("resolved", &c.resolved);
    lines("introduced", &c.introduced);
    lines("remaining", &c.remaining);
    for r in &c.reassessed {
        let _ = writeln!(o, "  reassessed: {}: {}, {} → {}, {}", r.id, r.level[0], r.confidence[0], r.level[1], r.confidence[1]);
    }
    c.gone.iter().for_each(|k| {
        let _ = writeln!(o, "  context gone: {k}");
    });
    c.appeared.iter().for_each(|k| {
        let _ = writeln!(o, "  context appeared: {k}");
    });
    for m in &c.contexts {
        if !m.gained.is_empty() || !m.lost.is_empty() {
            let _ = writeln!(o, "  context {}: {} → {} files, {} gained, {} lost", m.name[1], m.files[0], m.files[1], m.gained.len(), m.lost.len());
            m.gained.iter().take(3).for_each(|p| {
                let _ = writeln!(o, "    + {p}");
            });
            m.lost.iter().take(3).for_each(|p| {
                let _ = writeln!(o, "    - {p}");
            });
        }
        if m.confidence[0] != m.confidence[1] {
            let _ = writeln!(o, "  context {}: confidence {} → {}", m.name[1], m.confidence[0], m.confidence[1]);
        }
    }
    c.now_ungrouped.iter().take(SHOWN).for_each(|p| {
        let _ = writeln!(o, "  now in no context: {p}");
    });
    c.no_longer_ungrouped.iter().take(SHOWN).for_each(|p| {
        let _ = writeln!(o, "  no longer without a context: {p}");
    });
    c.moved.iter().take(SHOWN).for_each(|m| {
        let _ = writeln!(o, "  moved: {} → {}", m[0], m[1]);
    });
    c.regrouped.iter().take(SHOWN).for_each(|r| {
        let _ = writeln!(o, "  regrouped: {}: {} → {}", r.path, r.before, r.after);
    });
    visible(&o)
}
