use crate::actors::{BumpConfig, JumpConfig, LedgeConfig, StairsConfig};
use crate::simulation::TICKS_PER_SECOND;

/// A hop over level ground, only for show: the step lands where a walk would.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HopConfig {
    /// Share of the steps over level ground that are hopped.
    pub chance: f64,
    /// Blocks its feet rise at the top.
    pub height: f64,
    /// Hops that make up one step.
    pub per_step: u32,
}

/// How a shy creature bolts from a threat.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FleeConfig {
    /// How near the threat has to be, in cells along either axis.
    pub radius: i32,
    /// Columns per second it bolts at.
    pub speed: f64,
    /// Most cells one dash covers before it looks about again.
    pub cells: i32,
}

/// How a species wanders: its pace, its leash, its rests and the ground it takes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WanderConfig {
    /// Columns per second it walks.
    pub speed: f64,
    /// Columns it strays from its home, along either axis.
    pub leash: i32,
    /// Shortest and longest rest between two strolls, in ticks.
    pub rest_ticks: (i32, i32),
    /// Fewest and most cells of a stroll.
    pub stroll_cells: (i32, i32),
    /// Whether it climbs blocks one higher and takes stairs.
    pub climbs: bool,
    /// Whether it walks off a block onto ground one lower.
    pub drops: bool,
    /// Whether it walks sideways, facing across its way.
    pub sideways: bool,
    /// Whether it turns back when its way is closed in the middle of a stroll.
    pub turns_back: bool,
    /// Its hops, if it takes any.
    pub hop: Option<HopConfig>,
    /// How it flees, if it is shy.
    pub flee: Option<FleeConfig>,
    /// How it is thrown out of the body that presses on it.
    pub bump: BumpConfig,
    /// Share of its offset from the cell it keeps each tick once it is no longer pushed.
    pub settle: f64,
    /// Farthest it is thrown from its cell, in columns.
    pub drift: f64,
}

/// How the steps that are not level go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepConfig {
    /// Ticks it rests when every way out of its cell is closed.
    pub blocked_rest_ticks: i32,
    /// Columns per second it walks to the wall and on to the centre during a climb.
    pub climb_speed: f64,
    /// Share of a cell walked up to the wall before a climb.
    pub climb_approach: f64,
    /// Share of a cell walked on to the centre after it.
    pub climb_settle: f64,
    /// Share of the step at which it leaves the edge of a block and falls.
    pub drop_edge: f64,
    /// Blocks per tick a fall speeds up by each tick.
    pub gravity: f64,
    /// Its walk up and down a flight of stairs.
    pub stairs: StairsConfig,
    /// Its pull over a ledge.
    pub ledge: LedgeConfig,
}

impl HopConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        chance: 0.3,
        height: 0.2,
        per_step: 2,
    };
}

impl FleeConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        radius: 3,
        speed: 2.2,
        cells: 3,
    };

    /// Columns it covers in a tick.
    pub const fn step(&self) -> f64 {
        self.speed / TICKS_PER_SECOND as f64
    }
}

impl WanderConfig {
    /// The engine's own values: a calm animal of level ground that turns back at a wall.
    pub const DEFAULT: Self = Self {
        speed: 1.2,
        leash: 6,
        rest_ticks: (40, 160),
        stroll_cells: (1, 4),
        climbs: false,
        drops: true,
        sideways: false,
        turns_back: true,
        hop: None,
        flee: None,
        bump: BumpConfig::DEFAULT,
        settle: 0.9,
        drift: 0.8,
    };

    /// Columns it covers in a tick.
    pub const fn step(&self) -> f64 {
        self.speed / TICKS_PER_SECOND as f64
    }
}

impl StepConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        blocked_rest_ticks: 20,
        climb_speed: 1.2,
        climb_approach: 0.3,
        climb_settle: 0.25,
        drop_edge: 0.6,
        gravity: JumpConfig::DEFAULT.gravity(),
        stairs: StairsConfig::DEFAULT,
        ledge: LedgeConfig::DEFAULT,
    };

    /// Columns it covers in a tick on the walked parts of a climb.
    const fn climb_step(&self) -> f64 {
        self.climb_speed / TICKS_PER_SECOND as f64
    }

    /// Ticks a climb takes from one centre to the next.
    pub fn climb_ticks(&self) -> f64 {
        (self.climb_approach + self.climb_settle) / self.climb_step() + f64::from(self.ledge.ticks)
    }

    /// Where a climb is at `progress` (0 to 1) of its step.
    pub fn climb_at(&self, progress: f64) -> ClimbPoint {
        let ticks = progress.clamp(0.0, 1.0) * self.climb_ticks();
        let approach = self.climb_approach / self.climb_step();
        let pull = f64::from(self.ledge.ticks);
        if ticks < approach {
            return ClimbPoint {
                advance: ticks * self.climb_step(),
                rise: 0.0,
                pull: None,
            };
        }
        let over = 1.0 - self.climb_approach - self.climb_settle;
        if ticks < approach + pull {
            let pulled = (ticks - approach) / pull;
            return ClimbPoint {
                advance: self.climb_approach + over * self.ledge.advance(pulled),
                rise: self.ledge.rise(pulled),
                pull: Some(pulled),
            };
        }
        let settled = (ticks - approach - pull) * self.climb_step();
        ClimbPoint {
            advance: (1.0 - self.climb_settle + settled).min(1.0),
            rise: 1.0,
            pull: None,
        }
    }

    /// Blocks fallen `ticks` ticks after walking off an edge, one at most.
    pub fn fall_at(&self, ticks: f64) -> f64 {
        (self.gravity * ticks.max(0.0).powi(2) / 2.0).min(1.0)
    }
}

/// A moment of a climb onto the next cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClimbPoint {
    /// Share of the cell advanced.
    pub advance: f64,
    /// Share of the block risen.
    pub rise: f64,
    /// How far into the pull over the ledge it is, or `None` while it walks.
    pub pull: Option<f64>,
}

impl Default for HopConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for FleeConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for WanderConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for StepConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
