/// Something that is heard now and then, such as an animal that calls, and never twice in a row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RareCall {
    /// The least milliseconds between two calls.
    pub gap_ms: f64,
    /// Past the gap, how many calls a minute to expect.
    pub per_minute: f64,
}

impl RareCall {
    /// A call every few minutes.
    pub const DEFAULT: Self = Self {
        gap_ms: 120_000.0,
        per_minute: 1.0,
    };

    /// Whether to call in a frame of `elapsed_ms`, `since_ms` after the last time, with a chance `level` and a `roll`.
    pub fn is_due(&self, level: f64, elapsed_ms: f64, since_ms: f64, roll: f64) -> bool {
        since_ms >= self.gap_ms
            && roll < level.clamp(0.0, 1.0) * self.per_minute * elapsed_ms.max(0.0) / 60_000.0
    }
}

impl Default for RareCall {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "rare_call.test.rs"]
mod tests;
