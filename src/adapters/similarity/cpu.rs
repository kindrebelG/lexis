//! CPU similarity engine: inverted-index sparse dot products across all cores.
//! On vocabulary vectors (~1% dense) this beats dense GPU matmul (measured
//! ~6× at 26k files), so it is the default engine.

use crate::core::contexts::space::vector::{dot, Row, TopK};
use crate::ports::SimilarityEngine;
use rayon::prelude::*;

#[derive(Default)]
pub struct CpuSimilarity;

impl SimilarityEngine for CpuSimilarity {
    fn knn(&self, rows: &[Row], dim: usize, k: usize) -> Vec<Row> {
        let n = rows.len();
        let mut postings: Vec<Vec<(u32, f32)>> = vec![vec![]; dim];
        for (r, row) in rows.iter().enumerate() {
            for &(c, w) in row {
                postings[c as usize].push((r as u32, w));
            }
        }
        rows.par_iter()
            .enumerate()
            .map_init(
                || (vec![0f32; n], Vec::<u32>::new()),
                |(acc, touched), (r, row)| {
                    for &(c, w) in row {
                        for &(o, wo) in &postings[c as usize] {
                            if acc[o as usize] == 0.0 {
                                touched.push(o);
                            }
                            acc[o as usize] += w * wo;
                        }
                    }
                    let mut top = TopK::new(k);
                    for &o in touched.iter() {
                        if o as usize != r {
                            top.push(o, acc[o as usize]);
                        }
                        acc[o as usize] = 0.0;
                    }
                    touched.clear();
                    top.into_row()
                },
            )
            .collect()
    }

    fn gram(&self, rows: &[Row], _dim: usize) -> Vec<f32> {
        let n = rows.len();
        let mut m = vec![0f32; n * n];
        m.par_chunks_mut(n.max(1)).enumerate().for_each(|(i, line)| {
            for (j, cell) in line.iter_mut().enumerate() {
                *cell = dot(&rows[i], &rows[j]);
            }
        });
        m
    }

    fn describe(&self) -> String {
        format!("cpu × {}", rayon::current_num_threads())
    }

    fn accelerated(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::contexts::space::vector::normalize;

    #[test]
    fn nearest_neighbours() {
        let mut rows: Vec<Row> = vec![vec![(0, 1.0), (1, 1.0)], vec![(0, 1.0), (1, 0.9)], vec![(2, 1.0)]];
        rows.iter_mut().for_each(normalize);
        let nn = CpuSimilarity.knn(&rows, 3, 2);
        assert_eq!(nn[0][0].0, 1);
        assert!(nn[2].is_empty());
    }
}
