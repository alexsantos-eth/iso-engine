use super::body::BlockReason;
use super::config::{JumpConfig, LedgeConfig, StairsConfig, WalkerConfig};
use super::ground::{Ground, elevation_at};
use crate::projection::GridPoint;
use crate::terrain::Material;

/// No movement.
pub(super) const STILL: GridPoint = GridPoint { x: 0.0, y: 0.0 };

/// Where an actor is or was, and how it was moving.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WalkerPosition {
    /// Column coordinate of its feet.
    pub x: f64,
    /// Row coordinate of its feet.
    pub y: f64,
    /// Level of the ground under it.
    pub elevation: f64,
    /// Blocks its feet are over that ground.
    pub height: f64,
    /// Columns per tick it was moving at.
    pub velocity: GridPoint,
    /// Blocks per tick it was rising at, or `None` at rest on a surface.
    pub vertical_speed: Option<f64>,
}

/// Where to draw an actor between two ticks.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RenderPosition {
    /// Column coordinate of its feet.
    pub x: f64,
    /// Row coordinate of its feet.
    pub y: f64,
    /// Level of the ground under it.
    pub elevation: f64,
    /// Blocks its feet are over that ground.
    pub height: f64,
}

/// A flight of stairs or a ledge being climbed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Climb {
    /// Where it started.
    pub from: GridPoint,
    /// Where it ends.
    pub to: GridPoint,
    /// The way it goes, as a unit vector.
    pub direction: GridPoint,
    /// Level of the feet when it started.
    pub feet: f64,
    /// Blocks gained by the end, negative on the way down.
    pub rise: f64,
    /// Ticks it lasts.
    pub ticks: i32,
    /// Ticks gone.
    pub tick: i32,
    /// Whether it is a flight of stairs rather than a ledge.
    pub stairs: bool,
}

impl Climb {
    /// Share of the rise and share of the way it has gone at `progress` (0 to 1).
    pub fn shares(&self, config: &WalkerConfig, progress: f64) -> (f64, f64) {
        climb_shares(&config.stairs, &config.ledge, self.stairs, progress)
    }
}

/// Share of the rise and share of the way a climb has gone at `progress` (0 to 1).
pub fn climb_shares(
    stairs: &StairsConfig,
    ledge: &LedgeConfig,
    on_stairs: bool,
    progress: f64,
) -> (f64, f64) {
    if on_stairs {
        return (stairs.rise(progress), progress.clamp(0.0, 1.0));
    }
    (ledge.rise(progress), ledge.advance(progress))
}

/// What happened to an actor, for its sounds, its dust and its poses. Counters only go up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Feedback {
    /// Times it took off.
    pub jumps: i32,
    /// Times it landed.
    pub landings: i32,
    /// Jumps it could not take.
    pub rejections: i32,
    /// Why it could not take the last one.
    pub rejected: Option<BlockReason>,
    /// Ticks it has been in the air.
    pub air_ticks: i32,
    /// Ticks left of its landing pose.
    pub landing_ticks: i32,
    /// Blocks per tick it was falling at when it landed.
    pub impact: f64,
    /// Whether it is in the air because it jumped.
    pub leap: bool,
    /// Whether that jump was taken in the air.
    pub air_jump: bool,
    /// Times it was thrown back by something.
    pub bumps: i32,
    /// Columns per tick it was going into it.
    pub bump_impact: f64,
    /// Where the last bump struck: the edge of the body facing what it hit.
    pub bump_at: GridPoint,
    /// Level of the feet when it struck.
    pub bump_level: f64,
    /// The way it was thrown, as a unit vector.
    pub bump_away: GridPoint,
}

/// The part of a jump an actor is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JumpPhase {
    /// Not jumping.
    Ground,
    /// Just off the ground.
    Takeoff,
    /// On the way up.
    Rise,
    /// At the top.
    Apex,
    /// On the way down.
    Fall,
    /// Just landed.
    Landing,
}

/// How an actor is going over the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pace {
    /// Standing.
    Still,
    /// At walking speed or less.
    Walking,
    /// Faster than a walk.
    Running,
    /// Sliding on after letting go or turning back.
    Skidding,
}

/// An actor that walks, runs, jumps and bumps into things.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walker {
    /// Column coordinate of its feet.
    pub x: f64,
    /// Row coordinate of its feet.
    pub y: f64,
    /// Level of the ground under it.
    pub elevation: f64,
    /// Blocks its feet are over that ground.
    pub height: f64,
    /// Blocks per tick it is rising at, or `None` at rest on a surface.
    pub vertical_speed: Option<f64>,
    /// Columns per tick it is moving at.
    pub velocity: GridPoint,
    /// The way it wants to go, as a unit vector or shorter, set by whoever drives it.
    pub walk: GridPoint,
    /// Whether it wants to run.
    pub running: bool,
    /// Whether the jump key is held, which makes the jump longer.
    pub jump_held: bool,
    /// Ticks the last press still waits for a chance to jump.
    pub jump_buffer_ticks: i32,
    /// Ticks it can still jump after leaving an edge.
    pub coyote_ticks: i32,
    /// Jumps left before it lands.
    pub air_jumps: i32,
    /// The climb in progress.
    pub climb: Option<Climb>,
    /// The push of the last bump, in columns per tick: it moves the body on its own.
    pub knockback: GridPoint,
    /// Ticks left before something can throw it back again.
    pub bump_cooldown: i32,
    /// Where it was a tick ago.
    pub previous: WalkerPosition,
    /// The last ground it stood on, where a lost fall ends.
    pub last_safe: WalkerPosition,
    /// Where it last took off, and is put back when it ends up boxed in.
    pub launch: WalkerPosition,
    /// Ticks it has been boxed in.
    pub boxed_ticks: i32,
    /// What happened to it.
    pub feedback: Feedback,
}

