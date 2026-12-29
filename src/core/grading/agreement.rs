//! Agreement between a found partition and a reference partition:
//! purity, completeness (inverse purity), normalised mutual information.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy)]
pub struct Agreement {
    /// Share of items placed in some cluster.
    pub coverage: f64,
    /// Avg over clusters: how much each is one true class (size-weighted).
    pub purity: f64,
    /// Avg over classes: how much each lands in one cluster (size-weighted).
    pub completeness: f64,
    /// Normalised mutual information (arithmetic mean normalisation), over
    /// all items with unassigned items as singletons.
    pub nmi: f64,
}

/// `found[i]` is item i's cluster (None = unassigned); `truth[i]` its class.
pub fn agreement(found: &[Option<usize>], truth: &[usize]) -> Agreement {
    let n = truth.len();
    if n == 0 {
        return Agreement { coverage: 0.0, purity: 0.0, completeness: 0.0, nmi: 0.0 };
    }
    let assigned: Vec<(usize, usize)> = found.iter().zip(truth).filter_map(|(f, t)| f.map(|f| (f, *t))).collect();
    let coverage = assigned.len() as f64 / n as f64;

    let mut joint: HashMap<(usize, usize), usize> = HashMap::new();
    for &(f, t) in &assigned {
        *joint.entry((f, t)).or_insert(0) += 1;
    }
    let best = |by_first: bool| -> f64 {
        let mut m: HashMap<usize, usize> = HashMap::new();
        for (&(f, t), &c) in &joint {
            let k = if by_first { f } else { t };
            let e = m.entry(k).or_insert(0);
            *e = (*e).max(c);
        }
        m.values().sum::<usize>() as f64 / assigned.len().max(1) as f64
    };
    let purity = best(true);
    let completeness = {
        // Against all items of each class, so unassigned items count as lost.
        let mut m: HashMap<usize, usize> = HashMap::new();
        for (&(_, t), &c) in &joint {
            let e = m.entry(t).or_insert(0);
            *e = (*e).max(c);
        }
        m.values().sum::<usize>() as f64 / n as f64
    };

    // NMI with unassigned items as their own singleton clusters.
    let labels: Vec<usize> = found.iter().enumerate().map(|(i, f)| f.unwrap_or(1_000_000 + i)).collect();
    let nmi = nmi(&labels, truth);
    Agreement { coverage, purity, completeness, nmi }
}

fn entropy(counts: impl Iterator<Item = usize>, n: f64) -> f64 {
    counts.filter(|&c| c > 0).map(|c| {
        let p = c as f64 / n;
        -p * p.ln()
    }).sum()
}

fn nmi(a: &[usize], b: &[usize]) -> f64 {
    let n = a.len() as f64;
    let mut ca: HashMap<usize, usize> = HashMap::new();
    let mut cb: HashMap<usize, usize> = HashMap::new();
    let mut cab: HashMap<(usize, usize), usize> = HashMap::new();
    for (&x, &y) in a.iter().zip(b) {
        *ca.entry(x).or_insert(0) += 1;
        *cb.entry(y).or_insert(0) += 1;
        *cab.entry((x, y)).or_insert(0) += 1;
    }
    let ha = entropy(ca.values().copied(), n);
    let hb = entropy(cb.values().copied(), n);
    let mi: f64 = cab
        .iter()
        .map(|(&(x, y), &c)| {
            let pxy = c as f64 / n;
            pxy * (pxy / ((ca[&x] as f64 / n) * (cb[&y] as f64 / n))).ln()
        })
        .sum();
    if ha + hb == 0.0 { 1.0 } else { 2.0 * mi / (ha + hb) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_and_random() {
        let truth = [0, 0, 0, 1, 1, 1];
        let a = agreement(&[Some(5), Some(5), Some(5), Some(7), Some(7), Some(7)], &truth);
        assert!((a.nmi - 1.0).abs() < 1e-9 && a.purity == 1.0 && a.completeness == 1.0);
        let b = agreement(&[Some(0), Some(1), Some(0), Some(1), Some(0), Some(1)], &truth);
        assert!(b.nmi < 0.2);
        let c = agreement(&[Some(0), Some(0), None, Some(1), Some(1), None], &truth);
        assert!((c.coverage - 4.0 / 6.0).abs() < 1e-9 && c.purity == 1.0);
    }
}
