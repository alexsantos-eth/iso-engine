use super::config::WanderConfig;
use super::creature::{Creature, CreatureMove, CreatureStep, HEADINGS, pick, unit};
use super::species::Species;
use crate::actors::{Ground, is_liquid, is_stairs, stairs_up};
use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use crate::terrain::Material;

/// Share of `step` covered per tick by `creature`.
fn pace<S: Species>(creature: &Creature<S>, step: CreatureStep) -> f64 {
    let (dx, dy) = step.heading;
    let length = f64::from(dx).hypot(f64::from(dy)) * f64::from(step.span());
    match step.kind {
        CreatureMove::Climb => 1.0 / creature.species.steps().climb_ticks(),
        _ => creature.speed() / length,
    }
}

/// Whether a creature can stand on `cell`, at `level` if given: dry, no stairs and nothing solid on it.
pub fn can_settle_on<M: Material>(
    ground: &(impl Ground<M> + ?Sized),
    cell: WorldCoord,
    level: Option<i32>,
) -> bool {
    let Some(column) = ground.column_at(cell.x, cell.y) else {
        return false;
    };
    if !column.walkable || is_liquid(&column) || is_stairs(&column) {
        return false;
    }
    if level.is_some_and(|level| level != column.elevation) {
        return false;
    }
    ground
        .obstacles_at(cell.x, cell.y)
        .iter()
        .all(|occupant| occupant.blocked_side() <= 0.0)
}

/// Whether `cell` is within the leash of `creature`.
fn in_leash<S>(creature: &Creature<S>, cell: WorldCoord) -> bool {
    let leash = creature.wander.leash;
    (cell.x - creature.home.x).abs() <= leash && (cell.y - creature.home.y).abs() <= leash
}

/// The step `creature` would take towards `heading`, or `None` when that way is closed.
pub fn plan_step<S: Species, M: Material>(
    creature: &Creature<S>,
    heading: (i32, i32),
    ground: &(impl Ground<M> + ?Sized),
    taken: impl Fn(WorldCoord) -> bool,
) -> Option<CreatureStep> {
    let (dx, dy) = heading;
    let level = creature.elevation;
    let straight = dx == 0 || dy == 0;
    let to = WorldCoord {
        x: creature.cell.x + dx,
        y: creature.cell.y + dy,
    };
    let column = ground.column_at(to.x, to.y)?;
    if taken(to) {
        return None;
    }
    if is_stairs(&column) {
        if !straight || !creature.wander.climbs {
            return None;
        }
        let up = stairs_up(ground, to).map(|up| (up.x, up.y))?;
        let rise = if up == heading && column.elevation == level + 1 {
            1
        } else if up == (-dx, -dy) && column.elevation == level {
            -1
        } else {
            return None;
        };
        let beyond = WorldCoord {
            x: to.x + dx,
            y: to.y + dy,
        };
        let open = in_leash(creature, beyond)
            && !taken(beyond)
            && can_settle_on(ground, beyond, Some(level + rise));
        return open.then_some(CreatureStep {
            heading,
            kind: CreatureMove::Stairs,
            rise,
            hop: false,
        });
    }
    if !in_leash(creature, to) || !can_settle_on(ground, to, None) {
        return None;
    }
    let rise = column.elevation - level;
    let kind = match rise {
        0 => CreatureMove::Walk,
        1 if straight && creature.wander.climbs => CreatureMove::Climb,
        -1 if straight && creature.wander.drops => CreatureMove::Drop,
        _ => return None,
    };
    if !straight {
        let beside = WorldCoord {
            x: creature.cell.x + dx,
            y: creature.cell.y,
        };
        let ahead = WorldCoord {
            x: creature.cell.x,
            y: creature.cell.y + dy,
        };
        if !can_settle_on(ground, beside, Some(level)) || !can_settle_on(ground, ahead, Some(level))
        {
            return None;
        }
    }
    Some(CreatureStep {
        heading,
        kind,
        rise,
        hop: false,
    })
}

