use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::grid::{CellMap, WorldCoord};

/// What was chosen by hand for the ground of a cell.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellDressing {
    /// Its colour, by its place among those of the game; `None` leaves it as the world made it.
    pub tint: Option<usize>,
    /// Its top: `None` leaves it as the world made it, and `Some(None)` is the plain one.
    pub top: Option<Option<usize>>,
}

impl CellDressing {
    /// Whether nothing was chosen.
    pub const fn is_empty(self) -> bool {
        self.tint.is_none() && self.top.is_none()
    }
}

/// A dressed cell as it is saved. A plain top is `-1`.
#[derive(Serialize, Deserialize)]
struct SavedCell {
    x: i32,
    y: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    tint: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    top: Option<i64>,
}

/// The colours and tops that were chosen by hand, over those the world made.
#[derive(Clone, Default)]
pub struct Dressing {
    cells: CellMap<CellDressing>,
}

impl Dressing {
    /// Whether nothing was chosen for any cell.
    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    /// What was chosen for `cell`.
    pub fn at(&self, cell: WorldCoord) -> CellDressing {
        let found = self.cells.get(cell).ok().flatten();
        found.copied().unwrap_or_default()
    }

    /// Changes what was chosen for `cell`.
    pub fn set(&mut self, cell: WorldCoord, dressing: CellDressing) {
        let _ = if dressing.is_empty() {
            self.cells.remove(cell)
        } else {
            self.cells.insert(cell, dressing)
        };
    }

    /// The colour chosen for `cell`.
    pub fn tint(&self, cell: WorldCoord) -> Option<usize> {
        self.at(cell).tint
    }

    /// Chooses the colour of `cell`; `None` leaves it as the world made it.
    pub fn set_tint(&mut self, cell: WorldCoord, tint: Option<usize>) {
        let top = self.at(cell).top;
        self.set(cell, CellDressing { tint, top });
    }

    /// The top chosen for `cell`; `Some(None)` is the plain one.
    pub fn top(&self, cell: WorldCoord) -> Option<Option<usize>> {
        self.at(cell).top
    }

    /// Chooses the top of `cell`; `None` leaves it as the world made it.
    pub fn set_top(&mut self, cell: WorldCoord, top: Option<Option<usize>>) {
        let tint = self.at(cell).tint;
        self.set(cell, CellDressing { tint, top });
    }

    /// Leaves `cell` as the world made it; says whether anything was chosen for it.
    pub fn clear(&mut self, cell: WorldCoord) -> bool {
        self.cells.remove(cell).ok().flatten().is_some()
    }
}

impl Serialize for Dressing {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.cells.entries().map(|(cell, dressing)| {
            SavedCell {
                x: cell.x,
                y: cell.y,
                tint: dressing.tint,
                top: dressing
                    .top
                    .map(|top| top.and_then(|top| i64::try_from(top).ok()).unwrap_or(-1)),
            }
        }))
    }
}

impl<'de> Deserialize<'de> for Dressing {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut dressing = Self::default();
        for saved in Vec::<SavedCell>::deserialize(deserializer)? {
            let (x, y) = (saved.x, saved.y);
            let top = saved.top.map(|top| usize::try_from(top).ok());
            let tint = saved.tint;
            dressing.set(WorldCoord { x, y }, CellDressing { tint, top });
        }
        Ok(dressing)
    }
}

#[cfg(test)]
#[path = "dressing.test.rs"]
mod tests;