impl WalkerPosition {
    /// A body at rest at `at`, on ground of the level `elevation`.
    pub fn resting(at: GridPoint, elevation: f64) -> Self {
        Self {
            x: at.x,
            y: at.y,
            elevation,
            ..Self::default()
        }
    }
}

impl WalkerConfig {
    /// An actor standing at `at`.
    pub fn spawn<M: Material>(&self, ground: &(impl Ground<M> + ?Sized), at: GridPoint) -> Walker {
        let position = WalkerPosition::resting(at, elevation_at(ground, at));
        Walker {
            x: at.x,
            y: at.y,
            elevation: position.elevation,
            height: 0.0,
            vertical_speed: None,
            velocity: STILL,
            walk: STILL,
            running: false,
            jump_held: false,
            jump_buffer_ticks: 0,
            coyote_ticks: 0,
            air_jumps: self.jump.air_jumps,
            climb: None,
            knockback: STILL,
            bump_cooldown: 0,
            previous: position,
            last_safe: position,
            launch: position,
            boxed_ticks: 0,
            feedback: Feedback::default(),
        }
    }

    /// Asks `walker` to jump, now or within the ticks a press waits.
    pub fn jump(&self, walker: &mut Walker) {
        walker.jump_buffer_ticks = self.jump.buffer_ticks;
        walker.jump_held = true;
    }

    /// How `walker` is going over the ground.
    pub fn pace(&self, walker: &Walker) -> Pace {
        let (velocity, walk) = (walker.velocity, walker.walk);
        if velocity == STILL {
            return Pace::Still;
        }
        if walk == STILL || velocity.x * walk.x + velocity.y * walk.y < 0.0 {
            return Pace::Skidding;
        }
        let speed = (velocity.x * velocity.x + velocity.y * velocity.y).sqrt();
        if speed > self.walk_step() + 1e-9 {
            return Pace::Running;
        }
        Pace::Walking
    }
}

impl Walker {
    /// Its feet on the ground.
    pub fn point(&self) -> GridPoint {
        GridPoint {
            x: self.x,
            y: self.y,
        }
    }

    /// Level of its feet.
    pub fn feet(&self) -> f64 {
        self.elevation + self.height
    }

    /// Whether it is off the ground.
    pub fn is_airborne(&self) -> bool {
        self.vertical_speed.is_some()
    }

    /// Whether the push of a bump is still moving it.
    pub fn is_knocked_back(&self) -> bool {
        self.knockback != STILL
    }

    /// Forgets the press that was waiting for a chance to jump.
    pub fn cancel_jump(&mut self) {
        self.jump_buffer_ticks = 0;
        self.coyote_ticks = 0;
        self.jump_held = false;
    }

    /// The part of a jump it is in.
    pub fn jump_phase(&self, config: &JumpConfig) -> JumpPhase {
        if self.climb.is_some() {
            return JumpPhase::Ground;
        }
        let Some(speed) = self.vertical_speed else {
            return if self.feedback.landing_ticks > 0 {
                JumpPhase::Landing
            } else {
                JumpPhase::Ground
            };
        };
        let leap = self.feedback.leap;
        if leap && speed > 0.0 && self.feedback.air_ticks <= config.takeoff_ticks {
            JumpPhase::Takeoff
        } else if leap && speed.abs() <= config.gravity() + super::body::LEVEL_SLACK {
            JumpPhase::Apex
        } else if speed > 0.0 {
            JumpPhase::Rise
        } else {
            JumpPhase::Fall
        }
    }

    /// How far into the climb of a ledge it is (0 to 1), `alpha` of the way to the next tick.
    pub fn ledge_progress(&self, alpha: f64) -> Option<f64> {
        let climb = self.climb.filter(|climb| !climb.stairs)?;
        let gone = f64::from(climb.tick) - 1.0 + share(alpha);
        Some((gone / f64::from(climb.ticks)).clamp(0.0, 1.0))
    }

    /// Where to draw it `alpha` of the way from the previous tick to this one.
    pub fn render_position(&self, alpha: f64) -> RenderPosition {
        let t = share(alpha);
        let (t2, t3) = (t * t, t * t * t);
        let hermite = |from: f64, to: f64, leaving: f64, arriving: f64| {
            (2.0 * t3 - 3.0 * t2 + 1.0) * from
                + (t3 - 2.0 * t2 + t) * leaving
                + (-2.0 * t3 + 3.0 * t2) * to
                + (t3 - t2) * arriving
        };
        let before = &self.previous;
        let leaving = before.vertical_speed.or(self.vertical_speed).unwrap_or(0.0);
        let arriving = self.vertical_speed.unwrap_or(0.0);
        RenderPosition {
            x: hermite(before.x, self.x, before.velocity.x, self.velocity.x),
            y: hermite(before.y, self.y, before.velocity.y, self.velocity.y),
            elevation: hermite(before.elevation, self.elevation, 0.0, 0.0),
            height: hermite(before.height, self.height, leaving, arriving),
        }
    }
}

/// `alpha` from `0` to `1`, and `1` when it is not a number.
fn share(alpha: f64) -> f64 {
    if alpha.is_finite() {
        alpha.clamp(0.0, 1.0)
    } else {
        1.0
    }
}

#[cfg(test)]
#[path = "walker.test.rs"]
mod tests;
