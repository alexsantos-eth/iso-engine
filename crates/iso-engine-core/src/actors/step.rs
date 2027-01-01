use super::body::{BlockReason, LEVEL_SLACK, Stride};
use super::config::WalkerConfig;
use super::ground::{
    Ground, column_of, dry_at, elevation_at, is_liquid, is_stairs, liquid_at, stairs_up,
};
use super::moves::{Gait, Lift, Moves, NoMoves};
use super::walker::{Climb, STILL, Walker, WalkerPosition};
use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use crate::terrain::{Material, TerrainColumn};

/// How a tick in the air ended.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fall {
    /// Still in the air, or never left the ground.
    Going,
    /// On the ground.
    Landed,
    /// Against something overhead.
    Ceiling,
    /// Into a liquid with its top at this level.
    Liquid(f64),
    /// So far down that it was put back.
    Rescued,
}

/// Runs `ticks` ticks of `walker` with the engine's own values and no special moves.
pub fn step_walker<M: Material>(
    walker: &mut Walker,
    ground: &(impl Ground<M> + ?Sized),
    ticks: u32,
) {
    WalkerConfig::DEFAULT.step(walker, ground, &mut NoMoves, ticks);
}

/// `current` taken towards `desired` by `rate` at most.
fn approach(current: GridPoint, desired: GridPoint, rate: f64) -> GridPoint {
    let (dx, dy) = (desired.x - current.x, desired.y - current.y);
    let distance = dx.hypot(dy);
    if distance <= rate {
        return desired;
    }
    GridPoint {
        x: current.x + (dx / distance) * rate,
        y: current.y + (dy / distance) * rate,
    }
}

/// `from` moved by `by`: whole, along x only and along y only.
fn slides(from: GridPoint, by: GridPoint) -> [GridPoint; 3] {
    let (x, y) = (from.x + by.x, from.y + by.y);
    [
        GridPoint { x, y },
        GridPoint { x, y: from.y },
        GridPoint { x: from.x, y },
    ]
}

