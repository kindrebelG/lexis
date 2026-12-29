//! Community detection on a weighted graph. Deterministic: nodes are visited
//! in order and ties keep the current community.

use std::collections::HashMap;

/// Louvain modularity optimisation. Returns a community id per node.
pub fn louvain(n: usize, edges: &[(u32, u32, f32)], resolution: f32) -> Vec<u32> {
    let mut adj: Vec<Vec<(u32, f32)>> = vec![vec![]; n];
    for &(a, b, w) in edges {
        adj[a as usize].push((b, w));
        adj[b as usize].push((a, w));
    }
    let mut membership: Vec<u32> = (0..n as u32).collect();
    for _level in 0..10 {
        let (comm, improved) = one_level(&adj, resolution);
        if !improved {
            break;
        }
        // Renumber densely in first-seen order.
        let mut remap: HashMap<u32, u32> = HashMap::new();
        let comm: Vec<u32> = comm
            .iter()
            .map(|c| {
                let next = remap.len() as u32;
                *remap.entry(*c).or_insert(next)
            })
            .collect();
        for m in membership.iter_mut() {
            *m = comm[*m as usize];
        }
        let nc = remap.len();
        let mut agg: Vec<HashMap<u32, f32>> = vec![HashMap::new(); nc];
        for (i, list) in adj.iter().enumerate() {
            for &(j, w) in list {
                *agg[comm[i] as usize].entry(comm[j as usize]).or_insert(0.0) += w;
            }
        }
        adj = agg
            .into_iter()
            .map(|m| {
                let mut v: Vec<(u32, f32)> = m.into_iter().collect();
                v.sort_by_key(|x| x.0);
                v
            })
            .collect();
    }
    membership
}

fn one_level(adj: &[Vec<(u32, f32)>], res: f32) -> (Vec<u32>, bool) {
    let n = adj.len();
    let k: Vec<f32> = adj.iter().map(|l| l.iter().map(|x| x.1).sum()).collect();
    let m2: f32 = k.iter().sum();
    let mut comm: Vec<u32> = (0..n as u32).collect();
    if m2 <= 0.0 {
        return (comm, false);
    }
    let mut tot = k.clone();
    let mut neigh = vec![0f32; n];
    let mut touched: Vec<u32> = Vec::new();
    let mut improved = false;
    for _pass in 0..32 {
        let mut moved = false;
        for i in 0..n {
            let ci = comm[i];
            for &(j, w) in &adj[i] {
                if j as usize == i {
                    continue;
                }
                let cj = comm[j as usize];
                if neigh[cj as usize] == 0.0 {
                    touched.push(cj);
                }
                neigh[cj as usize] += w;
            }
            tot[ci as usize] -= k[i];
            let mut best = ci;
            let mut best_gain = neigh[ci as usize] - res * tot[ci as usize] * k[i] / m2;
            for &c in &touched {
                let gain = neigh[c as usize] - res * tot[c as usize] * k[i] / m2;
                if gain > best_gain + 1e-7 {
                    best = c;
                    best_gain = gain;
                }
            }
            tot[best as usize] += k[i];
            if best != ci {
                comm[i] = best;
                moved = true;
            }
            for &c in &touched {
                neigh[c as usize] = 0.0;
            }
            touched.clear();
        }
        if !moved {
            break;
        }
        improved = true;
    }
    (comm, improved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_cliques() {
        let mut e = vec![];
        for a in 0..4u32 {
            for b in a + 1..4 {
                e.push((a, b, 1.0));
                e.push((a + 4, b + 4, 1.0));
            }
        }
        e.push((0, 4, 0.1));
        let c = louvain(8, &e, 1.0);
        assert!(c[0] == c[1] && c[1] == c[2] && c[2] == c[3]);
        assert!(c[4] == c[5] && c[5] == c[6] && c[6] == c[7]);
        assert_ne!(c[0], c[4]);
    }
}
