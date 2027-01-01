/// The wind of a world: where it blows, how hard, and how it comes and goes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindConfig {
    /// How strong it is where nothing else says.
    pub strength: f64,
    /// Where it blows to, in columns.
    pub direction: (f64, f64),
    /// The middle of its force and how far gusts take it from there, as shares of its strength.
    pub gust: (f64, f64),
    /// Milliseconds the slow swell of the gusts takes to turn one radian, and their quick chop.
    pub gust_ms: (f64, f64),
    /// The share of a sway that belongs to its second, faster wave.
    pub sway_gust: f64,
    /// How much faster the second wave of a sway is than the first.
    pub sway_gust_rate: f64,
}

impl WindConfig {
    /// A fresh breeze towards the far right of the screen.
    pub const DEFAULT: Self = Self {
        strength: 1.5,
        direction: (0.74, 0.67),
        gust: (0.72, 0.28),
        gust_ms: (1800.0, 460.0),
        sway_gust: 0.3,
        sway_gust_rate: 2.3,
    };

    /// The share of its strength the wind has at `time_ms`.
    pub fn gust_at(&self, time_ms: f64) -> f64 {
        let (swell, chop) = self.gust_ms;
        self.gust.0 + self.gust.1 * (time_ms / swell).sin() * (time_ms / chop + 1.3).sin()
    }

    /// How hard a wind of `strength` pushes along x and along y at `time_ms`.
    pub fn push_at(&self, time_ms: f64, strength: f64) -> (f64, f64) {
        let force = strength * self.gust_at(time_ms);
        (self.direction.0 * force, self.direction.1 * force)
    }
}

impl Default for WindConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "breeze.test.rs"]
mod tests;
