use super::creature::Creature;
use super::species::Species;
use crate::actors::{Ground, column_of, is_liquid, is_stairs};
use crate::projection::GridPoint;
use crate::terrain::Material;

/// Offset, in columns, under which a creature counts as back on its cell.
const HOME: f64 = 0.005;

impl<S: Species> Creature<S> {
    /// Throws it out of the body that presses on it, and carries on with the throw it is in.
    pub(super) fn get_pushed<M: Material>(&mut self, ground: &(impl Ground<M> + ?Sized)) {
        self.throw_out();
        let bump = self.wander.bump;
        let speed = self.knock.x.hypot(self.knock.y);
        if speed <= 0.0 {
            self.settle_back();
            return;
        }
        let (x, y) = (self.offset.x + self.knock.x, self.offset.y + self.knock.y);
        if x.hypot(self.offset.y) <= self.wander.drift && self.room_at(ground, x, self.offset.y) {
            self.offset.x = x;
        } else {
            self.knock.x = 0.0;
        }
        if self.offset.x.hypot(y) <= self.wander.drift && self.room_at(ground, self.offset.x, y) {
            self.offset.y = y;
        } else {
            self.knock.y = 0.0;
        }
        let left = speed * bump.decay;
        if left < bump.rest {
            self.knock = GridPoint::default();
        } else {
            self.knock.x *= bump.decay;
            self.knock.y *= bump.decay;
        }
    }

    /// Starts a throw away from the body that presses on it, unless one is already going.
    fn throw_out(&mut self) {
        let Some(presser) = self.shove else { return };
        let bump = self.wander.bump;
        if self.knock.x.hypot(self.knock.y) >= bump.rest {
            return;
        }
        let body = self.body();
        let (dx, dy) = (body.centre.x - presser.at.x, body.centre.y - presser.at.y);
        let reach = presser.radius + body.side / 2.0;
        let depth = (reach - dx.abs()).min(reach - dy.abs());
        let length = dx.hypot(dy);
        let (x, y) = if length > 1e-9 {
            (dx / length, dy / length)
        } else {
            (1.0, 0.0)
        };
        let speed = (depth * (1.0 - bump.decay) + bump.rest).clamp(bump.min_impact, bump.max_push);
        self.knock = GridPoint {
            x: x * speed,
            y: y * speed,
        };
    }

    /// Lets its offset from the cell shrink, once nothing throws it.
    fn settle_back(&mut self) {
        if self.offset.x.hypot(self.offset.y) < HOME {
            self.offset = GridPoint::default();
            return;
        }
        let settled = GridPoint {
            x: self.offset.x * self.wander.settle,
            y: self.offset.y * self.wander.settle,
        };
        let mut body = self.body();
        body.centre.x += settled.x - self.offset.x;
        body.centre.y += settled.y - self.offset.y;
        if self
            .presser
            .is_some_and(|presser| body.pressed_by(&presser))
        {
            return;
        }
        self.offset = settled;
    }

    /// Whether it may stand at `(x, y)` from where its step puts it: dry ground of its own level with nothing solid.
    fn room_at<M: Material>(&self, ground: &(impl Ground<M> + ?Sized), x: f64, y: f64) -> bool {
        let pose = self.pose();
        let at = GridPoint {
            x: pose.x - self.offset.x + x,
            y: pose.y - self.offset.y + y,
        };
        let cell = column_of(at);
        let Some(column) = ground.column_at(cell.x, cell.y) else {
            return false;
        };
        let rise = self.step.map_or(0, |step| step.rise);
        let level = column.elevation;
        if !column.walkable
            || is_liquid(&column)
            || is_stairs(&column)
            || (level != self.elevation && level != self.elevation + rise)
        {
            return false;
        }
        let half = self.body().side / 2.0;
        ground.obstacles_at(cell.x, cell.y).iter().all(|occupant| {
            let reach = half + occupant.blocked_side() / 2.0;
            let centre = occupant.centre_on(cell.x, cell.y);
            occupant.blocked_side() <= 0.0
                || (at.x - centre.x).abs() >= reach
                || (at.y - centre.y).abs() >= reach
        })
    }
}

#[cfg(test)]
#[path = "push.test.rs"]
mod tests;
