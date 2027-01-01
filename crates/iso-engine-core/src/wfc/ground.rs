use super::blueprint::Blueprint;
use crate::grid::WorldCoord;
use crate::terrain::{Material, MaterialKind, TerrainColumn};

/// Where each column of a chunk is in its list: a grid of indices, with no hashing.
#[derive(Clone, Debug)]
pub(super) struct Ground {
    min: WorldCoord,
    size: (usize, usize),
    grid: Vec<Option<usize>>,
}

impl Ground {
    /// The grid of `columns`, which may come in any order and leave holes.
    pub(super) fn of<M>(columns: &[TerrainColumn<M>]) -> Self {
        let (mut min, mut max) = (
            WorldCoord {
                x: i32::MAX,
                y: i32::MAX,
            },
            WorldCoord {
                x: i32::MIN,
                y: i32::MIN,
            },
        );
        for column in columns {
            min.x = min.x.min(column.coord.x);
            min.y = min.y.min(column.coord.y);
            max.x = max.x.max(column.coord.x);
            max.y = max.y.max(column.coord.y);
        }
        if columns.is_empty() {
            (min, max) = (WorldCoord { x: 0, y: 0 }, WorldCoord { x: 0, y: 0 });
        }
        let size = ((max.x - min.x + 1) as usize, (max.y - min.y + 1) as usize);
        let mut ground = Self {
            min,
            size,
            grid: vec![None; size.0 * size.1],
        };
        for (index, column) in columns.iter().enumerate() {
            if let Some(slot) = ground.slot(column.coord) {
                ground.grid[slot] = Some(index);
            }
        }
        ground
    }

    /// The place of `coord` in the grid, or `None` outside it.
    fn slot(&self, coord: WorldCoord) -> Option<usize> {
        let dx = usize::try_from(coord.x - self.min.x).ok()?;
        let dy = usize::try_from(coord.y - self.min.y).ok()?;
        (dx < self.size.0 && dy < self.size.1).then_some(dx * self.size.1 + dy)
    }

    /// The index of the column at `coord`.
    pub(super) fn index(&self, coord: WorldCoord) -> Option<usize> {
        self.slot(coord).and_then(|slot| self.grid[slot])
    }

    /// Writes in `cells` the columns `blueprint` covers from `anchor`, or returns `false` if it does not fit there.
    pub(super) fn footprint<M: Material, B: Blueprint<M>>(
        &self,
        columns: &[TerrainColumn<M>],
        anchor: WorldCoord,
        blueprint: &B,
        cells: &mut Vec<usize>,
    ) -> bool {
        cells.clear();
        let footprint = blueprint.footprint();
        for across in 0..footprint.width() {
            for along in 0..footprint.length() {
                let (dx, dy) = footprint.offset_of(along, across);
                let coord = WorldCoord {
                    x: anchor.x + dx,
                    y: anchor.y + dy,
                };
                let Some(index) = self.index(coord) else {
                    return false;
                };
                if !blueprint.stands_on(columns[index].surface, along, across) {
                    return false;
                }
                cells.push(index);
            }
        }
        true
    }
}

/// The level of the dry columns among `cells`: `None` when they differ, `0` when all of them are liquid.
pub(super) fn level_of<M: Material>(columns: &[TerrainColumn<M>], cells: &[usize]) -> Option<i32> {
    let mut dry = cells
        .iter()
        .map(|&index| &columns[index])
        .filter(|column| column.surface.kind() != MaterialKind::Liquid)
        .map(|column| column.elevation);
    let first = dry.next().unwrap_or(0);
    dry.all(|elevation| elevation == first).then_some(first)
}

#[cfg(test)]
#[path = "ground.test.rs"]
mod tests;
