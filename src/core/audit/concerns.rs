//! Files that speak of the business and of several machine matters at once.
//! One matter is an adapter's job, so it is no finding; three that have
//! nothing to do with each other are.

use crate::core::vocabulary::words::parts;
use rayon::prelude::*;
use std::collections::BTreeSet;
use super::leak::leak;
use super::speech::{self, Speech, Spoken};
use super::{listed, Claim, Exhibit, Kind, Scene};
use crate::core::reading::naming::Kind as Named;

const MANY: usize = 3;

pub fn claims(s: &Scene) -> Vec<Claim> {
    let spoken = speech::heard(s);
    // Texts and settings speak of much and do nothing.
    let does = |f: &usize| s.links.namings[*f].declared.iter().any(|d| d.kind != Named::Value);
    // Every word this collection has a document or directory for.
    let places: BTreeSet<String> = s.corpus.files.iter().flat_map(|f| parts(f.path.rsplit_once('.').map_or(&f.path[..], |p| p.0))).collect();
    let many: Vec<Claim> = (0..spoken.len()).into_par_iter().filter(does).filter_map(|f| many_concerns(s, f, &spoken[f])).collect();
    let leaks = (0..spoken.len()).into_par_iter().filter(does).filter(|&f| spoken[f].matters.len() < MANY).filter_map(|f| leak(s, f, &spoken, &places)).collect::<Vec<_>>();
    many.into_iter().chain(leaks).collect()
}

pub(super) fn exhibit(s: &Scene, file: usize, what: &str, spoken: &Spoken) -> Exhibit {
    let mut names: Vec<(&str, u32)> = spoken.iter().map(|(n, l)| (*n, *l)).collect();
    names.sort_by_key(|n| (n.1, n.0));
    Exhibit { text: format!("{what}: {}", listed(names.iter().map(|n| n.0), 5)), at: Some((s.path(file).to_string(), names[0].1)) }
}

fn many_concerns(s: &Scene, file: usize, speech: &Speech) -> Option<Claim> {
    let (business, matters) = (&speech.business, &speech.matters);
    // Wiring has to speak of everything.
    if matters.len() < MANY || !speech.is_business() || super::boundaries::assembles(s, file) {
        return None;
    }
    // Each is done here, and by its own name: `uploadFile`, not `sendIt`.
    if matters.iter().filter(|(m, x)| x.1.keys().any(|n| s.corpus.dict.matters[**m].proved_by(n) && s.corpus.dict.names_a_deed(n))).count() < MANY {
        return None;
    }
    let label = |m: usize| s.corpus.dict.matters[m].label;
    let mut exhibits = vec![exhibit(s, file, "business", &business.1)];
    exhibits.extend(matters.iter().map(|(m, x)| exhibit(s, file, label(*m), &x.1)));
    let users = s.links.users(file).count();
    let names: Vec<&str> = matters.keys().map(|&m| label(m)).collect();
    Some(Claim {
        kind: Kind::ManyConcerns,
        subject: s.path(file).to_string(),
        says: format!("{} lines, used by at least {}: speaks of the business and of {}", s.corpus.files[file].lines, super::boundaries::count(users, "file"), names.join(", ")),
        exhibits,
        action: "Move each matter behind a function or type named for what the business needs from it, starting with the shortest.".into(),
        weight: matters.values().map(|m| m.1.len()).sum::<usize>().min(business.1.len()) as f32,
        thin: false,
    })
}
