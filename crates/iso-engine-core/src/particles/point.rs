use crate::projection::{GridPoint, ProjectionConfig, project_block};

/// A point in the air: where it is over the ground, in columns, and its height in blocks over elevation zero.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirPoint {
    /// Column along x, with its fraction.
    pub x: f64,
    /// Column along y, with its fraction.
    pub y: f64,
    /// Blocks over elevation zero.
    pub height: f64,
}

impl AirPoint {
    /// Where it is on the screen, in pixels from the left and from the top.
    pub fn on_screen(self, projection: ProjectionConfig) -> (f64, f64) {
        let ground = GridPoint {
            x: self.x,
            y: self.y,
        };
        let at = project_block(ground, self.height, projection);
        (at.screen_x, at.screen_y)
    }

    /// The same point moved by columns along x and y, and by blocks up.
    pub fn moved(self, x: f64, y: f64, up: f64) -> Self {
        Self {
            x: self.x + x,
            y: self.y + y,
            height: self.height + up,
        }
    }
}

#[cfg(test)]
#[path = "point.test.rs"]
mod tests;
