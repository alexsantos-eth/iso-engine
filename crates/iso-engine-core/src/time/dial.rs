use super::cycle::{DayCycle, MINUTES_PER_DAY};

/// Where a round clock of one turn a day points, with midnight at the bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayDial<P> {
    /// The phase that rules.
    pub phase: P,
    /// Minutes since midnight, 0 to 1439.
    pub minutes: u32,
}

impl<P: Copy + PartialEq> DayDial<P> {
    /// The dial at `tick`, or in the middle of `phase` when a scene forces one that is not ruling.
    pub fn at(cycle: &DayCycle<'_, P>, tick: u64, phase: P) -> Self {
        let now = cycle.at(tick);
        let minutes = match cycle.minutes_of(phase) {
            Some((from, to)) if now.phase != phase => (from + to) / 2 % MINUTES_PER_DAY,
            _ => now.minute,
        };
        Self {
            phase,
            minutes: minutes as u32,
        }
    }

    /// How far round the day it is, from 0 at midnight to just under 1.
    pub fn turn(self) -> f32 {
        self.minutes as f32 / MINUTES_PER_DAY as f32
    }

    /// The hour and the minute it shows.
    pub fn hour_minute(self) -> (u32, u32) {
        (self.minutes / 60, self.minutes % 60)
    }
}

impl<P: Copy + PartialEq> DayCycle<'_, P> {
    /// The phase that rules at `turn` of the day, where 0 and 1 are midnight.
    pub fn phase_at_turn(&self, turn: f32) -> P {
        self.phase_at_minute((turn.rem_euclid(1.0) * MINUTES_PER_DAY as f32) as u64)
    }
}

/// The unit offset (`x` right, `y` down) from the middle of the dial to `turn` of the day: noon is on top.
pub fn dial_direction(turn: f32) -> (f32, f32) {
    let angle = (turn - 0.5) * std::f32::consts::TAU;
    (angle.sin(), -angle.cos())
}

#[cfg(test)]
#[path = "dial.test.rs"]
mod tests;
