use super::config::SettlementLayout;
use super::lot::Lot;
use crate::grid::{WorldCoord, WorldRect};

/// The outline of a block.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockShape {
    /// A square.
    Square,
    /// A square without a corner of half its side, which is street.
    Notched {
        /// Whether that corner is on the side of higher `x`.
        high_x: bool,
        /// Whether that corner is on the side of higher `y`.
        high_y: bool,
    },
    /// A square without one of its sides, which is street.
    Shrunk {
        /// Whether that side is one of the two across `x`.
        along_x: bool,
        /// Whether it is the one of the higher coordinate.
        high: bool,
    },
    /// Joined with the next one along `x`, over the street between them.
    MergedX,
    /// Joined with the next one along `y`, over the street between them.
    MergedY,
    /// Cut in two by an alley through its middle.
    Split {
        /// Whether the alley cuts across `x`.
        along_x: bool,
    },
}

/// Where one column falls along one axis of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    /// In the lane before this block.
    Street(i32),
    /// In this block, so many columns into it.
    Block(i32, i32),
}

/// The end of a road out of a settlement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gate {
    /// The column beside its last one, where the road to the next settlement begins.
    pub at: WorldCoord,
    /// The step from there towards the settlement.
    pub toward: WorldCoord,
}

/// One settlement: a grid of blocks cut by streets, each block of a zone.
#[derive(Clone, Debug, PartialEq)]
pub struct Settlement {
    /// The column in the middle of it.
    pub center: WorldCoord,
    pub(super) origin: WorldCoord,
    pub(super) cols: i32,
    pub(super) rows: i32,
    pub(super) layout: SettlementLayout,
    pub(super) blocks: Vec<Option<usize>>,
    pub(super) shapes: Vec<BlockShape>,
    pub(super) lots: Vec<Lot>,
    pub(super) exits: [i32; 4],
    pub(super) edge: usize,
    pub(super) street: usize,
    pub(super) verge: Option<usize>,
}

impl Settlement {
    /// How many blocks it has along `x`.
    pub fn cols(&self) -> i32 {
        self.cols
    }

    /// How many blocks it has along `y`.
    pub fn rows(&self) -> i32 {
        self.rows
    }

    /// The columns of its blocks and of the streets around them.
    pub fn bounds(&self) -> WorldRect {
        let street = self.layout.street;
        let pitch = self.layout.pitch();
        WorldRect {
            min_x: self.origin.x - street,
            min_y: self.origin.y - street,
            max_x: self.origin.x + self.cols * pitch - 1,
            max_y: self.origin.y + self.rows * pitch - 1,
        }
    }

    /// Where its roads end, towards lower and higher `x` and then lower and higher `y`.
    pub fn gates(&self) -> [Gate; 4] {
        let pitch = self.layout.pitch();
        let reach = self.layout.exit;
        let bounds = self.bounds();
        let [low_x, high_x, low_y, high_y] = self.exits;
        let gate = |x: i32, y: i32, toward: (i32, i32)| Gate {
            at: WorldCoord { x, y },
            toward: WorldCoord {
                x: toward.0,
                y: toward.1,
            },
        };
        let along_x = |x: i32, line: i32, way: i32| gate(x, self.origin.y + line * pitch, (way, 0));
        let along_y = |y: i32, line: i32, way: i32| gate(self.origin.x + line * pitch, y, (0, way));
        [
            along_x(bounds.min_x - reach, low_x, 1),
            along_x(bounds.max_x + reach, high_x, -1),
            along_y(bounds.min_y - reach, low_y, 1),
            along_y(bounds.max_y + reach, high_y, -1),
        ]
    }

    /// The columns of block `(i, j)`, as if it were a square.
    pub fn block_rect(&self, i: i32, j: i32) -> WorldRect {
        let pitch = self.layout.pitch();
        let min_x = self.origin.x + i * pitch;
        let min_y = self.origin.y + j * pitch;
        WorldRect {
            min_x,
            min_y,
            max_x: min_x + self.layout.block - 1,
            max_y: min_y + self.layout.block - 1,
        }
    }

    /// The zone of block `(i, j)`, or `None` when the settlement lost it or never had it.
    pub fn block_zone(&self, i: i32, j: i32) -> Option<usize> {
        if i < 0 || j < 0 || i >= self.cols || j >= self.rows {
            return None;
        }
        self.blocks[(j * self.cols + i) as usize]
    }

