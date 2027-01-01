use crate::grid::WorldCoord;

/// The axis a footprint runs along from its anchor.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum FootprintAxis {
    /// Towards `+x`.
    #[default]
    X,
    /// Towards `+y`.
    Y,
}

/// The cells something stands on: `length` along its axis by `width` across it, from its lowest corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Footprint {
    length: i32,
    width: i32,
    axis: FootprintAxis,
}

impl Default for Footprint {
    fn default() -> Self {
        Self::new(1, 1, FootprintAxis::X)
    }
}

impl Footprint {
    /// A footprint of `length` by `width` cells, each at least one.
    pub const fn new(length: i32, width: i32, axis: FootprintAxis) -> Self {
        Self {
            length: if length < 1 { 1 } else { length },
            width: if width < 1 { 1 } else { width },
            axis,
        }
    }

    /// Cells along its axis.
    pub const fn length(self) -> i32 {
        self.length
    }

    /// Cells across its axis.
    pub const fn width(self) -> i32 {
        self.width
    }

    /// The axis it runs along.
    pub const fn axis(self) -> FootprintAxis {
        self.axis
    }

    /// Cells it covers along `x` and along `y`.
    pub const fn size(self) -> (i32, i32) {
        match self.axis {
            FootprintAxis::X => (self.length, self.width),
            FootprintAxis::Y => (self.width, self.length),
        }
    }

    /// How many cells it covers.
    pub const fn cell_count(self) -> usize {
        self.length as usize * self.width as usize
    }

    /// The cells it covers from `anchor`, row by row.
    pub fn cells(self, anchor: WorldCoord) -> Vec<WorldCoord> {
        let mut cells = Vec::with_capacity(self.cell_count());
        for across in 0..self.width {
            for along in 0..self.length {
                let (dx, dy) = self.offset_of(along, across);
                cells.push(WorldCoord {
                    x: anchor.x + dx,
                    y: anchor.y + dy,
                });
            }
        }
        cells
    }

    /// The offset from the anchor, in `x` and `y`, of the cell `along` its axis and `across` it.
    pub const fn offset_of(self, along: i32, across: i32) -> (i32, i32) {
        match self.axis {
            FootprintAxis::X => (along, across),
            FootprintAxis::Y => (across, along),
        }
    }

    /// The cell at `offset` from the anchor as steps along the axis and across it, or `None` outside.
    pub const fn slot_at(self, offset: (i32, i32)) -> Option<(i32, i32)> {
        let (nx, ny) = self.size();
        let (dx, dy) = offset;
        if dx < 0 || dy < 0 || dx >= nx || dy >= ny {
            return None;
        }
        Some(match self.axis {
            FootprintAxis::X => (dx, dy),
            FootprintAxis::Y => (dy, dx),
        })
    }

    /// The entry a cell reads from a list of `entries` with one per cell, or one per step along the axis.
    pub const fn entry_of(self, entries: usize, along: i32, across: i32) -> usize {
        if entries > self.length as usize {
            (across * self.length + along) as usize
        } else {
            along as usize
        }
    }

    /// Whether its drawing is cut in strips from the left of the screen to the right.
    pub const fn strips_from_left(self) -> bool {
        matches!(self.axis, FootprintAxis::X)
    }
}

#[cfg(test)]
#[path = "cells.test.rs"]
mod tests;
