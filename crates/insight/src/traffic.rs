//! Which code is likely to run most, told from the calls alone: a function that
//! many others lead to, directly or through others, is run on behalf of each.

use lexis_model::{Model, Place};
use lexis_tree::Kind;
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap};

/// Callers counted at a time, in one machine word each.
const WORDS: usize = 8;

pub struct Traffic {
    /// For each function, how many others lead to it.
    pub leading: HashMap<Place, u32>,
    /// And how many call it themselves.
    pub direct: HashMap<Place, u32>,
}

impl Traffic {
    pub fn of(model: &Model) -> Traffic {
        let calls = calls(model);
        let mut places: Vec<Place> = calls.iter().flat_map(|(a, b)| [*a, *b]).collect();
        places.sort();
        places.dedup();
        let number: HashMap<Place, u32> = places.iter().enumerate().map(|(i, p)| (*p, i as u32)).collect();
        let mut callers: Vec<Vec<u32>> = vec![vec![]; places.len()];
        let mut called: Vec<Vec<u32>> = vec![vec![]; places.len()];
        for (a, b) in &calls {
            callers[number[b] as usize].push(number[a]);
            called[number[a] as usize].push(number[b]);
        }
        let leading = leading(&callers, &called);
        let functions = || places.iter().enumerate().filter(|(_, p)| model.kind(**p) == Kind::Function);
        Traffic {
            leading: functions().map(|(i, p)| (*p, leading[i])).collect(),
            direct: functions().map(|(i, p)| (*p, callers[i].len() as u32)).collect(),
        }
    }
}

/// Who calls what: a definition, and a function it calls or hands on.
fn calls(model: &Model) -> BTreeSet<(Place, Place)> {
    let mut out = BTreeSet::new();
    let methods = |p: Place| {
        let unit = &model.units[p.file as usize];
        unit.children(p.node).filter(|c| unit.nodes[*c as usize].kind == Kind::Function).map(move |c| p.beside(c))
    };
    for l in &model.links {
        match (model.kind(l.from), model.kind(l.to)) {
            (_, Kind::Function) => {
                out.insert((model.owner(l.from), l.to));
            }
            (Kind::Make, Kind::Type) => {
                out.extend(methods(l.to).filter(|m| matches!(model.name(*m), "constructor" | "__init__")).map(|m| (model.owner(l.from), m)));
            }
            // Whoever calls what a contract asks for runs what fulfils it.
            (Kind::Parent, Kind::Contract | Kind::Type) => {
                let Some(by) = model.around(l.from).find(|a| matches!(model.kind(*a), Kind::Type | Kind::Extension | Kind::Choice)) else { continue };
                let asked: HashMap<&str, Place> = methods(l.to).map(|m| (model.name(m), m)).collect();
                out.extend(methods(by).filter_map(|m| Some((*asked.get(model.name(m))?, m))));
            }
            _ => {}
        }
    }
    out.retain(|(a, b)| a != b);
    out
}

/// How many can get to each by following calls.
fn leading(callers: &[Vec<u32>], called: &[Vec<u32>]) -> Vec<u32> {
    let (group, groups) = circles(called);
    let mut size = vec![0u32; groups];
    group.iter().for_each(|g| size[*g as usize] += 1);
    let mut from: Vec<BTreeSet<u32>> = vec![BTreeSet::new(); groups];
    for (i, by) in callers.iter().enumerate() {
        from[group[i] as usize].extend(by.iter().map(|b| group[*b as usize]).filter(|b| *b != group[i]));
    }
    // A circle is numbered after all it leads to, so callers come from the end.
    let counts = (0..groups).collect::<Vec<_>>().par_chunks(64 * WORDS).map(|sources| {
        let mut seen = vec![[0u64; WORDS]; groups];
        let mut count = vec![0u32; groups];
        for g in (0..groups).rev() {
            let mut bits = [0u64; WORDS];
            for by in &from[g] {
                bits.iter_mut().zip(seen[*by as usize]).for_each(|(b, s)| *b |= s);
            }
            for (w, word) in bits.iter().enumerate() {
                let mut left = *word;
                while left != 0 {
                    count[g] += size[sources[w * 64 + left.trailing_zeros() as usize]];
                    left &= left - 1;
                }
            }
            if g >= sources[0] && g <= sources[sources.len() - 1] {
                let at = g - sources[0];
                bits[at / 64] |= 1 << (at % 64);
            }
            seen[g] = bits;
        }
        count
    }).reduce(|| vec![0; groups], |mut a, b| {
        a.iter_mut().zip(b).for_each(|(a, b)| *a += b);
        a
    });
    group.iter().map(|g| counts[*g as usize] + size[*g as usize] - 1).collect()
}

/// Those that lead to each other share a number; what a circle leads to has a
/// lower one. Tarjan's way, without recursion.
fn circles(called: &[Vec<u32>]) -> (Vec<u32>, usize) {
    const NEW: u32 = u32::MAX;
    let n = called.len();
    let (mut order, mut low, mut group) = (vec![NEW; n], vec![0u32; n], vec![NEW; n]);
    let (mut open, mut work, mut next, mut groups) = (vec![], vec![], 0u32, 0u32);
    for start in 0..n {
        if order[start] != NEW {
            continue;
        }
        work.push((start, 0));
        while let Some((at, child)) = work.pop() {
            if child == 0 {
                order[at] = next;
                low[at] = next;
                next += 1;
                open.push(at);
            }
            if let Some(&to) = called[at].get(child) {
                work.push((at, child + 1));
                let to = to as usize;
                if order[to] == NEW {
                    work.push((to, 0));
                } else if group[to] == NEW {
                    low[at] = low[at].min(order[to]);
                }
                continue;
            }
            if low[at] == order[at] {
                while let Some(o) = open.pop() {
                    group[o] = groups;
                    if o == at {
                        break;
                    }
                }
                groups += 1;
            }
            if let Some(&(up, _)) = work.last() {
                low[up] = low[up].min(low[at]);
            }
        }
    }
    (group, groups as usize)
}

#[cfg(test)]
mod tests {
    use super::leading;

    #[test]
    fn counts_everybody_who_leads_there_once() {
        // 0 and 1 call 2, which calls 3 and 4; 3 and 4 call each other; 5 stands alone.
        let called = vec![vec![2], vec![2], vec![3, 4], vec![4], vec![3], vec![]];
        let mut callers = vec![vec![]; 6];
        called.iter().enumerate().for_each(|(a, to)| to.iter().for_each(|b: &u32| callers[*b as usize].push(a as u32)));
        assert_eq!(leading(&callers, &called), [0, 0, 2, 4, 4, 0]);
    }

    #[test]
    fn counts_past_one_chunk() {
        // A line of two thousand, each calling the next.
        let called: Vec<Vec<u32>> = (0..2000).map(|i| if i < 1999 { vec![i + 1] } else { vec![] }).collect();
        let callers: Vec<Vec<u32>> = (0..2000).map(|i| if i > 0 { vec![i - 1] } else { vec![] }).collect();
        assert_eq!(leading(&callers, &called), (0..2000).collect::<Vec<u32>>());
    }
}
