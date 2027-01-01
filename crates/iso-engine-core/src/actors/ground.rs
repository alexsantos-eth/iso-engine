use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use crate::terrain::{Material, MaterialKind, TerrainColumn, TerrainMaterial, stairs_direction};

/// Something standing on a column, as an actor bumps into it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obstacle {
    /// Whether actors go through it.
    pub walkable: bool,
    /// How tall it is, in blocks, or `None` when nothing goes over it.
    pub height: Option<f64>,
    /// Level of its base, or `None` for the ground it stands on.
    pub elevation: Option<f64>,
    /// Side of the square it blocks, in columns, or `None` for the whole column.
    pub side: Option<f64>,
    /// Where that square is centred, or `None` for the middle of the column.
    pub centre: Option<GridPoint>,
}

impl Obstacle {
    /// Something that fills its column from the ground up and cannot be passed.
    pub const WALL: Self = Self {
        walkable: false,
        height: None,
        elevation: None,
        side: None,
        centre: None,
    };

    /// Side of the square it blocks, `0` when actors go through it.
    pub fn blocked_side(&self) -> f64 {
        if self.walkable {
            return 0.0;
        }
        self.side.unwrap_or(1.0)
    }

    /// Centre of the square it blocks when it is found on column `(x, y)`.
    pub fn centre_on(&self, x: i32, y: i32) -> GridPoint {
        self.centre.unwrap_or(GridPoint {
            x: f64::from(x),
            y: f64::from(y),
        })
    }
}

/// The world as actors walk on it.
pub trait Ground<M: Material = TerrainMaterial> {
    /// The column at `(x, y)`, or `None` where there is none.
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn<M>>;

    /// What stands on column `(x, y)`.
    fn obstacles_at(&self, x: i32, y: i32) -> Vec<Obstacle>;

    /// Whether `cell` has been made already: actors stop at the edge of what has not.
    fn is_made(&self, _cell: WorldCoord) -> bool {
        true
    }

    /// Share of its acceleration and braking an actor keeps on `column`.
    fn grip_on(&self, column: &TerrainColumn<M>) -> f64 {
        column.surface.grip()
    }
}

/// The column the ground point `point` belongs to.
pub fn column_of(point: GridPoint) -> WorldCoord {
    WorldCoord {
        x: point.x.round() as i32,
        y: point.y.round() as i32,
    }
}

/// The level of the ground at `point`, or `0` where there is none.
pub fn elevation_at<M: Material>(ground: &(impl Ground<M> + ?Sized), point: GridPoint) -> f64 {
    let at = column_of(point);
    ground
        .column_at(at.x, at.y)
        .map_or(0.0, |column| f64::from(column.elevation))
}

/// The top of the liquid at `point`, or `None` where it is dry.
pub fn liquid_at<M: Material>(ground: &(impl Ground<M> + ?Sized), point: GridPoint) -> Option<f64> {
    let at = column_of(point);
    let column = ground.column_at(at.x, at.y)?;
    is_liquid(&column).then(|| f64::from(column.elevation))
}

/// The way the stairs on column `coord` climb, when it carries some.
pub fn stairs_up<M: Material>(
    ground: &(impl Ground<M> + ?Sized),
    coord: WorldCoord,
) -> Option<WorldCoord> {
    let column = ground.column_at(coord.x, coord.y)?;
    if !is_stairs(&column) {
        return None;
    }
    stairs_direction(coord, column.elevation, |at| {
        ground
            .column_at(at.x, at.y)
            .map(|found| (found.surface, found.elevation))
    })
}

/// Whether the top of `column` is a liquid.
pub(super) fn is_liquid<M: Material>(column: &TerrainColumn<M>) -> bool {
    column.surface.kind() == MaterialKind::Liquid
}

/// Whether the top of `column` is a flight of stairs.
pub(super) fn is_stairs<M: Material>(column: &TerrainColumn<M>) -> bool {
    column.surface.kind() == MaterialKind::Stairs
}

/// The dry column under `point`, whatever stands on it.
pub(super) fn dry_at<M: Material>(
    ground: &(impl Ground<M> + ?Sized),
    point: GridPoint,
) -> Option<TerrainColumn<M>> {
    let at = column_of(point);
    ground
        .column_at(at.x, at.y)
        .filter(|column| !is_liquid(column))
}

#[cfg(test)]
#[path = "ground.test.rs"]
pub(super) mod tests;
