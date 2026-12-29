//! Static word embeddings (model2vec-style: one vector per WordPiece token).
//! Pure data and lookup; loading lives in an adapter.

use std::collections::HashMap;

pub struct Embeddings {
    pub dim: usize,
    /// Row-major token vectors.
    pub data: Vec<f32>,
    /// Token -> row. Continuation pieces carry the `##` prefix.
    pub vocab: HashMap<String, u32>,
}

impl Embeddings {
    /// Vector for a whole word: the token itself, or the mean of its greedy
    /// WordPiece split. `None` when nothing matches.
    pub fn word(&self, w: &str) -> Option<Vec<f32>> {
        if let Some(&id) = self.vocab.get(w) {
            return Some(self.row(id).to_vec());
        }
        let mut out = vec![0f32; self.dim];
        let (mut start, mut pieces) = (0usize, 0usize);
        let b = w.as_bytes();
        while start < b.len() {
            let mut end = b.len();
            let mut hit = None;
            while end > start {
                let piece = if start == 0 { w[start..end].to_string() } else { format!("##{}", &w[start..end]) };
                if let Some(&id) = self.vocab.get(&piece) {
                    hit = Some(id);
                    break;
                }
                end -= 1;
            }
            let id = hit?;
            for (o, v) in out.iter_mut().zip(self.row(id)) {
                *o += v;
            }
            pieces += 1;
            start = end;
        }
        if pieces == 0 {
            return None;
        }
        let n = out.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9);
        out.iter_mut().for_each(|x| *x /= n);
        Some(out)
    }

    fn row(&self, id: u32) -> &[f32] {
        let i = id as usize * self.dim;
        &self.data[i..i + self.dim]
    }
}
