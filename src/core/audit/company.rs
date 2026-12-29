//! The business files a file keeps company with, and what is usual among
//! them.

use super::speech::Speech;
use super::Scene;

/// A directory with fewer other files says little about what is usual in it.
const COMPANY: usize = 3;
/// More than this share of the company dealing with a matter makes it normal.
const NORMAL: f32 = 0.1;
/// So are more files than this, however many there are.
const FEW: usize = 2;

pub struct Company<'a> {
    s: &'a Scene<'a>,
    spoken: &'a [Speech<'a>],
    file: usize,
    /// The directory they share.
    pub place: &'a str,
    others: Vec<usize>,
}

impl<'a> Company<'a> {
    /// The files beside it or, where each has a directory of its own, those of
    /// the closest directory around it that has some.
    pub fn of(s: &'a Scene<'a>, spoken: &'a [Speech<'a>], file: usize, place: &'a str) -> Option<Self> {
        let language = s.corpus.files[file].lang;
        let around = |place: &str| -> Vec<usize> {
            let within = |f: &usize| *f != file && s.corpus.files[*f].lang == language && s.path(*f).strip_prefix(place).is_some_and(|r| r.starts_with('/'));
            (0..spoken.len()).filter(within).filter(|&f| !spoken[f].business.0.is_empty()).collect()
        };
        let (place, others) = std::iter::successors(Some(place), |p| p.rsplit_once('/').map(|p| p.0)).take(3).map(|p| (p, around(p))).find(|c| c.1.len() >= COMPANY)?;
        Some(Company { s, spoken, file, place, others })
    }

    pub fn len(&self) -> usize {
        self.others.len()
    }

    /// Who brings the library in deals with the matter; beside one who does,
    /// those who only have a word for it do not.
    fn has_library(&self, file: usize, matter: usize) -> bool {
        !self.s.links.namings[file].libraries(&self.s.corpus.dict.matters[matter]).is_empty()
    }

    /// Otherwise, to say that nobody beside it does, a hint that somebody does
    /// is enough.
    fn deals(&self, other: usize, matter: usize) -> bool {
        let speech = &self.spoken[other];
        speech.hinted.contains(&matter) || self.has_library(other, matter) || speech.touched.contains_key(&matter) && !self.has_library(self.file, matter)
    }

    /// How many of them deal with one of these matters.
    pub fn dealing_with(&self, matters: &[usize]) -> usize {
        self.others.iter().filter(|&&f| matters.iter().any(|&m| self.deals(f, m))).count()
    }

    /// How many more have no more than a word of one.
    pub fn mentioning(&self, matters: &[usize]) -> usize {
        self.others.iter().filter(|&&f| matters.iter().any(|&m| !self.deals(f, m) && self.spoken[f].touched.contains_key(&m))).count()
    }

    /// Is this matter usual here? `driven` when the file brings in a driver
    /// for it.
    pub fn finds_normal(&self, m: usize, driven: bool) -> bool {
        let share = NORMAL * self.len() as f32;
        // Beside those who reach the same matter by another library, or by this
        // collection's own, a driver is a choice of tool.
        let matter = &self.s.corpus.dict.matters[m];
        let reach = self.others.iter().filter(|&&f| self.s.links.namings[f].sources.iter().any(|w| matter.proofs.contains(&w.as_str())) || self.has_library(f, m)).count();
        if reach as f32 > share && !self.spoken[self.file].has_words_of(m) {
            return true;
        }
        // Neighbours who only speak of storage do not make a driver usual.
        if driven {
            return reach as f32 > share;
        }
        let too = self.others.iter().filter(|&&f| self.deals(f, m)).count();
        // One word in every third file is how one speaks here.
        let words = self.others.iter().filter(|&&f| self.spoken[f].touched.contains_key(&m)).count();
        too > FEW || too as f32 > share || words * 3 > self.len()
    }
}
