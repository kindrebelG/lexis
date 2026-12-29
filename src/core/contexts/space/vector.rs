//! Sparse vector math shared by the domain and similarity adapters.

/// A sparse row: (column, weight), sorted by column.
pub type Row = Vec<(u32, f32)>;

/// Scale a row to unit length (no-op for empty rows).
pub fn normalize(row: &mut Row) {
    let norm = row.iter().map(|(_, w)| w * w).sum::<f32>().sqrt();
    if norm > 0.0 {
        for (_, w) in row.iter_mut() {
            *w /= norm;
        }
    }
}

/// Dot product of two rows sorted by column.
pub fn dot(a: &Row, b: &Row) -> f32 {
    let (mut i, mut j, mut s) = (0, 0, 0.0);
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                s += a[i].1 * b[j].1;
                i += 1;
                j += 1;
            }
        }
    }
    s
}

/// Bounded best-first list: keeps the `k` highest scores, ties by lower id.
pub struct TopK {
    k: usize,
    v: Vec<(u32, f32)>,
}

impl TopK {
    pub fn new(k: usize) -> Self {
        TopK { k, v: Vec::with_capacity(k + 1) }
    }

    #[inline]
    pub fn push(&mut self, id: u32, s: f32) {
        if self.k == 0 || (self.v.len() == self.k && s <= self.v[self.k - 1].1) {
            return;
        }
        let pos = self.v.partition_point(|&(oid, os)| os > s || (os == s && oid < id));
        self.v.insert(pos, (id, s));
        self.v.truncate(self.k);
    }

    pub fn into_row(self) -> Row {
        self.v
    }
}
