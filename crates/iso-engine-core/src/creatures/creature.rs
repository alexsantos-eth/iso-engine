use super::body::Presser;
use super::config::WanderConfig;
use super::species::{Look, Species};
use crate::actors::RenderPosition;
use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use crate::random::RandomStream;

/// The eight neighbours a stroll can head for, in the order they are tried.
pub(super) const HEADINGS: [(i32, i32); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];

/// What a creature is doing, to choose its pose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatureMotion {
    /// Standing.
    Idle,
    /// Walking over level ground, stairs or up to an edge.
    Walking,
    /// Pulling itself onto a block one higher.
    Climbing,
    /// On its way down from a block one higher.
    Falling,
    /// In the air on a hop over level ground.
    Hopping,
}

/// How a step gets from one cell to the next.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CreatureMove {
    /// Across level ground.
    Walk,
    /// Over a flight of stairs to the cell beyond it, one level up or down.
    Stairs,
    /// Onto a block one higher.
    Climb,
    /// Off a block onto ground one lower.
    Drop,
}

/// A step in progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CreatureStep {
    /// The neighbour it heads for, as a step of the grid.
    pub heading: (i32, i32),
    /// How it gets there.
    pub kind: CreatureMove,
    /// Levels gained at the end: `1`, `0` or `-1`.
    pub rise: i32,
    /// Whether it is hopped.
    pub hop: bool,
}

impl CreatureStep {
    /// Cells it covers: two over a flight of stairs, one otherwise.
    pub fn span(&self) -> i32 {
        if self.kind == CreatureMove::Stairs {
            2
        } else {
            1
        }
    }
}

/// One creature of the species `S`.
#[derive(Clone, Copy, Debug)]
pub struct Creature<S> {
    /// Who it is, from its home: the seed of everything it decides.
    pub id: u64,
    /// What it is.
    pub species: S,
    /// How it wanders, from its species when it is born.
    pub wander: WanderConfig,
    /// The cell it was born on, which its leash is tied to.
    pub home: WorldCoord,
    /// The cell it stands on, or is leaving.
    pub cell: WorldCoord,
    /// Level of the ground of that cell.
    pub elevation: i32,
    /// The step in progress, or `None` while it stands.
    pub step: Option<CreatureStep>,
    /// Share of that step done, from `0` to `1`.
    pub progress: f64,
    /// The way it faces, as a unit vector over the ground.
    pub direction: GridPoint,
    /// Ticks of rest left.
    pub rest_ticks: i32,
    /// Cells of the stroll left after the step in progress.
    pub strides_left: i32,
    /// Where it was a tick ago.
    pub previous: RenderPosition,
    /// Steps it has ended, wrapping: each new one is a footfall to be heard.
    pub footfalls: u32,
    /// The threat it flees from, while it is near.
    pub fright: Option<WorldCoord>,
    /// The body that presses on it, while one does.
    pub shove: Option<Presser>,
    /// The body that may press on it, wherever it is.
    pub presser: Option<Presser>,
    /// How far it has been thrown from where its step puts it, in columns.
    pub offset: GridPoint,
    /// Columns per tick it is still being thrown at.
    pub knock: GridPoint,
    pub(super) random: RandomStream,
}

impl<S: Species> Creature<S> {
    /// A creature born on `home`, at `elevation`, which rests first.
    pub fn new(species: S, id: u64, home: WorldCoord, elevation: i32) -> Self {
        let wander = species.wander();
        let mut random = RandomStream::new(id);
        let facing = HEADINGS[pick(&mut random, 0, HEADINGS.len() as i32 - 1) as usize];
        let rest_ticks = pick(&mut random, 0, wander.rest_ticks.1);
        let mut creature = Self {
            id,
            species,
            wander,
            home,
            cell: home,
            elevation,
            step: None,
            progress: 0.0,
            direction: unit(facing),
            rest_ticks,
            strides_left: 0,
            previous: RenderPosition::default(),
            footfalls: 0,
            fright: None,
            shove: None,
            presser: None,
            offset: GridPoint::default(),
            knock: GridPoint::default(),
            random,
        };
        creature.previous = creature.pose();
        creature
    }

    /// The same creature, wandering as `wander` says instead of as its species does.
    pub fn with_wander(mut self, wander: WanderConfig) -> Self {
        self.wander = wander;
        self
    }

    /// Its tint and size.
    pub fn look(&self) -> Look {
        self.species.looks().look_of(self.id)
    }

    /// Whether `threat` is near enough to scare it.
    pub fn fears(&self, threat: WorldCoord) -> bool {
        self.wander.flee.is_some_and(|flee| {
            (threat.x - self.cell.x).abs() <= flee.radius
                && (threat.y - self.cell.y).abs() <= flee.radius
        })
    }

