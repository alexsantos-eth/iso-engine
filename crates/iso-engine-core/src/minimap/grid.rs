use crate::grid::WorldCoord;

/// One cell of a minimap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapCell<T> {
    /// Beyond the round edge of the map.
    Outside,
    /// Never discovered.
    Unseen,
    /// A column of the world.
    Land(T),
}

/// The columns around a place, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapGrid<T> {
    radius: i32,
    cells: Vec<MapCell<T>>,
}

impl<T> MapGrid<T> {
    /// Reads the columns within `radius` of `centre`. `column` returns `None` for those never discovered.
    pub fn sample(
        centre: WorldCoord,
        radius: i32,
        column: impl Fn(WorldCoord) -> Option<T>,
    ) -> Self {
        let radius = radius.max(1);
        let rows = (-radius..=radius).flat_map(|v| (-radius..=radius).map(move |u| (u, v)));
        let cells = rows.map(|(u, v)| {
            if u * u + v * v > radius * radius {
                return MapCell::Outside;
            }
            let cell = WorldCoord {
                x: centre.x + u,
                y: centre.y - v,
            };
            column(cell).map_or(MapCell::Unseen, MapCell::Land)
        });
        Self {
            radius,
            cells: cells.collect(),
        }
    }

    /// Columns from the middle to the edge.
    pub fn radius(&self) -> i32 {
        self.radius
    }

    /// Cells along one side.
    pub fn side(&self) -> usize {
        (2 * self.radius + 1) as usize
    }

    /// The cells, row by row from the top: `+x` is to the right and `+y` is up.
    pub fn cells(&self) -> &[MapCell<T>] {
        &self.cells
    }
}

#[cfg(test)]
#[path = "grid.test.rs"]
mod tests;
