use super::clock::ClockTime;

/// Minutes on the face of the clock in a day.
pub const MINUTES_PER_DAY: u64 = 24 * 60;

/// Ticks in a day of the default cycle: twenty minutes at the default step.
pub const DEFAULT_TICKS_PER_DAY: u64 = 24_000;

/// One phase of a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayPhase<P> {
    /// The game's name for it.
    pub phase: P,
    /// How long it lasts, in ticks.
    pub ticks: u64,
    /// How long it lasts on the face of the clock, in minutes.
    pub minutes: u64,
}

/// A cycle whose phases do not make a whole day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidDayCycle;

/// A day made of any number of phases, each as long as the game wants.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayCycle<'a, P> {
    phases: &'a [DayPhase<P>],
    first_tick: u64,
    first_minute: u64,
    ticks_per_day: u64,
}

/// Where a tick falls in its day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DayMoment<P> {
    /// The phase that rules.
    pub phase: P,
    /// Minute on the face of the clock, 0 to 1439.
    pub minute: u64,
    /// How many phase changes the world has gone through.
    pub changes: u64,
    /// Ticks left until the next change.
    pub to_change: u64,
}

impl<'a, P> DayCycle<'a, P> {
    /// A day whose first phase starts at `first_tick`, when the clock shows `first_minute`.
    pub const fn new(
        phases: &'a [DayPhase<P>],
        first_tick: u64,
        first_minute: u64,
    ) -> Result<Self, InvalidDayCycle> {
        let (mut ticks_per_day, mut minutes) = (0, 0);
        let mut index = 0;
        while index < phases.len() {
            let phase = &phases[index];
            if phase.ticks == 0 || phase.minutes == 0 || phase.minutes > MINUTES_PER_DAY {
                return Err(InvalidDayCycle);
            }
            if phase.ticks > u32::MAX as u64 {
                return Err(InvalidDayCycle);
            }
            ticks_per_day += phase.ticks;
            minutes += phase.minutes;
            index += 1;
        }
        if minutes != MINUTES_PER_DAY || first_tick >= ticks_per_day || first_minute >= minutes {
            return Err(InvalidDayCycle);
        }
        Ok(Self {
            phases,
            first_tick,
            first_minute,
            ticks_per_day,
        })
    }

    /// Ticks in a whole day.
    pub const fn ticks_per_day(&self) -> u64 {
        self.ticks_per_day
    }

    /// The phases, in the order the day runs through them.
    pub const fn phases(&self) -> &'a [DayPhase<P>] {
        self.phases
    }
}

impl<P: Copy + PartialEq> DayCycle<'_, P> {
    /// The phase, the time and the changes at `tick`.
    pub fn at(&self, tick: u64) -> DayMoment<P> {
        let since_first = tick % self.ticks_per_day + self.ticks_per_day - self.first_tick;
        let days = tick / self.ticks_per_day + since_first / self.ticks_per_day;
        let mut into = since_first % self.ticks_per_day;
        let mut minute = self.first_minute;
        let mut index = 0;
        while into >= self.phases[index].ticks {
            into -= self.phases[index].ticks;
            minute += self.phases[index].minutes;
            index += 1;
        }
        let now = self.phases[index];
        DayMoment {
            phase: now.phase,
            minute: (minute + into * now.minutes / now.ticks) % MINUTES_PER_DAY,
            changes: days
                .saturating_mul(self.phases.len() as u64)
                .saturating_add(index as u64),
            to_change: now.ticks - into,
        }
    }

    /// The phase that rules at `tick`.
    pub fn phase_at(&self, tick: u64) -> P {
        self.at(tick).phase
    }

    /// The day and the hour the clock shows at `tick`.
    pub fn clock_time(&self, tick: u64) -> ClockTime {
        let minute = self.at(tick).minute;
        ClockTime {
            day: tick / self.ticks_per_day,
            hour: (minute / 60) as u8,
            minute: (minute % 60) as u8,
        }
    }

    /// The phase that rules when the clock shows `minute`, which wraps past the end of the day.
    pub fn phase_at_minute(&self, minute: u64) -> P {
        let mut into =
            (minute % MINUTES_PER_DAY + MINUTES_PER_DAY - self.first_minute) % MINUTES_PER_DAY;
        let mut index = 0;
        while into >= self.phases[index].minutes {
            into -= self.phases[index].minutes;
            index += 1;
        }
        self.phases[index].phase
    }

    /// The minutes `phase` starts and ends at, or `None` if the day lacks it; the end may pass midnight.
    pub fn minutes_of(&self, phase: P) -> Option<(u64, u64)> {
        let mut start = self.first_minute;
        for each in self.phases {
            if each.phase == phase {
                let start = start % MINUTES_PER_DAY;
                return Some((start, start + each.minutes));
            }
            start += each.minutes;
        }
        None
    }
}

/// The phases of the engine's own day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DayNight {
    /// The sun is up, from six to twenty-one.
    Day,
    /// It is not.
    Night,
}

/// The phases of [`DayCycle::DEFAULT`]: the night takes nine hours of the clock but passes twice as fast.
const DAY_AND_NIGHT: [DayPhase<DayNight>; 2] = [
    DayPhase {
        phase: DayNight::Day,
        ticks: 19_500,
        minutes: 15 * 60,
    },
    DayPhase {
        phase: DayNight::Night,
        ticks: 4_500,
        minutes: 9 * 60,
    },
];

impl DayCycle<'static, DayNight> {
    /// The engine's own day: a long day, and a night that passes in half its time.
    pub const DEFAULT: Self = match Self::new(&DAY_AND_NIGHT, DEFAULT_TICKS_PER_DAY / 4, 6 * 60) {
        Ok(cycle) => cycle,
        Err(_) => panic!("the default phases make a day"),
    };
}

impl Default for DayCycle<'static, DayNight> {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "cycle.test.rs"]
mod tests;
