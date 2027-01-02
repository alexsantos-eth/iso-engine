/// The lines a loading screen says one after another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TipsConfig {
    /// Seconds each one stays.
    pub seconds: f64,
    /// How many lines it jumps each time, so that they do not come in the order they are written.
    pub stride: usize,
}

impl TipsConfig {
    /// A new line every four seconds.
    pub const DEFAULT: Self = Self {
        seconds: 4.0,
        stride: 7,
    };

    /// Which of `count` lines to say `seconds` into the load. All of them come before any comes again.
    pub fn index(&self, count: usize, seconds: f64) -> usize {
        if count == 0 {
            return 0;
        }
        let turn = (seconds.max(0.0) / self.seconds) as usize;
        let mut stride = self.stride.max(1);
        while shared(stride, count) > 1 {
            stride += 1;
        }
        (turn % count) * stride % count
    }
}

impl Default for TipsConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The greatest number that divides both `a` and `b`.
fn shared(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

#[cfg(test)]
#[path = "tips.test.rs"]
mod tests;
