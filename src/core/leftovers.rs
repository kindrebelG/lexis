//! Words a change took out of the code that live on in what is not code: a
//! status in a database's constraint, a variable in the settings, a function in
//! the instructions. No compiler tells.

use std::collections::{BTreeMap, BTreeSet};

/// Path and text.
pub type Text = (String, String);

#[derive(Debug, PartialEq)]
pub struct Leftover {
    pub word: String,
    /// In how many places of the code it was, and is.
    pub was: usize,
    pub is: usize,
    /// What came in where it went, if that is plain to see.
    pub instead: Option<String>,
    /// Path, line and what it says.
    pub at: Vec<(String, u32, String)>,
}

/// Shorter ones are anybody's.
const SHORTEST: usize = 4;

/// `old` and `new` code, and what else there is in both versions.
pub fn leftovers(old: &[Text], new: &[Text], old_rest: &[Text], new_rest: &[Text]) -> Vec<Leftover> {
    // Only what changed can have taken a word out.
    let same: BTreeSet<&Text> = old.iter().collect::<BTreeSet<_>>().intersection(&new.iter().collect()).copied().collect();
    let count = |texts: &[Text]| {
        let mut out: BTreeMap<String, usize> = BTreeMap::new();
        texts.iter().filter(|t| !same.contains(t)).flat_map(|t| told(&t.1)).for_each(|w| *out.entry(w.to_string()).or_default() += 1);
        out
    };
    let (had, has) = (count(old), count(new));
    let still: BTreeMap<&str, usize> = same.iter().flat_map(|t| told(&t.1)).filter(|w| had.contains_key(*w)).fold(BTreeMap::new(), |mut m, w| {
        *m.entry(w).or_default() += 1;
        m
    });
    let came: Vec<(&String, usize)> = has.iter().filter(|(w, _)| !had.contains_key(*w) && !still.contains_key(w.as_str())).map(|(w, n)| (w, *n)).collect();
    let written: BTreeSet<&Text> = old_rest.iter().collect();
    let mut out = vec![];
    for (word, n) in &had {
        let kept = still.get(word.as_str()).copied().unwrap_or(0);
        let (was, is) = (n + kept, has.get(word).copied().unwrap_or(0) + kept);
        // One place may go on reading what was stored before.
        if was < 2 || is * 2 > was || is > 2 {
            continue;
        }
        let lines = |t: &Text| -> Vec<(String, u32, String)> {
            t.1.lines().enumerate().filter(|(_, l)| holds(l, word)).map(|(i, l)| (t.0.clone(), i as u32 + 1, l.trim().chars().take(140).collect())).collect()
        };
        // Whoever wrote about it in the same change has thought of it.
        if new_rest.iter().any(|t| !written.contains(t) && holds(&t.1, word)) {
            continue;
        }
        let at: Vec<_> = new_rest.iter().flat_map(lines).collect();
        if at.is_empty() {
            continue;
        }
        let gone = was - is;
        let instead = came.iter().filter(|(_, n)| n.abs_diff(gone) * 2 <= gone).min_by_key(|(w, n)| (n.abs_diff(gone), w.as_str())).map(|(w, _)| w.to_string());
        out.push(Leftover { word: word.clone(), was, is, instead, at });
    }
    out.sort_by_key(|l| (std::cmp::Reverse(l.was - l.is), l.word.clone()));
    out
}

/// Words that mean the same outside the code: those in quotes, and names put
/// together from several, which nobody writes by chance.
fn told(text: &str) -> impl Iterator<Item = &str> {
    words(text).filter(move |(at, w)| {
        let joined = w.contains('_') && w.trim_matches('_').contains('_') || w.chars().skip(1).any(|c| c.is_uppercase()) && w.chars().any(|c| c.is_lowercase());
        w.len() >= SHORTEST && (joined || quoted(text, *at, w))
    }).map(|(_, w)| w)
}

fn words(text: &str) -> impl Iterator<Item = (usize, &str)> {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    let mut at = 0;
    std::iter::from_fn(move || {
        let start = at + text[at..].find(part)?;
        let end = text[start..].find(|c| !part(c)).map_or(text.len(), |n| start + n);
        at = end;
        Some((start, &text[start..end]))
    })
}

/// An everyday word means the same thing only where it stands in quotes.
fn holds(text: &str, word: &str) -> bool {
    let everyday = !word.contains('_') && !word.chars().any(|c| c.is_uppercase());
    text.contains(word) && words(text).any(|(at, w)| w == word && (!everyday || quoted(text, at, w)))
}

fn quoted(text: &str, at: usize, word: &str) -> bool {
    let bytes = text.as_bytes();
    at > 0 && matches!(bytes[at - 1], b'\'' | b'"' | b'`') && bytes.get(at + word.len()) == Some(&bytes[at - 1])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(path: &str, text: &str) -> Text {
        (path.into(), text.into())
    }

    #[test]
    fn a_status_that_lives_on_in_the_database() {
        let old = [text("a.ts", "type S = 'done' | 'on_hold'; x === 'on_hold'; label('on_hold')")];
        let new = [text("a.ts", "type S = 'done' | 'paused'; x === 'paused'; label('paused'); old === 'on_hold'")];
        let sql = [text("m/1.sql", "create table e (\n  status text check (status in ('done', 'on_hold'))\n)")];
        let found = leftovers(&old, &new, &sql, &sql);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!((found[0].word.as_str(), found[0].was, found[0].is, found[0].instead.as_deref()), ("on_hold", 3, 1, Some("paused")));
        assert_eq!((found[0].at[0].0.as_str(), found[0].at[0].1), ("m/1.sql", 2));
        // Thought of in the same change.
        let more = [sql[0].clone(), text("m/2.sql", "update e set status = 'paused' where status = 'on_hold'")];
        assert!(leftovers(&old, &new, &sql, &more).is_empty());
        // An everyday word in a sentence is not that value.
        let (old, new) = ([text("a.ts", "'sending' 'sending'")], [text("a.ts", "'going' 'going'")]);
        let rest = [text("a.md", "How sending works"), text("1.sql", "check (s in ('sending'))")];
        assert_eq!(leftovers(&old, &new, &rest, &rest)[0].at.len(), 1);
    }

    #[test]
    fn what_the_code_still_uses_is_not_left_over() {
        let old = [text("a.ts", "'on_hold' 'on_hold' 'on_hold'")];
        let new = [text("a.ts", "'paused' 'paused' 'paused'")];
        let sql = [text("m/1.sql", "'on_hold'")];
        // Still in use elsewhere in the code.
        let elsewhere = text("b.ts", "'on_hold' 'on_hold' 'on_hold'");
        assert!(leftovers(&[old[0].clone(), elsewhere.clone()], &[new[0].clone(), elsewhere], &sql, &sql).is_empty());
    }
}
