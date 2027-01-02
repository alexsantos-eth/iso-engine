use crate::grid::WorldCoord;
use crate::terrain::noise::lattice_at;

/// Rows of noise from one draw of a place to the next.
const STRIDE: i64 = 7_919;

/// What to try on a place, one after another: the more something weighs, the sooner it tends to come.
#[derive(Clone, Debug)]
pub struct Picks {
    seed: u64,
    at: WorldCoord,
    draw: i64,
    must: Option<usize>,
    options: Vec<(usize, f64)>,
}

impl Picks {
    /// Draws among `options`, each with its weight. What weighs nothing is left out.
    pub fn new(seed: u64, at: WorldCoord, options: impl IntoIterator<Item = (usize, f64)>) -> Self {
        let options = options.into_iter().filter(|(_, weight)| *weight > 0.0);
        Self {
            seed,
            at,
            draw: 0,
            must: None,
            options: options.collect(),
        }
    }

    /// The same with `must` before everything else, if there is any.
    pub fn after(mut self, must: Option<usize>) -> Self {
        self.options.retain(|(option, _)| must != Some(*option));
        self.must = must;
        self
    }
}

impl Iterator for Picks {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        if let Some(must) = self.must.take() {
            self.draw += 1;
            return Some(must);
        }
        let total: f64 = self.options.iter().map(|(_, weight)| weight).sum();
        let (x, y) = (i64::from(self.at.x), i64::from(self.at.y));
        let mut roll = lattice_at(self.seed, x, y + self.draw * STRIDE) * total;
        self.draw += 1;
        let picked = self.options.iter().position(|(_, weight)| {
            let is_it = roll < *weight;
            roll -= weight;
            is_it
        });
        let last = self.options.len().checked_sub(1)?;
        Some(self.options.remove(picked.unwrap_or(last)).0)
    }
}

#[cfg(test)]
#[path = "picks.test.rs"]
mod tests;
