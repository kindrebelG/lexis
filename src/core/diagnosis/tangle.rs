//! One file that talks about two concerns: the business and, far more than
//! the rest of its context, the machine.

use super::checks::{plain, Draft, Kind, Level, Scene};
use crate::core::corpus::Segment;
use crate::core::vocabulary::dictionary::Layer;
use crate::core::vocabulary::words::{singular, split_ident};
use std::collections::{HashMap, HashSet};

/// A business file with this much infrastructure talk, and this share of it,
/// stands out...
const HEAVY: f32 = 6.0;
const SHARE: f32 = 0.2;
/// ...when the median of its context is this far below.
const BEYOND_PEERS: f32 = 0.12;
/// Business and infrastructure words that must meet in one declaration.
const TANGLED: f32 = 2.0;
/// An infrastructure word this share of a context's files use is usual there,
/// so it is not out of place in any of them (`authorization` in insurance).
const USUAL: f32 = 0.34;
/// Fewer different words than this are an accident of naming, not a concern.
const WORDS: usize = 3;

pub(super) fn checks(s: &Scene) -> Vec<Draft> {
    let mut out = vec![];
    for (k, context) in s.grouping.contexts.contexts.iter().enumerate().filter(|(k, _)| s.grouping.business[*k]) {
        let machine = s.out_of_place(k);
        out.extend(context.files.iter().filter_map(|&f| s.mixed_concerns(f, k, &machine)));
    }
    out
}

impl Scene<'_> {
    /// Infrastructure words that are out of place in a context: neither used
    /// all over the repository, like `log`, nor usual in this context.
    fn out_of_place(&self, context: usize) -> HashSet<u32> {
        let members = &self.grouping.contexts.contexts[context].files;
        let mut using: HashMap<u32, usize> = HashMap::new();
        members.iter().flat_map(|&f| &self.corpus.files[f].terms).for_each(|t| *using.entry(t.0).or_insert(0) += 1);
        let rare = |t: u32, n: usize| {
            2 * self.corpus.vocab.df[t as usize] as usize <= self.corpus.files.len() && (n as f32) < USUAL * members.len() as f32
        };
        using.into_iter().filter(|&(t, n)| self.corpus.is_infrastructure(t) && rare(t, n)).map(|x| x.0).collect()
    }

    /// Far more infrastructure in a business file than in the rest of its
    /// context, inside the same functions.
    fn mixed_concerns(&self, file: usize, k: usize, out_of_place: &HashSet<u32>) -> Option<Draft> {
        let c = self.corpus;
        let share = |f: usize| {
            let infrastructure: f32 = c.files[f].terms.iter().filter(|t| out_of_place.contains(&t.0)).map(|t| t.1).sum();
            // An empty sum is -0.0.
            infrastructure.max(0.0) / (infrastructure + c.files[f].layers[Layer::Domain.idx()]).max(1e-6)
        };
        let (machine, weight) = self.speaks(file, |t| out_of_place.contains(&t));
        let own = share(file);
        let words = c.files[file].terms.iter().filter(|t| out_of_place.contains(&t.0)).count();
        if words < WORDS || weight < HEAVY || own < SHARE {
            return None;
        }
        let members = &self.grouping.contexts.contexts[k].files;
        let mut peers: Vec<f32> = members.iter().filter(|&&f| f != file).map(|&f| share(f)).collect();
        peers.sort_by(f32::total_cmp);
        let usual = peers[peers.len() / 2];
        let segments = &c.files[file].segments;
        let meet = |s: &Segment| s.layers[Layer::Domain.idx()].min(s.weight_of(|t| out_of_place.contains(&t)));
        let tangled = segments.iter().filter(|s| meet(s) >= TANGLED).count();
        if own - usual < BEYOND_PEERS || tangled == 0 {
            return None;
        }
        let role = self.role(file);
        let business = self.speaks(file, |t| self.is_business(t)).0;
        let mut evidence = vec![
            plain(format!("{:.0}% of its business and infrastructure words are infrastructure that is unusual here; the median of its context is {:.0}%", own * 100.0, usual * 100.0)),
            plain(format!("{tangled} of {} declarations speak of both", segments.len())),
        ];
        evidence.extend(self.declarations(file, |t| out_of_place.contains(&t)));
        Some(Draft {
            kind: Kind::MixedConcerns,
            level: if role.is_some() { Level::Note } else { Level::Review },
            confidence: self.strength[k],
            weight: 0.4 + own - usual,
            subject: vec![self.paths[file].clone()],
            contexts: vec![k],
            claim: format!("mixes {business} with {machine} in the same functions"),
            evidence,
            counterevidence: vec![match role {
                Some(role) => format!("it is called a `{role}`: infrastructure is probably its job"),
                None => "looked for a path or type name that marks it as an adapter and found none".into(),
            }],
            alternatives: [
                "It is an adapter: translating between the business and a technology is what it is for.",
                "The words are business words here; `.lexis.dict` can say so.",
            ],
            action: "Separate the decision from the transport: move the infrastructure calls behind a function named after the business need.".into(),
            disconfirm: "Read the functions listed: if none of them makes a business decision, it is an adapter, and only its name or place is missing.".into(),
        })
    }

    /// A word in the file's path or declared types that names a technical
    /// role.
    fn role(&self, file: usize) -> Option<String> {
        let mut words = vec![];
        self.paths[file].split(['/', '.', '-']).for_each(|w| split_ident(w, &mut words));
        self.corpus.files[file].segments.iter().filter(|s| !s.callable).for_each(|s| split_ident(&s.name, &mut words));
        let mut words = words.into_iter().map(|w| singular(&w.to_ascii_lowercase()).into_owned());
        words.find(|w| self.roles.contains(&w.as_str()))
    }
}