    /// Where its feet are now. The centre of a cell is its pair of whole numbers.
    pub fn pose(&self) -> RenderPosition {
        let from = centre(self.cell);
        let level = f64::from(self.elevation);
        let Some(step) = self.step else {
            return RenderPosition {
                x: from.x + self.offset.x,
                y: from.y + self.offset.y,
                elevation: level,
                height: 0.0,
            };
        };
        let (dx, dy) = (f64::from(step.heading.0), f64::from(step.heading.1));
        let rise = f64::from(step.rise);
        let steps = self.species.steps();
        let (advance, elevation, height) = match step.kind {
            CreatureMove::Walk => (self.progress, level, self.hop_height()),
            CreatureMove::Stairs => {
                let flight = ((self.progress - 0.25) / 0.5).clamp(0.0, 1.0);
                let on_flight = flight > 0.0 && flight < 1.0;
                (
                    self.progress * 2.0,
                    level + rise * steps.stairs.rise(flight),
                    if on_flight {
                        steps.stairs.hop_at(flight)
                    } else {
                        0.0
                    },
                )
            }
            CreatureMove::Climb => {
                let climb = steps.climb_at(self.progress);
                (climb.advance, level + climb.rise, 0.0)
            }
            CreatureMove::Drop if self.progress < steps.drop_edge => (self.progress, level, 0.0),
            CreatureMove::Drop => {
                let ticks = (self.progress - steps.drop_edge) / self.wander.step();
                (self.progress, level - 1.0, 1.0 - steps.fall_at(ticks))
            }
        };
        RenderPosition {
            x: from.x + dx * advance + self.offset.x,
            y: from.y + dy * advance + self.offset.y,
            elevation,
            height,
        }
    }

    /// Where it is on the ground now.
    pub fn position(&self) -> GridPoint {
        let pose = self.pose();
        GridPoint {
            x: pose.x,
            y: pose.y,
        }
    }

    /// Where it is drawn `alpha` of the way from the tick before to this one.
    pub fn render_pose(&self, alpha: f64) -> RenderPosition {
        let t = if alpha.is_finite() {
            alpha.clamp(0.0, 1.0)
        } else {
            1.0
        };
        let (before, now) = (self.previous, self.pose());
        let mix = |from: f64, to: f64| from + (to - from) * t;
        let feet = mix(before.elevation + before.height, now.elevation + now.height);
        let elevation = if before.elevation == now.elevation {
            now.elevation
        } else if (before.elevation - now.elevation).abs() >= 1.0 {
            now.elevation.min(feet)
        } else {
            mix(before.elevation, now.elevation)
        };
        RenderPosition {
            x: mix(before.x, now.x),
            y: mix(before.y, now.y),
            elevation,
            height: feet - elevation,
        }
    }

    /// The cell it is on its way to, when a step is in flight.
    pub fn target(&self) -> Option<WorldCoord> {
        self.step.map(|step| WorldCoord {
            x: self.cell.x + step.heading.0 * step.span(),
            y: self.cell.y + step.heading.1 * step.span(),
        })
    }

    /// Whether it holds `cell`: it stands there, is on its way in, or is crossing it.
    pub fn claims(&self, cell: WorldCoord) -> bool {
        self.cell == cell
            || self.target() == Some(cell)
            || self.step.is_some_and(|step| {
                step.span() == 2
                    && cell
                        == WorldCoord {
                            x: self.cell.x + step.heading.0,
                            y: self.cell.y + step.heading.1,
                        }
            })
    }

    /// Columns it covers in a tick now: fleeing, or at its own pace.
    pub fn speed(&self) -> f64 {
        match (self.fright, self.wander.flee) {
            (Some(_), Some(flee)) => flee.step(),
            _ => self.wander.step(),
        }
    }

    /// How far into the pull over a ledge it is, or `None` when it is not on a wall.
    pub fn climbing(&self) -> Option<f64> {
        self.step.filter(|step| step.kind == CreatureMove::Climb)?;
        self.species.steps().climb_at(self.progress).pull
    }

    /// How far into the hop it is in the air on (`0` takes off, `1` lands), or `None` when it is not hopping.
    pub fn hopping(&self) -> Option<f64> {
        let hop = self.wander.hop?;
        self.step
            .filter(|step| step.hop && step.kind == CreatureMove::Walk)
            .map(|_| {
                let scaled = self.progress.clamp(0.0, 1.0) * f64::from(hop.per_step.max(1));
                scaled - scaled.floor()
            })
    }

    /// How high a hop has its feet this tick: a parabola up to the height of its hops.
    fn hop_height(&self) -> f64 {
        match (self.hopping(), self.wander.hop) {
            (Some(at), Some(hop)) => hop.height * 4.0 * at * (1.0 - at),
            _ => 0.0,
        }
    }

    /// What it is doing this tick.
    pub fn motion(&self) -> CreatureMotion {
        match self.step {
            None => CreatureMotion::Idle,
            Some(_) if self.hopping().is_some() => CreatureMotion::Hopping,
            Some(_) if self.climbing().is_some() => CreatureMotion::Climbing,
            Some(step) if step.kind == CreatureMove::Drop && self.pose().height > 0.0 => {
                CreatureMotion::Falling
            }
            Some(_) => CreatureMotion::Walking,
        }
    }
}

fn centre(cell: WorldCoord) -> GridPoint {
    GridPoint {
        x: f64::from(cell.x),
        y: f64::from(cell.y),
    }
}

pub(super) fn unit((dx, dy): (i32, i32)) -> GridPoint {
    let length = f64::from(dx).hypot(f64::from(dy));
    GridPoint {
        x: f64::from(dx) / length,
        y: f64::from(dy) / length,
    }
}

/// A whole number from `low` to `high`, both included, off `random`.
pub(super) fn pick(random: &mut RandomStream, low: i32, high: i32) -> i32 {
    let span = f64::from(high - low + 1);
    low + ((random.roll() * span) as i32).min(high - low)
}

#[cfg(test)]
#[path = "creature.test.rs"]
mod tests;
