use super::noise::lattice_at;

/// Which of `count` equally likely looks column `(x, y)` takes, each column on its own. `count` is at least 1.
pub fn look_of(seed: u64, x: i32, y: i32, count: usize) -> usize {
    let pick = lattice_at(seed, i64::from(x), i64::from(y)) * count as f64;
    (pick as usize).min(count.saturating_sub(1))
}

/// Picks a variant one column at a time, without the clumps of a [`VariantPicker`](super::VariantPicker).
#[derive(Clone, Debug, PartialEq)]
pub struct CellPicker {
    seed: u64,
    /// The running sum of the chances: a roll under the `n`th picks variant `n`.
    below: Vec<f64>,
}

impl CellPicker {
    /// `chances` is the share of all columns each variant covers, in order; `None` if none covers any.
    pub fn new(seed: u64, chances: &[f64]) -> Option<Self> {
        let mut total = 0.0;
        let below: Vec<f64> = chances
            .iter()
            .map(|chance| {
                total += chance.max(0.0);
                total
            })
            .collect();
        (total > 0.0).then_some(Self { seed, below })
    }

    /// The variant of column `(x, y)`, or `None` for the material's own plain top.
    pub fn pick(&self, x: i32, y: i32) -> Option<usize> {
        let roll = lattice_at(self.seed, i64::from(x), i64::from(y));
        self.below.iter().position(|limit| roll < *limit)
    }
}

#[cfg(test)]
#[path = "cell_picker.test.rs"]
mod tests;