impl WalkerConfig {
    /// Runs `ticks` ticks of `walker` over `ground`, with the special `moves` of the game.
    pub fn step<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        moves: &mut impl Moves,
        ticks: u32,
    ) {
        for tick in 0..ticks {
            if walker.climb.is_some_and(|climb| climb.tick >= climb.ticks) {
                walker.climb = None;
            }
            let resting = walker.walk == STILL
                && walker.velocity == STILL
                && !walker.is_airborne()
                && walker.jump_buffer_ticks == 0
                && walker.climb.is_none()
                && !moves.carries()
                && !walker.is_knocked_back();
            if resting && tick > 0 {
                return;
            }
            self.tick(walker, ground, moves);
            moves.ticked(walker);
        }
    }

    /// One tick.
    fn tick<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        moves: &mut impl Moves,
    ) {
        walker.previous = WalkerPosition {
            x: walker.x,
            y: walker.y,
            elevation: walker.elevation,
            height: walker.height,
            velocity: walker.velocity,
            vertical_speed: walker.vertical_speed,
        };
        if walker.feedback.landing_ticks > 0 {
            walker.feedback.landing_ticks -= 1;
        }
        if let Some(climb) = walker.climb {
            return self.tick_climb(walker, ground, climb);
        }

        let here = walker.point();
        let grounded = !walker.is_airborne()
            && walker.height == 0.0
            && (self.body.support_at(ground, here).is_some() || dry_at(ground, here).is_some());
        if grounded {
            walker.coyote_ticks = self.jump.coyote_ticks;
        }
        let jumped = self.tick_jump(walker, moves, grounded);
        let lift = moves.lift(walker);

        if walker.bump_cooldown > 0 {
            walker.bump_cooldown -= 1;
        }
        self.eject(walker, ground);
        self.accelerate(walker, ground, moves.gait(walker));
        if walker.is_knocked_back() {
            walker.velocity = STILL;
        }
        let shove = self.stairs_shove(walker, ground);
        if let Some(velocity) = shove {
            walker.velocity = velocity;
        }
        self.advance(walker, ground, moves, shove.is_some());
        self.push(walker, ground, moves);
        if self.free_boxed(walker, ground, moves) {
            return;
        }

        let fall = self.tick_vertical(walker, ground, moves, lift);
        self.close_tick(walker, fall, jumped, grounded, moves, ground);
    }

    /// One tick of a climb.
    fn tick_climb<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        mut climb: Climb,
    ) {
        if walker.jump_buffer_ticks > 0 {
            self.reject_jump(walker, BlockReason::Climbing);
        }
        walker.jump_buffer_ticks = 0;
        walker.coyote_ticks = 0;
        walker.velocity = STILL;
        climb.tick += 1;
        let progress = f64::from(climb.tick) / f64::from(climb.ticks);
        let (rise, advance) = climb.shares(self, progress);
        let mut point = GridPoint {
            x: climb.from.x + (climb.to.x - climb.from.x) * advance,
            y: climb.from.y + (climb.to.y - climb.from.y) * advance,
        };
        let feet = climb.feet + climb.rise * rise;
        if climb.stairs {
            let axis = climb.direction;
            let off_centre =
                axis.x * (climb.from.y - climb.to.y) - axis.y * (climb.from.x - climb.to.x);
            let slide = off_centre * ((1.0 - self.stairs.align(progress)) - (1.0 - advance));
            point.x += -axis.y * slide;
            point.y += axis.x * slide;
            walker.elevation = feet;
            walker.height = self.stairs.hop_at(progress);
        } else {
            walker.elevation = elevation_at(ground, point);
            let height = feet - walker.elevation;
            walker.height = if height > LEVEL_SLACK { height } else { 0.0 };
        }
        walker.x = point.x;
        walker.y = point.y;
        walker.climb = Some(climb);
    }

    /// Takes the jump that is waiting, from the ground or in the air, and says whether it did.
    fn tick_jump(&self, walker: &mut Walker, moves: &impl Moves, grounded: bool) -> bool {
        if moves.carries() && walker.jump_buffer_ticks > 0 {
            walker.jump_buffer_ticks = 0;
            walker.coyote_ticks = 0;
        }
        let waiting = walker.jump_buffer_ticks > 0;
        if waiting && (grounded || walker.coyote_ticks > 0) {
            walker.launch = WalkerPosition::resting(walker.point(), walker.elevation);
            self.take_off(walker, false);
            return true;
        }
        if !walker.is_airborne() || !waiting {
            return false;
        }
        if !moves.jumps_in_air() {
            walker.jump_buffer_ticks = 0;
            return false;
        }
        if walker.air_jumps > 0 {
            self.take_off(walker, true);
            return true;
        }
        false
    }

    /// Sends `walker` up, spending one of its air jumps when `air`.
    fn take_off(&self, walker: &mut Walker, air: bool) {
        if air {
            walker.air_jumps -= 1;
        }
        walker.vertical_speed = Some(self.jump.take_off_speed());
        walker.jump_buffer_ticks = 0;
        walker.coyote_ticks = 0;
        let feedback = &mut walker.feedback;
        feedback.jumps += 1;
        feedback.air_ticks = 0;
        feedback.landing_ticks = 0;
        feedback.leap = true;
        feedback.air_jump = air;
    }

    /// Notes a jump that could not be taken.
    fn reject_jump(&self, walker: &mut Walker, reason: BlockReason) {
        walker.feedback.rejections += 1;
        walker.feedback.rejected = Some(reason);
    }

    /// Notes a landing and gives the air jumps back.
    fn land(&self, walker: &mut Walker) {
        walker.feedback.landings += 1;
        walker.feedback.landing_ticks = self.jump.landing_ticks;
        walker.feedback.leap = false;
        walker.air_jumps = self.jump.air_jumps;
    }

    /// Takes the velocity of `walker` towards where it wants to go.
    fn accelerate<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        special: Option<Gait>,
    ) {
        let airborne = walker.is_airborne() && special.is_none();
        let gait = special.unwrap_or(Gait {
            step: if walker.running {
                self.run_step()
            } else {
                self.walk_step()
            },
            accel: if airborne {
                self.air_accel
            } else {
                self.ground_accel
            },
            brake: if airborne {
                self.air_brake
            } else {
                self.ground_brake
            },
        });
        let desired = GridPoint {
            x: walker.walk.x * gait.step,
            y: walker.walk.y * gait.step,
        };
        let velocity = walker.velocity;
        let turning = velocity.x * desired.x + velocity.y * desired.y < 0.0;
        let slowing = !airborne && velocity.x.hypot(velocity.y) > gait.step + 1e-9;
        let rate = if desired == STILL {
            gait.brake
        } else if turning {
            gait.accel + gait.brake
        } else if slowing {
            gait.brake
        } else {
            gait.accel
        };
        let cell = column_of(walker.point());
        let grip = if airborne || special.is_some() {
            1.0
        } else {
            ground
                .column_at(cell.x, cell.y)
                .map_or(1.0, |column| ground.grip_on(&column))
        };
        walker.velocity = approach(velocity, desired, rate * grip);
    }

    /// The velocity that takes an idle body off a flight of stairs it hangs over, towards its foot.
    fn stairs_shove<M: Material>(
        &self,
        walker: &Walker,
        ground: &(impl Ground<M> + ?Sized),
    ) -> Option<GridPoint> {
        if walker.walk != STILL || walker.is_airborne() || walker.height != 0.0 {
            return None;
        }
        let here = walker.point();
        let support = self.body.support_at(ground, here)?;
        let coord = column_of(here);
        let up = stairs_up(ground, coord)?;
        let (up_x, up_y) = (f64::from(up.x), f64::from(up.y));
        let along = (here.x - f64::from(coord.x)) * up_x + (here.y - f64::from(coord.y)) * up_y;
        let progress = (along + 0.5).clamp(0.0, 1.0);
        let ramp = f64::from(support.elevation - 1) + self.stairs.rise(progress);
        (walker.feet() - ramp > self.body.step_height).then(|| GridPoint {
            x: -up_x * self.walk_step(),
            y: -up_y * self.walk_step(),
        })
    }

    /// Most blocks `moves` lets the body go up or down.
    fn reach(&self, moves: &impl Moves) -> f64 {
        moves
            .reach()
            .filter(|_| moves.carries())
            .unwrap_or(self.body.max_climb)
    }

    /// Whether a body on the ground may take `stride` from `from`.
    fn may_walk<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        from: GridPoint,
        stride: &Stride,
    ) -> bool {
        self.body
            .respects_stairs(ground, from, stride.to, stride.feet)
            && (self.body.fits(ground, stride) || self.body.leaves_edge(ground, stride))
    }

    /// Puts the body of `walker` at `next`, its feet still at the level `feet`.
    fn place<M: Material>(
        walker: &mut Walker,
        support: Option<TerrainColumn<M>>,
        next: GridPoint,
        feet: f64,
        carried: bool,
    ) {
        walker.x = next.x;
        walker.y = next.y;
        if let Some(support) = support {
            walker.elevation = f64::from(support.elevation);
        }
        let height = feet - walker.elevation;
        walker.height = if walker.is_airborne() || carried {
            height
        } else {
            height.max(0.0)
        };
    }

    /// Moves `walker` by its velocity: straight, along a wall, around a corner, or onto a climb.
    fn advance<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        moves: &impl Moves,
        shoved: bool,
    ) {
        let velocity = walker.velocity;
        if velocity == STILL {
            return;
        }
        let from = walker.point();
        let feet = walker.feet();
        let airborne = walker.is_airborne();
        let rising = walker.vertical_speed.filter(|speed| *speed > 0.0);
        let reach = self.reach(moves);
        let stride = |to: GridPoint| Stride {
            to,
            from: Some(from),
            elevation: walker.elevation,
            feet: rising.map_or(feet, |speed| feet + speed - self.jump.gravity() / 2.0),
            airborne,
            reach,
        };
        let fits = |to: GridPoint| {
            if airborne {
                self.body.fits(ground, &stride(to))
            } else {
                self.may_walk(ground, from, &stride(to))
            }
        };
        let options = slides(from, velocity);
        let next = options
            .into_iter()
            .find(|to| (to.x != from.x || to.y != from.y) && fits(*to))
            .or_else(|| {
                let nudge = self.corner_nudge;
                let sideways = if velocity.x.abs() >= velocity.y.abs() {
                    (0.0, nudge)
                } else {
                    (nudge, 0.0)
                };
                [1.0, -1.0].into_iter().find_map(|side| {
                    let aside = |at: GridPoint| GridPoint {
                        x: at.x + sideways.0 * side,
                        y: at.y + sideways.1 * side,
                    };
                    (fits(aside(from)) && fits(aside(options[0]))).then(|| aside(options[0]))
                })
            });
        let Some(next) = next else {
            let blocked = stride(options[0]);
            if !shoved {
                self.bump(walker, ground, &blocked, velocity);
            }
            walker.velocity = STILL;
            return;
        };
        walker.velocity = GridPoint {
            x: next.x - from.x,
            y: next.y - from.y,
        };
        let support = self.body.support_at(ground, next);
        if !airborne {
            let climb = if shoved {
                None
            } else {
                self.stairs_down(ground, from, next, feet)
            }
            .or_else(|| self.climb_onto(ground, support.as_ref()?, from, next, feet, reach));
            if climb.is_some() {
                walker.climb = climb;
                walker.velocity = STILL;
                return;
            }
        }
        Self::place(walker, support, next, feet, moves.carries());
    }

    /// The climb that takes a body up onto `top`, when it stands higher than a step.
    fn climb_onto<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        top: &TerrainColumn<M>,
        from: GridPoint,
        next: GridPoint,
        feet: f64,
        reach: f64,
    ) -> Option<Climb> {
        let elevation = f64::from(top.elevation);
        let rise = elevation - feet;
        if rise <= self.body.step_height {
            return None;
        }
        let stairs = is_stairs(top);
        let column = column_of(next);
        let (dx, dy) = (next.x - from.x, next.y - from.y);
        let length = dx.hypot(dy);
        let heading = if length > 0.0 {
            GridPoint {
                x: dx / length,
                y: dy / length,
            }
        } else {
            STILL
        };
        let direction = stairs_up(ground, column).map_or(heading, |up| GridPoint {
            x: f64::from(up.x),
            y: f64::from(up.y),
        });
        let (start, past, ticks) = if stairs {
            let middle = GridPoint {
                x: f64::from(column.x),
                y: f64::from(column.y),
            };
            (middle, self.stairs.reach - 0.5, self.stairs.ticks)
        } else {
            (next, self.ledge.reach, self.ledge.ticks)
        };
        let further = GridPoint {
            x: start.x + direction.x * past,
            y: start.y + direction.y * past,
        };
        let fits = column_of(further) == column
            && self.body.fits(
                ground,
                &Stride {
                    to: further,
                    from: None,
                    elevation,
                    feet: elevation,
                    airborne: false,
                    reach,
                },
            );
        let to = if fits {
            further
        } else if stairs {
            self.body
                .farthest_clear(ground, next, further, elevation, reach)
        } else {
            next
        };
        Some(Climb {
            from,
            to,
            direction,
            feet,
            rise,
            ticks: (f64::from(ticks) * rise).round() as i32,
            tick: 0,
            stairs,
        })
    }

    /// The walk down a flight of stairs that starts when a body on its top heads for its foot.
    fn stairs_down<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        from: GridPoint,
        next: GridPoint,
        feet: f64,
    ) -> Option<Climb> {
        self.body.support_at(ground, from)?;
        let coord = column_of(from);
        let up = stairs_up(ground, coord)?;
        let down = GridPoint {
            x: -f64::from(up.x),
            y: -f64::from(up.y),
        };
        if (next.x - from.x) * down.x + (next.y - from.y) * down.y <= 0.0 {
            return None;
        }
        let crossed =
            (next.x - f64::from(coord.x)) * down.x + (next.y - f64::from(coord.y)) * down.y + 0.5;
        if crossed < self.stairs.descent_share {
            return None;
        }
        let foot = WorldCoord {
            x: coord.x - up.x,
            y: coord.y - up.y,
        };
        let below = ground.column_at(foot.x, foot.y)?;
        if !below.walkable || is_liquid(&below) {
            return None;
        }
        let landing = f64::from(below.elevation);
        let rise = landing - feet;
        if !(-self.body.max_climb..=-self.body.step_height).contains(&rise) {
            return None;
        }
        let to = GridPoint {
            x: f64::from(foot.x),
            y: f64::from(foot.y),
        };
        let stride = Stride {
            to,
            from: None,
            elevation: landing,
            feet: landing,
            airborne: false,
            reach: self.body.max_climb,
        };
        self.body.fits(ground, &stride).then(|| Climb {
            from: if column_of(next) == coord { next } else { from },
            to,
            direction: down,
            feet,
            rise,
            ticks: (f64::from(self.stairs.ticks) * rise.abs()).round() as i32,
            tick: 0,
            stairs: true,
        })
    }

    /// Moves `walker` by the push of its last bump, which then weakens.
    fn push<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        moves: &impl Moves,
    ) {
        if !walker.is_knocked_back() {
            return;
        }
        let push = walker.knockback;
        walker.knockback = self.decayed(push);
        if walker.climb.is_some() {
            walker.knockback = STILL;
            return;
        }
        let from = walker.point();
        let feet = walker.feet();
        let airborne = walker.is_airborne();
        let fits = |to: GridPoint| {
            let stride = Stride {
                to,
                from: Some(from),
                elevation: walker.elevation,
                feet,
                airborne,
                reach: self.reach(moves),
            };
            if airborne {
                return self.body.fits(ground, &stride);
            }
            self.body
                .support_at(ground, to)
                .is_none_or(|top| f64::from(top.elevation) - feet <= self.body.step_height)
                && self.may_walk(ground, from, &stride)
        };
        let next = slides(from, push)
            .into_iter()
            .find(|to| (to.x != from.x || to.y != from.y) && fits(*to));
        match next {
            Some(next) => {
                let support = self.body.support_at(ground, next);
                Self::place(walker, support, next, feet, moves.carries());
            }
            None => walker.knockback = STILL,
        }
    }

    /// Whether the body of `walker` has no way out of its column on foot.
    fn is_boxed_in<M: Material>(
        &self,
        walker: &Walker,
        ground: &(impl Ground<M> + ?Sized),
    ) -> bool {
        let here = column_of(walker.point());
        (-1..=1)
            .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
            .filter(|offset| *offset != (0, 0))
            .all(|(dx, dy)| {
                let (x, y) = (here.x + dx, here.y + dy);
                ground.column_at(x, y).is_some_and(|column| {
                    !(is_liquid(&column) && self.body.wades)
                        && (f64::from(column.elevation) >= walker.elevation || is_liquid(&column))
                        && !self.body.can_stand_on(ground, x, y, walker.elevation)
                })
            })
    }

    /// Puts a body that stays boxed in while it tries to walk back where it last jumped.
    fn free_boxed<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        moves: &impl Moves,
    ) -> bool {
        if walker.is_airborne() || walker.climb.is_some() || moves.carries() || walker.walk == STILL
        {
            return false;
        }
        if !self.is_boxed_in(walker, ground) {
            walker.boxed_ticks = 0;
            return false;
        }
        walker.boxed_ticks += 1;
        if walker.boxed_ticks < self.rescue.boxed_ticks {
            return false;
        }
        self.put_back(walker, walker.launch);
        walker.knockback = STILL;
        walker.boxed_ticks = 0;
        true
    }

    /// Leaves `walker` at rest at `at`.
    fn put_back(&self, walker: &mut Walker, at: WalkerPosition) {
        walker.x = at.x;
        walker.y = at.y;
        walker.elevation = at.elevation;
        walker.height = 0.0;
        walker.vertical_speed = None;
        walker.velocity = STILL;
        walker.cancel_jump();
    }

    /// The part of a tick that goes up and down: floating, rising and falling.
    fn tick_vertical<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        moves: &mut impl Moves,
        lift: Option<Lift>,
    ) -> Fall {
        if walker.climb.is_some() {
            moves.let_go();
            return Fall::Going;
        }
        let liquid = liquid_at(ground, walker.point()).filter(|_| moves.floats());
        if moves.carries()
            && let Some(level) = liquid
            && walker.feet() <= level + LEVEL_SLACK
        {
            moves.float(walker, level);
            return Fall::Going;
        }
        moves.let_go();
        let fall = self.tick_air(walker, ground, lift, liquid);
        if let Fall::Liquid(level) = fall {
            moves.float(walker, level);
        }
        fall
    }

    /// One tick of gravity, or of `lift` against it.
    fn tick_air<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        lift: Option<Lift>,
        liquid: Option<f64>,
    ) -> Fall {
        let here = walker.point();
        let stable = self.body.support_at(ground, here);
        let top = stable
            .or_else(|| dry_at(ground, here))
            .map(|column| f64::from(column.elevation));
        let feet = walker.feet();
        let current = match walker.vertical_speed {
            Some(speed) => speed,
            None if walker.height > 0.0 || top.is_none() => 0.0,
            None => return Fall::Going,
        };
        let speed = if current > 0.0 && !walker.jump_held {
            current.min(self.jump.cut_speed())
        } else {
            current
        };
        let (next_speed, next_feet) = match lift {
            Some(lift) => {
                let room = walker.last_safe.elevation + lift.max_height - feet;
                let next = lift
                    .speed
                    .min(speed + lift.thrust)
                    .min(room.max(-lift.speed));
                (next, feet + next)
            }
            None => {
                let next = (speed - self.jump.gravity()).max(-self.jump.max_fall_speed);
                (next, feet + (speed + next) / 2.0)
            }
        };
        let upwards = if lift.is_some() { next_speed } else { speed };
        if upwards > 0.0 {
            let (head, next_head) = (feet + self.body.height, next_feet + self.body.height);
            if let Some(ceiling) = self.body.ceiling(ground, here, head, next_head) {
                walker.height = ceiling - self.body.height - walker.elevation;
                walker.vertical_speed = Some(0.0);
                return Fall::Ceiling;
            }
        }
        if let Some(level) = liquid
            && next_speed <= 0.0
            && next_feet < level
        {
            walker.height = level - walker.elevation;
            walker.vertical_speed = Some(next_speed);
            return Fall::Liquid(level);
        }
        if let Some(top) = top
            && speed <= 0.0
            && feet >= top - LEVEL_SLACK
            && next_feet <= top + LEVEL_SLACK
        {
            walker.height = 0.0;
            walker.vertical_speed = None;
            walker.elevation = top;
            walker.feedback.impact = (-(speed + next_speed) / 2.0).max(0.0);
            if stable.is_some() {
                walker.last_safe = WalkerPosition::resting(here, top);
            }
            return Fall::Landed;
        }
        walker.height = next_feet - walker.elevation;
        walker.vertical_speed = Some(next_speed);
        if liquid.is_none() && next_feet < walker.last_safe.elevation - self.rescue.drop {
            self.put_back(walker, walker.last_safe);
            return Fall::Rescued;
        }
        Fall::Going
    }

    /// Leaves the jump and the last safe ground ready for the next tick, after `fall`.
    fn close_tick<M: Material>(
        &self,
        walker: &mut Walker,
        fall: Fall,
        jumped: bool,
        grounded: bool,
        moves: &impl Moves,
        ground: &(impl Ground<M> + ?Sized),
    ) {
        if walker.climb.is_some() {
            walker.jump_buffer_ticks = 0;
            walker.coyote_ticks = 0;
        } else if fall == Fall::Landed && walker.jump_buffer_ticks > 0 {
            self.land(walker);
            self.take_off(walker, false);
        } else if fall != Fall::Rescued {
            if fall == Fall::Landed {
                self.land(walker);
            } else if fall == Fall::Ceiling && jumped {
                walker.feedback.jumps -= 1;
                walker.feedback.leap = false;
                self.reject_jump(walker, BlockReason::Ceiling);
            }
            if walker.jump_buffer_ticks > 0 {
                walker.jump_buffer_ticks -= 1;
                if walker.jump_buffer_ticks == 0 {
                    self.reject_jump(walker, BlockReason::Airborne);
                }
            }
            if !walker.is_airborne() && self.body.support_at(ground, walker.point()).is_some() {
                walker.coyote_ticks = self.jump.coyote_ticks;
            } else if !grounded && walker.coyote_ticks > 0 {
                walker.coyote_ticks -= 1;
            }
        }
        if walker.is_airborne() {
            walker.feedback.air_ticks += 1;
            return;
        }
        if moves.carries() || self.body.support_at(ground, walker.point()).is_some() {
            walker.last_safe = WalkerPosition::resting(walker.point(), walker.elevation);
        }
        walker.feedback.air_ticks = 0;
        walker.air_jumps = self.jump.air_jumps;
    }
}

#[cfg(test)]
#[path = "step.test.rs"]
mod tests;