    /// The outline of block `(i, j)`.
    pub fn block_shape(&self, i: i32, j: i32) -> BlockShape {
        if i < 0 || j < 0 || i >= self.cols || j >= self.rows {
            return BlockShape::Square;
        }
        self.shapes[(j * self.cols + i) as usize]
    }

    /// Whether the street takes the column at `(dx, dy)` of block `(i, j)`.
    fn is_carved(&self, i: i32, j: i32, dx: i32, dy: i32) -> bool {
        let last = self.layout.block - 1;
        let half = self.layout.block / 2;
        match self.block_shape(i, j) {
            BlockShape::Notched { high_x, high_y } => {
                let near_x = if high_x { last - dx } else { dx };
                let near_y = if high_y { last - dy } else { dy };
                near_x < half && near_y < half
            }
            BlockShape::Shrunk { along_x, high } => {
                let at = if along_x { dx } else { dy };
                at == if high { last } else { 0 }
            }
            BlockShape::Split { along_x } => (if along_x { dx } else { dy }) == half,
            _ => false,
        }
    }

    /// Its lots, block by block.
    pub fn lots(&self) -> &[Lot] {
        &self.lots
    }

    /// Whether each of `musts` has a lot.
    pub fn has_musts(&self, musts: &[usize]) -> bool {
        musts
            .iter()
            .all(|must| self.lots.iter().any(|lot| lot.must == Some(*must)))
    }

    /// The zone of column `(x, y)`, or `None` out of the settlement.
    pub fn zone_at(&self, x: i32, y: i32) -> Option<usize> {
        let zone = self.base_zone_at(x, y)?;
        let Some(verge) = self.verge else {
            return Some(zone);
        };
        if zone == self.street || zone == self.edge {
            return Some(zone);
        }
        let street = Some(self.street);
        if self.base_zone_at(x + 1, y) == street || self.base_zone_at(x, y + 1) == street {
            Some(verge)
        } else {
            Some(zone)
        }
    }

    /// [`zone_at`](Self::zone_at) as if nothing were in front of a street.
    fn base_zone_at(&self, x: i32, y: i32) -> Option<usize> {
        let lane = self.lane_at(x, y)?;
        let bounds = self.bounds();
        let inside =
            x >= bounds.min_x && x <= bounds.max_x && y >= bounds.min_y && y <= bounds.max_y;
        if !inside {
            return Some(lane);
        }
        if self.is_paved(x, y) {
            Some(self.street)
        } else if lane == self.street {
            Some(self.edge)
        } else {
            Some(lane)
        }
    }

    /// Whether a street of the grid is paved: those around the middle block, and one from there to each side.
    fn is_paved(&self, x: i32, y: i32) -> bool {
        let rank = |axis: Axis| match axis {
            Axis::Street(i) => (2 * i, true),
            Axis::Block(i, _) => (2 * i + 1, false),
        };
        let (px, on_x) = rank(self.axis(x, self.origin.x));
        let (py, on_y) = rank(self.axis(y, self.origin.y));
        let (ci, cj) = (self.cols / 2, self.rows / 2);
        let line_x = |i: i32| on_x && px == 2 * i;
        let line_y = |j: i32| on_y && py == 2 * j;
        let ring_x = (2 * ci..=2 * ci + 2).contains(&px);
        let ring_y = (2 * cj..=2 * cj + 2).contains(&py);
        (ring_x && (line_y(cj) || line_y(cj + 1)))
            || (ring_y && (line_x(ci) || line_x(ci + 1)))
            || (line_y(cj) && px < 2 * ci)
            || (line_y(cj + 1) && px > 2 * ci + 2)
            || (line_x(ci) && py < 2 * cj)
            || (line_x(ci + 1) && py > 2 * cj + 2)
    }

    /// Whether `(x, y)` is on the main road, which crosses the settlement along `x`.
    fn on_main_road(&self, x: i32, y: i32) -> bool {
        if self.base_zone_at(x, y) != Some(self.street) {
            return false;
        }
        let (ci, cj) = (self.cols / 2, self.rows / 2);
        let bounds = self.bounds();
        let rank_x = match self.axis(x, self.origin.x) {
            Axis::Street(i) => 2 * i,
            Axis::Block(i, _) => 2 * i + 1,
        };
        let on_line = |line: i32| self.axis(y, self.origin.y) == Axis::Street(line);
        (on_line(cj) && (x < bounds.min_x || rank_x < 2 * ci))
            || (on_line(cj + 1) && (x > bounds.max_x || rank_x > 2 * ci + 2))
    }

