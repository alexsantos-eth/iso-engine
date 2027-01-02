use macroquad::math::Rect;

use super::Hand;

/// Artwork of a hand that goes down, as the cells of a sheet, for a game that has its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HandSheet {
    /// Cells in a row.
    pub columns: usize,
    /// Rows. The first cell has the finger up and the last one has it down.
    pub rows: usize,
    /// Where the fingertip is in a cell, as shares of its sides.
    pub tip: (f32, f32),
}

impl HandSheet {
    /// The column and the row of `hand`.
    pub fn cell(&self, hand: &Hand) -> (usize, usize) {
        let last = (self.columns * self.rows).saturating_sub(1);
        let index = (hand.press.clamp(0.0, 1.0) * last as f32).round() as usize;
        (index % self.columns, index / self.columns)
    }

    /// Where a cell of `side` pixels goes for the fingertip to touch. A left hand is the same one flipped.
    pub fn place(&self, hand: &Hand, side: f32) -> Rect {
        let across = if hand.left {
            1.0 - self.tip.0
        } else {
            self.tip.0
        };
        Rect::new(
            hand.at.0 - side * across,
            hand.at.1 - side * self.tip.1,
            side,
            side,
        )
    }

    /// Radians it turns around the fingertip: a quarter for a hand that comes from above.
    pub const fn turn(hand: &Hand) -> f32 {
        match (hand.above, hand.left) {
            (false, _) => 0.0,
            (true, true) => std::f32::consts::FRAC_PI_2,
            (true, false) => -std::f32::consts::FRAC_PI_2,
        }
    }
}

#[cfg(test)]
#[path = "sheet.test.rs"]
mod tests;
