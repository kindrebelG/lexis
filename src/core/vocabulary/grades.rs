//! Graded words: how near a word in a name is to the subject of a program.
//! `invoice` is, `mutex` is not, `session` leans one way, `get` says nothing.

use crate::core::vocabulary::words::singular;
use std::collections::HashMap;

/// From 0, the machine, to 4, the subject.
pub type Grade = u8;
pub const MACHINE: Grade = 0;
pub const LEANS_TO_SUBJECT: Grade = 3;
pub const SUBJECT: Grade = 4;

#[derive(Clone, Default)]
pub struct Grades(HashMap<String, Option<Grade>>);

impl Grades {
    /// Sections `[0]` to `[4]` and `[plain]`, words between blanks.
    pub fn parse(text: &str) -> Grades {
        let mut grades = HashMap::new();
        let mut grade = None;
        for line in text.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
            match line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                Some(section) => grade = section.parse().ok(),
                None => grades.extend(line.split_whitespace().map(|w| (w.to_string(), grade))),
            }
        }
        Grades(grades)
    }

    pub fn set(&mut self, word: &str, grade: Option<Grade>) {
        self.0.insert(word.to_string(), grade);
    }

    /// `None` for a word without a grade, `Some(None)` for a plain one.
    pub fn of(&self, word: &str) -> Option<Option<Grade>> {
        self.0.get(word).or_else(|| self.0.get(singular(word).as_ref())).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_may_be_graded_plain_or_unknown() {
        let g = Grades::parse("# about\n[0]\nmutex sql\n[4]\ninvoice\n[plain]\nget\n");
        assert_eq!(g.of("sql"), Some(Some(MACHINE)));
        assert_eq!(g.of("invoices"), Some(Some(SUBJECT)));
        assert_eq!((g.of("get"), g.of("zeppelin")), (Some(None), None));
    }
}
