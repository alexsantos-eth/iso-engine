use super::map_offset;
use crate::grid::WorldCoord;

/// Something worth a sign on the map, as columns from its middle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MapMark<K> {
    /// Columns along `x`.
    pub dx: i32,
    /// Columns along `y`.
    pub dy: i32,
    /// What it is, in the words of the game.
    pub kind: K,
}

impl<K> MapMark<K> {
    /// How far right and down of the middle it is, on a map whose columns are `column` pixels wide.
    pub fn offset(&self, column: f32) -> (f32, f32) {
        let (right, down) = map_offset(f64::from(self.dx), f64::from(self.dy));
        (right as f32 * column, down as f32 * column)
    }
}

/// Those of `places` within `radius` columns of `centre`.
pub fn marks_around<K>(
    centre: WorldCoord,
    radius: i32,
    places: impl IntoIterator<Item = (WorldCoord, K)>,
) -> Vec<MapMark<K>> {
    let marks = places.into_iter().map(|(cell, kind)| MapMark {
        dx: cell.x - centre.x,
        dy: cell.y - centre.y,
        kind,
    });
    marks
        .filter(|mark| mark.dx * mark.dx + mark.dy * mark.dy <= radius * radius)
        .collect()
}

#[cfg(test)]
#[path = "marks.test.rs"]
mod tests;
