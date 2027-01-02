use crate::grid::WorldCoord;
use crate::terrain::{Material, MaterialKind, TerrainColumn};

/// The level that all of `cells` share, if they are dry ground that things can stand on.
pub fn level_ground<M: Material>(
    cells: &[WorldCoord],
    column: impl Fn(WorldCoord) -> Option<TerrainColumn<M>>,
) -> Option<i32> {
    let mut level = None;
    for &cell in cells {
        let found = column(cell)?;
        let is_dry = found.surface.kind() != MaterialKind::Liquid;
        let is_level = level.is_none_or(|level| level == found.elevation);
        if !(is_dry && is_level && found.surface.bears_entities()) {
            return None;
        }
        level = Some(found.elevation);
    }
    level
}

/// Whether any of `places` is within `reach` columns of `cell`, counting along each axis.
pub fn is_near(cell: WorldCoord, reach: i32, places: impl IntoIterator<Item = WorldCoord>) -> bool {
    places
        .into_iter()
        .any(|place| (place.x - cell.x).abs().max((place.y - cell.y).abs()) <= reach)
}

#[cfg(test)]
#[path = "ground.test.rs"]
mod tests;
