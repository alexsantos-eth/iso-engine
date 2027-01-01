use super::blast::Fragment;
use super::config::DebrisConfig;

/// What a piece finds under a column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    /// Blocks above sea level of the column's top.
    pub top: f64,
    /// Whether it is water, where pieces float.
    pub water: bool,
}

/// A piece that falls over terrain, in world coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// Columns along `x` and `y`, and blocks above sea level.
    pub at: [f64; 3],
    /// Columns per second along `x` and `y`, and blocks per second up.
    pub velocity: [f64; 3],
    /// Whether it has come to rest.
    pub resting: bool,
    /// Whether it rests on water.
    pub afloat: bool,
    /// Seconds it has been falling.
    pub age: f64,
}

/// The column the point `(x, y)` is over.
fn cell(x: f64, y: f64) -> (i32, i32) {
    (x.floor() as i32, y.floor() as i32)
}

impl Body {
    /// The body of `fragment`, thrown by what stood on the tile centred at `origin` and the block `base`.
    pub fn thrown(fragment: &Fragment, origin: [f64; 2], base: f64) -> Self {
        Self {
            at: [
                origin[0] + fragment.start[0],
                origin[1] + fragment.start[1],
                base + fragment.start[2],
            ],
            velocity: fragment.velocity,
            resting: false,
            afloat: false,
            age: 0.0,
        }
    }

    /// Falls for one `fall_step` of `config` over `ground`, which tells what each column holds.
    pub fn step(&mut self, config: &DebrisConfig, ground: &dyn Fn(i32, i32) -> Option<Floor>) {
        if self.resting {
            return;
        }
        self.age += config.fall_step;
        let (i, j) = cell(self.at[0], self.at[1]);
        let Some(here) = ground(i, j) else {
            self.settle(Floor {
                top: self.at[2],
                water: false,
            });
            return;
        };
        if self.at[2] < here.top {
            self.at[2] = here.top;
        }
        self.velocity[2] -= config.gravity * config.fall_step;
        for axis in 0..2 {
            let mut next = self.at;
            next[axis] += self.velocity[axis] * config.fall_step;
            let (i, j) = cell(next[0], next[1]);
            let wall = ground(i, j).is_none_or(|floor| floor.top > self.at[2]);
            if wall {
                self.velocity[axis] = -self.velocity[axis] * config.wall_bounce;
            } else {
                self.at[axis] = next[axis];
            }
        }
        let (i, j) = cell(self.at[0], self.at[1]);
        let below = ground(i, j).unwrap_or(here);
        let height = self.at[2] + self.velocity[2] * config.fall_step;
        if height > below.top || self.velocity[2] > 0.0 {
            self.at[2] = height.max(below.top);
        } else {
            self.at[2] = below.top;
            self.land(config, below);
        }
        if self.age >= config.fall_limit {
            self.settle(below);
        }
    }

    /// Hits the top of a column: water keeps the piece, anything else bounces it.
    fn land(&mut self, config: &DebrisConfig, floor: Floor) {
        if floor.water {
            self.velocity[0] *= config.water_drag;
            self.velocity[1] *= config.water_drag;
            self.settle(floor);
            return;
        }
        let rebound = -self.velocity[2] * config.bounce;
        self.velocity[0] *= config.slide;
        self.velocity[1] *= config.slide;
        if rebound < config.rest_speed {
            self.settle(floor);
        } else {
            self.velocity[2] = rebound;
        }
    }

    /// Leaves it lying on `floor`.
    fn settle(&mut self, floor: Floor) {
        self.velocity = [0.0; 3];
        self.resting = true;
        self.afloat = floor.water;
    }
}

impl DebrisConfig {
    /// Where `fragment` comes to rest over `ground`, thrown as in [`Body::thrown`].
    pub fn settle(
        &self,
        fragment: &Fragment,
        origin: [f64; 2],
        base: f64,
        ground: &dyn Fn(i32, i32) -> Option<Floor>,
    ) -> Body {
        let mut body = Body::thrown(fragment, origin, base);
        while !body.resting {
            body.step(self, ground);
        }
        body
    }
}

#[cfg(test)]
#[path = "fall.test.rs"]
mod tests;
