use super::body::{Stride, each};
use super::config::{BodyConfig, WalkerConfig};
use super::ground::{Ground, Obstacle};
use super::walker::{STILL, Walker};
use crate::projection::GridPoint;
use crate::terrain::{Material, TerrainColumn};

/// Shortest vector that still points somewhere.
const SHORTEST: f64 = 1e-9;

/// `(x, y)` as a unit vector, or `None` when it points nowhere.
fn unit(x: f64, y: f64) -> Option<GridPoint> {
    let length = x.hypot(y);
    (length > SHORTEST).then(|| GridPoint {
        x: x / length,
        y: y / length,
    })
}

/// Calls `found` for each obstacle that stops `stride`, with the cell it is on.
fn each_stopping<M: Material>(
    body: &BodyConfig,
    ground: &(impl Ground<M> + ?Sized),
    stride: &Stride,
    mut found: impl FnMut(&Obstacle, (i32, i32)),
) {
    for (x, y) in each(body.cells(stride.to)) {
        let column: Option<TerrainColumn<M>> = ground.column_at(x, y);
        for obstacle in ground.obstacles_at(x, y) {
            if body.stops(&obstacle, (x, y), column.as_ref(), stride) {
                found(&obstacle, (x, y));
            }
        }
    }
}

/// The way out of what stops a body going from `from` on `stride`: away from the centres of it all.
fn way_back<M: Material>(
    body: &BodyConfig,
    ground: &(impl Ground<M> + ?Sized),
    from: GridPoint,
    stride: &Stride,
) -> Option<GridPoint> {
    let mut away = STILL;
    each_stopping(body, ground, stride, |obstacle, (x, y)| {
        let centre = obstacle.centre_on(x, y);
        let out = unit(from.x - centre.x, from.y - centre.y).unwrap_or_else(|| {
            let (dx, dy) = (from.x - stride.to.x, from.y - stride.to.y);
            let length = dx.hypot(dy).max(SHORTEST);
            GridPoint {
                x: dx / length,
                y: dy / length,
            }
        });
        away.x += out.x;
        away.y += out.y;
    });
    unit(away.x, away.y)
}

/// The way out of what the body at `point` is inside of, and how deep in it is.
fn way_out<M: Material>(
    body: &BodyConfig,
    ground: &(impl Ground<M> + ?Sized),
    point: GridPoint,
    feet: f64,
) -> Option<(GridPoint, f64)> {
    let stride = Stride {
        to: point,
        from: None,
        elevation: 0.0,
        feet,
        airborne: true,
        reach: 0.0,
    };
    let mut away = STILL;
    let mut depth: Option<f64> = None;
    each_stopping(body, ground, &stride, |obstacle, (x, y)| {
        let centre = obstacle.centre_on(x, y);
        let (dx, dy) = (point.x - centre.x, point.y - centre.y);
        let reach = body.radius + obstacle.blocked_side() / 2.0;
        let exit = (reach - dx.abs()).min(reach - dy.abs());
        depth = Some(depth.map_or(exit, |depth| depth.min(exit)));
        let out = unit(dx, dy).unwrap_or(GridPoint { x: 1.0, y: 0.0 });
        away.x += out.x;
        away.y += out.y;
    });
    Some((unit(away.x, away.y)?, depth?))
}

impl WalkerConfig {
    /// Throws `walker` along `away` at `speed`, after an impact at `impact`.
    fn throw(&self, walker: &mut Walker, away: GridPoint, speed: f64, impact: f64) {
        walker.knockback = GridPoint {
            x: away.x * speed,
            y: away.y * speed,
        };
        walker.bump_cooldown = self.bump.cooldown_ticks;
        let feedback = &mut walker.feedback;
        feedback.bumps += 1;
        feedback.bump_impact = impact;
        feedback.bump_away = away;
        feedback.bump_at = GridPoint {
            x: walker.x - away.x * self.body.radius,
            y: walker.y - away.y * self.body.radius,
        };
        feedback.bump_level = walker.elevation + walker.height;
    }

    /// Throws `walker` back off what stopped `stride`, which it was taking at `velocity`.
    pub(super) fn bump<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
        stride: &Stride,
        velocity: GridPoint,
    ) {
        let Some(away) = way_back(&self.body, ground, walker.point(), stride) else {
            return;
        };
        let impact = -(velocity.x * away.x + velocity.y * away.y);
        let bump = &self.bump;
        if walker.bump_cooldown > 0 || impact < bump.min_impact || bump.restitution <= 0.0 {
            return;
        }
        self.throw(walker, away, impact * bump.restitution, impact);
    }

    /// Throws `walker` out of something it is inside of, hard enough for the push to take it clear.
    pub(super) fn eject<M: Material>(
        &self,
        walker: &mut Walker,
        ground: &(impl Ground<M> + ?Sized),
    ) {
        if walker.is_knocked_back() {
            return;
        }
        let Some((away, depth)) = way_out(&self.body, ground, walker.point(), walker.feet()) else {
            return;
        };
        let bump = &self.bump;
        let speed = (depth * (1.0 - bump.decay) + bump.rest).clamp(bump.min_impact, bump.max_push);
        self.throw(walker, away, speed, speed);
    }

    /// What is left of the push of `walker` after a tick.
    pub(super) fn decayed(&self, push: GridPoint) -> GridPoint {
        let bump = &self.bump;
        if push.x.hypot(push.y) * bump.decay < bump.rest {
            return STILL;
        }
        GridPoint {
            x: push.x * bump.decay,
            y: push.y * bump.decay,
        }
    }
}

#[cfg(test)]
#[path = "bump.test.rs"]
mod tests;
