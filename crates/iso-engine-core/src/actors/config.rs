use crate::simulation::TICKS_PER_SECOND;

/// The body of an actor and where it may step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BodyConfig {
    /// Half the side of the square its feet take on the ground, in columns.
    pub radius: f64,
    /// How tall it is, in blocks.
    pub height: f64,
    /// Most blocks it goes up or down from one column to the next.
    pub max_climb: f64,
    /// Blocks a top may stand above its feet and still be stepped onto in one tick.
    pub step_height: f64,
    /// Whether it pulls itself up ledges higher than a step; without it only stairs take it up.
    pub climbs_ledges: bool,
    /// Whether it walks into liquids; without it their shore is a wall.
    pub wades: bool,
}

/// How a jump and a fall go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JumpConfig {
    /// Blocks the feet rise at the top of a jump.
    pub height: f64,
    /// Ticks a jump lasts on flat ground, from take-off to landing.
    pub ticks: i32,
    /// Ticks a press waits for the landing.
    pub buffer_ticks: i32,
    /// Ticks jumping remains possible after leaving a ledge.
    pub coyote_ticks: i32,
    /// Jumps that can be taken in the air before landing.
    pub air_jumps: i32,
    /// Share of the take-off speed kept once the key is released.
    pub cut: f64,
    /// Fastest fall, in blocks per tick.
    pub max_fall_speed: f64,
    /// Ticks the landing pose is shown.
    pub landing_ticks: i32,
    /// Ticks the take-off pose is shown.
    pub takeoff_ticks: i32,
}

/// How a flight of stairs is walked.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StairsConfig {
    /// Ticks a flight of one block lasts.
    pub ticks: i32,
    /// Columns of the stairs block crossed when the top is reached.
    pub reach: f64,
    /// Share of the top face crossed from its upper edge before the walk down starts.
    pub descent_share: f64,
    /// Treads of a flight.
    pub steps: i32,
    /// Share of a tread's time spent moving onto it; the rest it is stood on.
    pub lift_share: f64,
    /// Blocks the body pops over each tread.
    pub hop: f64,
    /// Share of a flight over which a body off centre slides onto its centreline.
    pub align_share: f64,
}

/// How a body pulls itself up a ledge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LedgeConfig {
    /// Ticks a climb of one block lasts.
    pub ticks: i32,
    /// Share of the climb the feet take to rise; the rest carries the body over the edge.
    pub rise_share: f64,
    /// Columns walked past the edge during the climb.
    pub reach: f64,
}

/// How a body is thrown back by what it walks into.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BumpConfig {
    /// Share of the speed of the impact it is thrown back with; `0` turns bumps off.
    pub restitution: f64,
    /// Slowest impact that throws it back, in columns per tick.
    pub min_impact: f64,
    /// Share of the push that survives each tick.
    pub decay: f64,
    /// Push, in columns per tick, under which it is over.
    pub rest: f64,
    /// Hardest push out of a body it ended up inside, in columns per tick.
    pub max_push: f64,
    /// Ticks after a bump during which another one only stops it.
    pub cooldown_ticks: i32,
}

/// When an actor that got stuck or lost is put back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RescueConfig {
    /// Blocks under the last ground it stood on at which a fall ends there.
    pub drop: f64,
    /// Ticks boxed in, trying to walk, after which it returns to where it last jumped.
    pub boxed_ticks: i32,
}

/// Everything about how an actor walks, runs, jumps and bumps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WalkerConfig {
    /// Its body.
    pub body: BodyConfig,
    /// Columns per second it walks.
    pub walk_speed: f64,
    /// Columns per second it runs.
    pub run_speed: f64,
    /// Columns per tick gained each tick on the ground.
    pub ground_accel: f64,
    /// Columns per tick lost each tick on the ground once it lets go.
    pub ground_brake: f64,
    /// Columns per tick gained each tick in the air.
    pub air_accel: f64,
    /// Columns per tick lost each tick in the air once it lets go.
    pub air_brake: f64,
    /// Widest sideways step taken to clear a small corner, in columns.
    pub corner_nudge: f64,
    /// Its jumps and falls.
    pub jump: JumpConfig,
    /// How it takes stairs.
    pub stairs: StairsConfig,
    /// How it climbs ledges, when its body does.
    pub ledge: LedgeConfig,
    /// How it is thrown back.
    pub bump: BumpConfig,
    /// When it is put back.
    pub rescue: RescueConfig,
}

impl BodyConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        radius: 0.2,
        height: 0.6,
        max_climb: 1.0,
        step_height: 0.25,
        climbs_ledges: false,
        wades: false,
    };
}

impl JumpConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        height: 0.85,
        ticks: 10,
        buffer_ticks: 2,
        coyote_ticks: 2,
        air_jumps: 1,
        cut: 0.6,
        max_fall_speed: 0.6,
        landing_ticks: 3,
        takeoff_ticks: 2,
    };

    /// Blocks per tick the feet rise at take-off.
    pub const fn take_off_speed(&self) -> f64 {
        (4.0 * self.height) / self.ticks as f64
    }

    /// Blocks per tick the upward speed drops each tick in the air.
    pub const fn gravity(&self) -> f64 {
        (8.0 * self.height) / ((self.ticks as f64) * (self.ticks as f64))
    }

    /// Fastest the feet go on rising once the key is released.
    pub const fn cut_speed(&self) -> f64 {
        self.take_off_speed() * self.cut
    }
}

impl StairsConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        ticks: 16,
        reach: 0.95,
        descent_share: 0.2,
        steps: 4,
        lift_share: 0.6,
        hop: 0.08,
        align_share: 0.4,
    };
}

impl LedgeConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        ticks: 12,
        rise_share: 0.7,
        reach: 0.25,
    };
}

impl BumpConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        restitution: 0.9,
        min_impact: 0.05 * 1.2,
        decay: 0.5,
        rest: 0.01,
        max_push: 0.3,
        cooldown_ticks: 12,
    };
}

impl RescueConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        drop: 2.0,
        boxed_ticks: 30,
    };
}

impl WalkerConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        body: BodyConfig::DEFAULT,
        walk_speed: 3.0,
        run_speed: 4.0,
        ground_accel: 0.05,
        ground_brake: 0.03,
        air_accel: 0.04,
        air_brake: 0.025,
        corner_nudge: 0.04,
        jump: JumpConfig::DEFAULT,
        stairs: StairsConfig::DEFAULT,
        ledge: LedgeConfig::DEFAULT,
        bump: BumpConfig::DEFAULT,
        rescue: RescueConfig::DEFAULT,
    };

    /// Most columns a walk covers in a tick.
    pub const fn walk_step(&self) -> f64 {
        self.walk_speed / TICKS_PER_SECOND as f64
    }

    /// Most columns a run covers in a tick.
    pub const fn run_step(&self) -> f64 {
        self.run_speed / TICKS_PER_SECOND as f64
    }
}

impl Default for BodyConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for JumpConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for StairsConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for LedgeConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for BumpConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for RescueConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Default for WalkerConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
