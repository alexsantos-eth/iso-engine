use crate::projection::GridPoint;

/// How far things are heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HearingConfig {
    /// Columns within which a source is heard at its full volume.
    pub near: f64,
    /// Columns from which it is not heard at all.
    pub far: f64,
}

impl HearingConfig {
    /// A source is full close by and gone a dozen columns away.
    pub const DEFAULT: Self = Self {
        near: 1.5,
        far: 12.0,
    };

    /// How loud a source `distance` columns away is, from 0 to 1.
    pub fn gain(&self, distance: f64) -> f64 {
        if !distance.is_finite() || distance >= self.far {
            return 0.0;
        }
        if distance <= self.near {
            return 1.0;
        }
        let left = (self.far - distance) / (self.far - self.near);
        left * left
    }

    /// How loud a source at `source` is for someone at `listener`, from 0 to 1.
    pub fn gain_between(&self, source: GridPoint, listener: GridPoint) -> f64 {
        self.gain(columns_between(source, listener))
    }
}

impl Default for HearingConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Columns from one point of the ground to another, in a straight line.
pub fn columns_between(a: GridPoint, b: GridPoint) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// How loud several sources of the same kind are together: each one adds, and they never pass 1.
pub fn heard_together(gains: impl IntoIterator<Item = f64>) -> f64 {
    1.0 - gains
        .into_iter()
        .map(|gain| 1.0 - gain.clamp(0.0, 1.0))
        .product::<f64>()
}

/// A level `elapsed_ms` after it was `current`, on its way to `target`; it covers half of it each `half_life_ms`.
pub fn ease_level(current: f64, target: f64, elapsed_ms: f64, half_life_ms: f64) -> f64 {
    let keep = 0.5_f64.powf(elapsed_ms.max(0.0) / half_life_ms);
    target + (current - target) * keep
}

#[cfg(test)]
#[path = "hearing.test.rs"]
mod tests;
