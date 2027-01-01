use super::config::BodyConfig;
use super::ground::Ground;
use super::walker::WalkerPosition;
use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use crate::terrain::{Material, TerrainColumn};

impl BodyConfig {
    /// The column nearest to `centre`, `radius` around at most, where the body can stand.
    pub fn find_spawn<M: Material>(
        &self,
        ground: &(impl Ground<M> + ?Sized),
        centre: GridPoint,
        radius: i32,
    ) -> WalkerPosition {
        let distance = |column: &TerrainColumn<M>| {
            (f64::from(column.coord.x) - centre.x).powi(2)
                + (f64::from(column.coord.y) - centre.y).powi(2)
        };
        let nearer = |column: &TerrainColumn<M>, best: &Option<TerrainColumn<M>>| {
            best.as_ref().is_none_or(|best| {
                let (here, there) = (distance(column), distance(best));
                if (here - there).abs() > f64::EPSILON {
                    return here < there;
                }
                (column.coord.x, column.coord.y) < (best.coord.x, best.coord.y)
            })
        };
        let origin = WorldCoord {
            x: centre.x.floor() as i32,
            y: centre.y.floor() as i32,
        };
        let (mut standing, mut any) = (None, None);
        for ring in 0..=radius {
            if standing
                .as_ref()
                .is_some_and(|best| (f64::from(ring) - 1.0).powi(2) > distance(best))
            {
                break;
            }
            for (dx, dy) in (-ring..=ring)
                .flat_map(|dx| (-ring..=ring).map(move |dy| (dx, dy)))
                .filter(|(dx, dy)| dx.abs().max(dy.abs()) == ring)
            {
                let (x, y) = (origin.x + dx, origin.y + dy);
                let Some(column) = ground.column_at(x, y) else {
                    continue;
                };
                if nearer(&column, &any) {
                    any = Some(column);
                }
                if nearer(&column, &standing)
                    && self.can_stand_on(ground, x, y, f64::from(column.elevation))
                {
                    standing = Some(column);
                }
            }
        }
        standing
            .or(any)
            .map_or(WalkerPosition::resting(centre, 0.0), |column| {
                WalkerPosition::resting(
                    GridPoint {
                        x: f64::from(column.coord.x),
                        y: f64::from(column.coord.y),
                    },
                    f64::from(column.elevation),
                )
            })
    }
}

#[cfg(test)]
#[path = "spawn.test.rs"]
mod tests;
