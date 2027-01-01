use crate::det_math::atan2;
use crate::projection::GridPoint;

/// The sixteen points of the compass a character is often drawn in, counter-clockwise on screen from the right.
pub const FACINGS: [&str; 16] = [
    "east",
    "east-north-east",
    "north-east",
    "north-north-east",
    "north",
    "north-north-west",
    "north-west",
    "west-north-west",
    "west",
    "west-south-west",
    "south-west",
    "south-south-west",
    "south",
    "south-south-east",
    "south-east",
    "east-south-east",
];

/// The ways the player is asking to go, as seen on screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenDirections {
    /// Away from the viewer.
    pub up: bool,
    /// Towards the viewer.
    pub down: bool,
    /// To the left of the screen.
    pub left: bool,
    /// To the right of the screen.
    pub right: bool,
}

impl ScreenDirections {
    /// The same way on the ground, as a unit vector, or zero when they cancel out.
    pub fn on_ground(self) -> GridPoint {
        let axis = |ahead: bool, back: bool| f64::from(i32::from(ahead) - i32::from(back));
        let across = axis(self.right, self.left);
        let up = axis(self.up, self.down);
        let x = across + up;
        let y = up - across;
        let length = x.hypot(y);
        if length == 0.0 {
            return GridPoint { x: 0.0, y: 0.0 };
        }
        GridPoint {
            x: x / length,
            y: y / length,
        }
    }
}

/// Which of `facings` drawings fits a character going `way` on the ground, in the order of [`FACINGS`].
pub fn facing_of(way: GridPoint, facings: usize) -> Option<usize> {
    let across = way.x - way.y;
    let up = way.x + way.y;
    if (across == 0.0 && up == 0.0) || facings == 0 {
        return None;
    }
    let step = std::f64::consts::TAU / facings as f64;
    let turn = (atan2(up, across) / step).round() as i32;
    Some(turn.rem_euclid(facings as i32) as usize)
}

#[cfg(test)]
#[path = "facing.test.rs"]
mod tests;
