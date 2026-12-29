//! Places that go together: what is found between two of them, and between
//! one of those and a third, is one story about all three.

use std::collections::BTreeSet;

/// Places, and what was found between them.
pub type Family<P, F> = (BTreeSet<P>, BTreeSet<F>);

/// Families that share a place are one.
pub fn joined<P: Ord, F: Ord>(found: impl IntoIterator<Item = Family<P, F>>) -> Vec<Family<P, F>> {
    let mut families: Vec<Family<P, F>> = vec![];
    for mut family in found {
        let (met, apart): (Vec<_>, Vec<_>) = families.into_iter().partition(|f| !f.0.is_disjoint(&family.0));
        families = apart;
        for (places, between) in met {
            family.0.extend(places);
            family.1.extend(between);
        }
        families.push(family);
    }
    families
}
