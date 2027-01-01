use super::cycle::DEFAULT_TICKS_PER_DAY;

/// The tick a new world starts at: six in the morning of the default day.
pub const WORLD_START_TICK: u64 = DEFAULT_TICKS_PER_DAY / 4;

/// The age of a world, in ticks of the fixed step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldClock {
    /// Ticks since the midnight of day zero.
    pub tick: u64,
}

impl Default for WorldClock {
    fn default() -> Self {
        Self {
            tick: WORLD_START_TICK,
        }
    }
}

impl WorldClock {
    /// A clock that stands at `tick`.
    pub fn new(tick: u64) -> Self {
        Self { tick }
    }

    /// Moves the clock on and returns the new tick; an overflow leaves it unchanged.
    pub fn advance(&mut self, ticks: u64) -> Result<u64, ClockOverflow> {
        self.tick = self.tick.checked_add(ticks).ok_or(ClockOverflow)?;
        Ok(self.tick)
    }
}

/// The clock ran past the last tick it can count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockOverflow;

/// What a clock on the wall shows. Written out, it reads `HH:MM`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockTime {
    /// Whole days since the world's day zero.
    pub day: u64,
    /// Hour, 0 to 23.
    pub hour: u8,
    /// Minute, 0 to 59.
    pub minute: u8,
}

impl std::fmt::Display for ClockTime {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(out, "{:02}:{:02}", self.hour, self.minute)
    }
}

#[cfg(test)]
#[path = "clock.test.rs"]
mod tests;
