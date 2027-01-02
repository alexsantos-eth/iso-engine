use std::f64::consts::TAU;

/// How things move through the air.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    /// Blocks a second squared they fall at; below zero, they rise.
    pub gravity: f64,
    /// The share of its speed the air takes away in a second.
    pub drag: f64,
    /// How hard they waver along x and y, in columns a second.
    pub waver: (f64, f64),
    /// Milliseconds a waver takes to turn one radian.
    pub waver_ms: f64,
}

impl Flight {
    /// A straight line, without weight.
    pub const DEFAULT: Self = Self {
        gravity: 0.0,
        drag: 0.0,
        waver: (0.0, 0.0),
        waver_ms: 500.0,
    };

    /// What the waver adds to the speed of something `age_ms` old, along x and y.
    pub fn waver(&self, age_ms: f64, phase: f64) -> (f64, f64) {
        let turn = (age_ms / self.waver_ms + phase * TAU).sin();
        (self.waver.0 * turn, self.waver.1 * turn.cos())
    }
}

impl Default for Flight {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "flight.test.rs"]
mod tests;
