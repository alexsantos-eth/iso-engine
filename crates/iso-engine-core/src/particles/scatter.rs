use std::f64::consts::TAU;

/// Cheap chance for things that fly: the same numbers for the same seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scatter {
    state: u64,
}

impl Scatter {
    /// The chance of `seed`.
    pub const fn new(seed: u64) -> Self {
        Self { state: seed | 1 }
    }

    /// The next number, out of all the whole ones.
    pub fn bits(&mut self) -> u64 {
        let mut value = self.state;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.state = value;
        value.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// The next number, in `[0, 1)`.
    pub fn unit(&mut self) -> f64 {
        (self.bits() >> 11) as f64 / (1u64 << 53) as f64
    }

    /// The next number, from `low` up to `high`.
    pub fn range(&mut self, low: f64, high: f64) -> f64 {
        low + (high - low) * self.unit()
    }

    /// The next angle, in radians over a full turn.
    pub fn angle(&mut self) -> f64 {
        self.unit() * TAU
    }

    /// One of `items`, or `None` when there are none.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        let count = items.len() as u64;
        let index = self.bits().checked_rem(count)?;
        items.get(index as usize)
    }

    /// A point of the disc of `radius` around `(x, y)`, as likely in one place as in another.
    pub fn in_disc(&mut self, (x, y): (f64, f64), radius: f64) -> (f64, f64) {
        let away = radius * self.unit().sqrt();
        let angle = self.angle();
        (x + away * angle.cos(), y + away * angle.sin())
    }
}

#[cfg(test)]
#[path = "scatter.test.rs"]
mod tests;
