use crate::projection::GridPoint;

/// Where something is, seen from somewhere: what a compass points at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bearing {
    /// Radians from the top of the map, clockwise.
    pub angle: f64,
    /// Columns to it.
    pub distance: f64,
}

impl Bearing {
    /// From `from` to `to`, or `None` when they are the same point.
    pub fn between(from: GridPoint, to: GridPoint) -> Option<Self> {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        let distance = dx.hypot(dy);
        let (right, down) = map_offset(dx, dy);
        (distance > 0.0).then(|| Self {
            angle: right.atan2(-down),
            distance,
        })
    }

    /// Steps right and down the screen that go one column that way on the map.
    pub fn direction(&self) -> (f64, f64) {
        (self.angle.sin(), -self.angle.cos())
    }
}

/// Columns right and down the map, which is turned like the world, of something `dx` and `dy` columns away.
pub fn map_offset(dx: f64, dy: f64) -> (f64, f64) {
    let side = std::f64::consts::FRAC_1_SQRT_2;
    ((dx - dy) * side, -(dx + dy) * side)
}

#[cfg(test)]
#[path = "bearing.test.rs"]
mod tests;
