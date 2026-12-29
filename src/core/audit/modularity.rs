//! Modularity: do uses stay within the part they start in, at every depth of
//! the tree?

use super::boundaries::side;
use super::qualities::{Aspect, Finding, Quality, Standing, FILES};
use super::Scene;
use crate::core::audit::links::places::{ancestors, holds};
use std::collections::BTreeMap;

/// Quartiles of 63 public repositories: the share of uses that stay inside a part, of those that
/// would not by chance.
const BEYOND: (f32, f32) = (0.34, 0.52);

/// The uses between the files below one directory, by the child of it that
/// each end lies in. Files right in it are one child together.
#[derive(Default)]
struct Crossroads<'a> {
    uses: BTreeMap<(&'a str, &'a str), usize>,
}

impl<'a> Crossroads<'a> {
    fn all(&self) -> usize {
        self.uses.values().sum()
    }

    fn inside(&self) -> f32 {
        self.uses.iter().filter(|(u, _)| u.0 == u.1).map(|(_, n)| n).sum::<usize>() as f32 / self.all().max(1) as f32
    }

    /// What would stay inside if everybody took from anybody. A child that
    /// holds nearly everything keeps nearly every use, whatever the code is like.
    fn by_chance(&self) -> f32 {
        let mut ends: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for ((from, to), n) in &self.uses {
            ends.entry(from).or_default().0 += n;
            ends.entry(to).or_default().1 += n;
        }
        ends.values().map(|e| e.0 as f32 * e.1 as f32).sum::<f32>() / (self.all() as f32).powi(2).max(1.0)
    }

    /// The two children with most uses between them.
    fn busiest(&self) -> Option<(&'a str, &'a str)> {
        self.uses.iter().filter(|(u, _)| u.0 != u.1).max_by_key(|(u, n)| (**n, std::cmp::Reverse(**u))).map(|(u, _)| *u)
    }
}

/// Fewer uses than this say nothing about a directory.
const CROSSED: usize = 20;

/// At every directory, at every depth: do uses stay within the child they
/// start in, beyond what chance would keep there? One cut through the tree
/// would say something else for each depth it is made at.
pub fn modularity(s: &Scene) -> Quality {
    let mut at: BTreeMap<&str, Crossroads> = BTreeMap::new();
    for &(user, used) in s.links.uses.keys() {
        let (a, b) = (s.path(user), s.path(used));
        for above in ancestors(a).filter(|d| holds(d, b)) {
            let child = |path| side(path, above).unwrap_or(above);
            *at.entry(above).or_default().uses.entry((child(a), child(b))).or_insert(0) += 1;
        }
    }
    at.retain(|_, c| c.all() >= CROSSED && c.by_chance() < 1.0);
    let weigh = |f: &dyn Fn(&Crossroads) -> f32| at.values().map(|c| c.all() as f32 * f(c)).sum::<f32>();
    let could = weigh(&|c| 1.0 - c.by_chance());
    let beyond = if could > 0.0 { weigh(&|c| c.inside() - c.by_chance()) / could } else { 0.0 };
    let standing = match () {
        _ if s.corpus.files.len() < FILES || could == 0.0 => Standing::Unknown,
        _ if beyond >= BEYOND.1 => Standing::Better,
        _ if beyond < BEYOND.0 => Standing::Worse,
        _ => Standing::Typical,
    };
    let summary = if standing == Standing::Unknown {
        "too few parts or uses".into()
    } else {
        format!("over all depths, parts keep {:.0}% of the uses that chance would send elsewhere", beyond * 100.0)
    };
    // Where most uses cross, among those that keep little.
    let mut open: Vec<(&str, &Crossroads)> = at.iter().map(|(d, c)| (*d, c)).filter(|(_, c)| c.inside() - c.by_chance() < BEYOND.0 * (1.0 - c.by_chance())).collect();
    open.sort_by(|a, b| (b.1.all() as f32 * (1.0 - b.1.inside())).total_cmp(&(a.1.all() as f32 * (1.0 - a.1.inside()))).then_with(|| a.0.cmp(b.0)));
    let findings = open.into_iter().filter_map(|(d, c)| {
        let (from, to) = c.busiest()?;
        let name = |child: &str| if child == d { "its own files".to_string() } else { format!("`{}`", child.rsplit('/').next().unwrap_or(child)) };
        Some(Finding {
            place: super::shown(d),
            says: format!("{:.0}% of the uses in it stay inside one of its parts, {:.0}% would by chance; most cross from {} to {}", c.inside() * 100.0, c.by_chance() * 100.0, name(from), name(to)),
            hunch: false,
        })
    }).collect();
    Quality { aspect: Aspect::Modularity, standing, summary, findings }
}