    /// Whether the main road takes `(x, y)`, beside it, to be two columns wide.
    pub fn is_widening(&self, x: i32, y: i32) -> bool {
        self.base_zone_at(x, y) != Some(self.street)
            && self.on_main_road(x, y + 1)
            && self
                .base_zone_at(x, y)
                .is_none_or(|zone| Some(zone) != self.block_zone(self.cols / 2, self.rows / 2))
    }

    /// The zone of column `(x, y)` as if all the lanes between blocks were streets.
    pub(super) fn lane_at(&self, x: i32, y: i32) -> Option<usize> {
        let bounds = self.bounds();
        let inside =
            x >= bounds.min_x && x <= bounds.max_x && y >= bounds.min_y && y <= bounds.max_y;
        if inside {
            let kept = |i: i32, j: i32| self.block_zone(i, j).is_some();
            return match (self.axis(x, self.origin.x), self.axis(y, self.origin.y)) {
                (Axis::Block(i, dx), Axis::Block(j, dy)) => match self.block_zone(i, j) {
                    Some(_) if self.is_carved(i, j, dx, dy) => Some(self.street),
                    Some(zone) => Some(zone),
                    None => Some(self.edge),
                },
                (Axis::Street(i), Axis::Block(j, _))
                    if self.block_shape(i - 1, j) == BlockShape::MergedX =>
                {
                    self.block_zone(i - 1, j)
                }
                (Axis::Block(i, _), Axis::Street(j))
                    if self.block_shape(i, j - 1) == BlockShape::MergedY =>
                {
                    self.block_zone(i, j - 1)
                }
                (Axis::Street(i), Axis::Block(j, _)) => {
                    Some(self.street_or_edge(kept(i - 1, j) || kept(i, j)))
                }
                (Axis::Block(i, _), Axis::Street(j)) => {
                    Some(self.street_or_edge(kept(i, j - 1) || kept(i, j)))
                }
                (Axis::Street(i), Axis::Street(j)) => Some(self.street_or_edge(
                    kept(i - 1, j - 1) || kept(i, j - 1) || kept(i - 1, j) || kept(i, j),
                )),
            };
        }
        if self.is_exit(x, y, bounds) {
            return Some(self.street);
        }
        let band = self.layout.edge;
        let near = x >= bounds.min_x - band
            && x <= bounds.max_x + band
            && y >= bounds.min_y - band
            && y <= bounds.max_y + band;
        near.then_some(self.edge)
    }

    /// The zone of a lane between blocks.
    fn street_or_edge(&self, street: bool) -> usize {
        if street { self.street } else { self.edge }
    }

    /// Where `value` falls along an axis whose first block begins at `origin`.
    fn axis(&self, value: i32, origin: i32) -> Axis {
        let street = self.layout.street;
        let shifted = value - origin + street;
        let index = shifted.div_euclid(self.layout.pitch());
        let offset = shifted.rem_euclid(self.layout.pitch());
        if offset < street {
            Axis::Street(index)
        } else {
            Axis::Block(index, offset - street)
        }
    }

    /// Whether `(x, y)`, outside the grid, is on one of the four roads out of the settlement.
    fn is_exit(&self, x: i32, y: i32, bounds: WorldRect) -> bool {
        let reach = self.layout.exit;
        let on_line =
            |value: i32, origin: i32, line: i32| self.axis(value, origin) == Axis::Street(line);
        let [low_x, high_x, low_y, high_y] = self.exits;
        let across_y = y >= bounds.min_y && y <= bounds.max_y;
        let across_x = x >= bounds.min_x && x <= bounds.max_x;
        (across_y
            && x < bounds.min_x
            && x >= bounds.min_x - reach
            && on_line(y, self.origin.y, low_x))
            || (across_y
                && x > bounds.max_x
                && x <= bounds.max_x + reach
                && on_line(y, self.origin.y, high_x))
            || (across_x
                && y < bounds.min_y
                && y >= bounds.min_y - reach
                && on_line(x, self.origin.x, low_y))
            || (across_x
                && y > bounds.max_y
                && y <= bounds.max_y + reach
                && on_line(x, self.origin.x, high_y))
    }
}

#[cfg(test)]
#[path = "settlement.test.rs"]
mod tests;