/// Moves `creature` on by one tick, without entering the cells that are `taken`.
pub fn step_creature<S: Species, M: Material>(
    creature: &mut Creature<S>,
    ground: &(impl Ground<M> + ?Sized),
    taken: impl Fn(WorldCoord) -> bool,
) {
    creature.previous = creature.pose();
    let Some(step) = creature.step else {
        if let Some(presser) = creature.shove {
            let away = (
                creature.position().x - presser.x,
                creature.position().y - presser.y,
            );
            if let Some(give) = away_step(creature, away, ground, &taken) {
                set_out(creature, give, 0.0, 0);
                return;
            }
        }
        if let Some(bolt) = creature
            .fright
            .and_then(|threat| flee_step(creature, threat, ground, &taken))
        {
            let cells = creature.wander.flee.map_or(1, |flee| flee.cells);
            set_out(creature, bolt, 0.0, cells - 1);
            return;
        }
        if creature.rest_ticks > 0 {
            creature.rest_ticks -= 1;
            return;
        }
        set_off(creature, ground, taken);
        return;
    };
    creature.progress += pace(creature, step);
    if creature.progress < 1.0 {
        return;
    }
    let over = (creature.progress - 1.0) / pace(creature, step);
    creature.cell = WorldCoord {
        x: creature.cell.x + step.heading.0 * step.span(),
        y: creature.cell.y + step.heading.1 * step.span(),
    };
    creature.elevation += step.rise;
    creature.footfalls = creature.footfalls.wrapping_add(1);
    creature.step = None;
    creature.progress = 0.0;
    let next = (creature.strides_left > 0)
        .then(|| {
            let away = creature
                .fright
                .and_then(|threat| flee_step(creature, threat, ground, &taken));
            away.or_else(|| plan_step(creature, step.heading, ground, &taken))
                .or_else(|| {
                    let back = (-step.heading.0, -step.heading.1);
                    creature
                        .wander
                        .turns_back
                        .then(|| plan_step(creature, back, ground, &taken))
                        .flatten()
                })
        })
        .flatten();
    if let Some(next) = next {
        let (progress, strides_left) = (over * pace(creature, next), creature.strides_left - 1);
        set_out(creature, next, progress, strides_left);
        return;
    }
    creature.strides_left = 0;
    creature.rest_ticks = pick(
        &mut creature.random,
        creature.wander.rest_ticks.0,
        creature.wander.rest_ticks.1,
    );
}

/// Puts `creature` on `step`, hopped or not, with `strides_left` more cells to go.
fn set_out<S>(creature: &mut Creature<S>, step: CreatureStep, progress: f64, strides_left: i32) {
    creature.step = Some(with_hop(creature, step));
    creature.progress = progress;
    creature.direction = facing_on(&creature.wander, step.heading, creature.direction);
    creature.strides_left = strides_left;
}

/// The step of `creature` that takes it furthest from `threat`.
fn flee_step<S: Species, M: Material>(
    creature: &Creature<S>,
    threat: WorldCoord,
    ground: &(impl Ground<M> + ?Sized),
    taken: &impl Fn(WorldCoord) -> bool,
) -> Option<CreatureStep> {
    let away = (
        f64::from(creature.cell.x - threat.x),
        f64::from(creature.cell.y - threat.y),
    );
    away_step(creature, away, ground, taken)
}

/// The step of `creature` whose heading points most along `away`, never one that points against it.
fn away_step<S: Species, M: Material>(
    creature: &Creature<S>,
    away: (f64, f64),
    ground: &(impl Ground<M> + ?Sized),
    taken: &impl Fn(WorldCoord) -> bool,
) -> Option<CreatureStep> {
    let score = |heading: &(i32, i32)| {
        let (dx, dy) = (f64::from(heading.0), f64::from(heading.1));
        (dx * away.0 + dy * away.1) / dx.hypot(dy)
    };
    let mut order = HEADINGS;
    order.sort_by(|a, b| score(b).total_cmp(&score(a)));
    order
        .into_iter()
        .take_while(|heading| score(heading) >= 0.0)
        .find_map(|heading| plan_step(creature, heading, ground, taken))
}

/// Starts a stroll towards the first open neighbour, tried round from one drawn at random.
fn set_off<S: Species, M: Material>(
    creature: &mut Creature<S>,
    ground: &(impl Ground<M> + ?Sized),
    taken: impl Fn(WorldCoord) -> bool,
) {
    let count = HEADINGS.len();
    let first = pick(&mut creature.random, 0, count as i32 - 1) as usize;
    let stroll = creature.wander.stroll_cells;
    let strides = pick(&mut creature.random, stroll.0, stroll.1);
    let open = (0..count)
        .map(|turn| HEADINGS[(first + turn) % count])
        .find_map(|heading| plan_step(creature, heading, ground, &taken));
    match open {
        Some(step) => {
            set_out(creature, step, 0.0, strides - 1);
        }
        None => creature.rest_ticks = creature.species.steps().blocked_rest_ticks,
    }
}

/// `step`, hopped when it crosses level ground, `creature` hops and its own stream says so.
fn with_hop<S>(creature: &mut Creature<S>, step: CreatureStep) -> CreatureStep {
    let Some(hop) = creature.wander.hop else {
        return step;
    };
    if step.kind != CreatureMove::Walk {
        return step;
    }
    CreatureStep {
        hop: creature.random.roll() < hop.chance,
        ..step
    }
}

/// The way a creature faces while it heads for `heading`, having faced `before`.
pub fn facing_on(wander: &WanderConfig, heading: (i32, i32), before: GridPoint) -> GridPoint {
    if !wander.sideways {
        return unit(heading);
    }
    let (dx, dy) = heading;
    let left = unit((-dy, dx));
    let right = unit((dy, -dx));
    let lean = |side: GridPoint| side.x * before.x + side.y * before.y;
    let (a, b) = (lean(left), lean(right));
    if (a - b).abs() > 1e-9 {
        return if a > b { left } else { right };
    }
    if left.x + left.y <= right.x + right.y {
        left
    } else {
        right
    }
}

#[cfg(test)]
#[path = "step.test.rs"]
pub(in crate::creatures) mod tests;
