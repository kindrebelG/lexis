//! A machine matter in a directory of business files that otherwise keep
//! clear of it.

use std::collections::BTreeSet;
use super::company::Company;
use super::concerns::exhibit;
use super::speech::Speech;
use super::{Claim, Exhibit, Kind, Scene};
use crate::core::reading::naming::Kind as Named;
use crate::core::vocabulary::words::parts;

/// Names with an unmistakable word that a leak rests on.
const PROVEN: usize = 3;

pub(super) fn leak(s: &Scene, file: usize, spoken: &[Speech], places: &BTreeSet<String>) -> Option<Claim> {
    let own = &spoken[file];
    let path = s.path(file);
    let (place, name) = path.rsplit_once('/')?;
    // `invoice-store.ts` and `infra/` say that a machine is dealt with here.
    let speaks_of = |text: &str, m: usize| {
        let matter = &s.corpus.dict.matters[m];
        matter.proved_by(text) || parts(text).iter().any(|p| s.corpus.category_of(p) == Some(matter.category))
    };
    let (stem, directory) = (name.split('.').next().unwrap_or(name), place.rsplit('/').next().unwrap_or(place));
    if s.corpus.dict.names_a_place(stem) || s.corpus.dict.names_a_place(directory) {
        return None;
    }
    // A page that stands by itself is no part of the directory's work.
    if s.links.namings[file].sources.is_empty() && !s.links.is_linked(file) {
        return None;
    }
    let company = Company::of(s, spoken, file, place)?;
    // Names with an unmistakable word: `clientX` alone is no network.
    let proven = |m: usize, name: &str| s.corpus.dict.matters[m].proved_by(name);
    let naming = &s.links.namings[file];
    // `BackupUpdated` is a type, whatever its first word.
    let is_noun = |n: &str| naming.declared.iter().any(|d| d.name == n && matches!(d.kind, Named::Type | Named::Class));
    // A file that offers a matter to others is where that matter lives.
    // One such function beside others is a guest.
    let offers = |m: usize| {
        let mut offered = naming.declared.iter().filter(|d| d.kind != Named::Value).peekable();
        offered.peek().is_some() && offered.all(|d| proven(m, &d.name))
    };
    // Requests and paths are also words for other things; a login is not.
    let plain = |m: usize| s.corpus.dict.matters[m].libraries;
    let done = |m: usize| plain(m) && s.corpus.dict.matters[m].acts && own.matters.get(&m).is_some_and(|x| x.1.keys().filter(|n| proven(m, n)).count() >= PROVEN && x.1.keys().any(|n| proven(m, n) && parts(n).len() > 1 && !is_noun(n) && s.corpus.dict.names_a_deed(n)));
    // Is a word one that this collection has a document or directory for?
    let own_word = |w: &str| places.contains(w);
    // `@aws-sdk/client-s3`: a library of the machine, brought in right here.
    // What this collection has a document for is brought from an adapter.
    let brings = |m: usize| plain(m) && own.has_words_of(m) && naming.sources.iter().filter(|w| s.corpus.dict.matters[m].proofs.contains(&w.as_str())).any(|w| !own_word(w));
    let named = |m: usize| speaks_of(path.rsplit_once('.').map_or(path, |p| p.0), m);
    // A driver needs no words beside it: who brings in `pg` talks to a
    // database, whatever the function is called. Unless it is this
    // collection's own.
    let drives = |m: usize| !place.split('/').any(|d| s.corpus.dict.names_a_place(d)) && naming.libraries(&s.corpus.dict.matters[m]).iter().any(|w| !own_word(w));
    let alone: Vec<usize> = (0..s.corpus.dict.matters.len()).filter(|&m| !named(m) && (drives(m) || own.touched.contains_key(&m) && !offers(m) && (done(m) || brings(m)))).filter(|&m| !company.finds_normal(m, drives(m))).collect();
    if alone.is_empty() {
        return None;
    }
    let few = company.dealing_with(&alone);
    let passing = company.mentioning(&alone);
    let names: Vec<&str> = alone.iter().map(|&m| s.corpus.dict.matters[m].label).collect();
    let mut exhibits: Vec<Exhibit> = (!own.business.1.is_empty()).then(|| exhibit(s, file, "business", &own.business.1)).into_iter().collect();
    for &m in &alone {
        let matter = &s.corpus.dict.matters[m];
        let libraries: Vec<&str> = naming.libraries(matter).into_iter().collect();
        if !libraries.is_empty() {
            exhibits.push(Exhibit { text: format!("brings in a library for {}: {}", matter.label, libraries.join(", ")), at: Some((path.to_string(), 1)) });
        }
        exhibits.extend(own.touched.get(&m).map(|x| exhibit(s, file, matter.label, &x.1)));
    }
    Some(Claim {
        kind: Kind::Leak,
        subject: path.to_string(),
        says: format!(
            "deals with {} itself; names that say so were found in {} of the {} other business files in {}/{}",
            names.join(" and "),
            if few == 0 { "none".to_string() } else { few.to_string() },
            company.len(),
            company.place,
            if passing == 0 { String::new() } else { format!(", and a single word of it in {passing} more") }
        ),
        exhibits,
        action: format!("Move what deals with {} out of {place}/, and hand this file the result.", names.join(" and ")),
        weight: alone.iter().map(|m| own.touched.get(m).map_or(1, |x| x.1.len())).sum::<usize>() as f32,
        thin: false,
    })
}
