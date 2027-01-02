use iso_engine_core::actors::Obstacle;
use iso_engine_core::footprint::Footprint;
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::terrain::{Material, TerrainGenerator};
use iso_engine_core::world::{NoEntity, WorldContent};

use super::{Mirrored, Shine};

/// A world whose entities can be drawn and bumped into.
pub trait Scenery: WorldContent {
    /// The name of the artwork of `entity` in the atlas.
    fn source<'a>(&'a self, entity: &'a Self::Entity) -> &'a str;

    /// The cells it stands on, from its anchor.
    fn footprint(&self, _entity: &Self::Entity) -> Footprint {
        Footprint::default()
    }

    /// How it blocks `cell`, one of those it covers, or `None` to walk through it.
    fn obstacle(&self, _entity: &Self::Entity, _cell: WorldCoord) -> Option<Obstacle> {
        None
    }

    /// Whether it turns see-through while it hides who the camera follows.
    fn steps_aside(&self, _entity: &Self::Entity) -> bool {
        true
    }

    /// The light it gives, if it gives any.
    fn shine(&self, _entity: &Self::Entity) -> Option<Shine> {
        None
    }

    /// What the water by it shows of it.
    fn mirrored<'a>(&'a self, entity: &'a Self::Entity) -> Mirrored<'a> {
        if self.footprint(entity).cell_count() == 1 {
            Mirrored::Standing
        } else {
            Mirrored::Nothing
        }
    }

    /// The share of the wind that blows on `cell`.
    fn wind_at(&self, _cell: WorldCoord) -> f64 {
        1.0
    }
}

/// A generator on its own has nothing that stands.
impl<M: Material + Send + 'static> Scenery for TerrainGenerator<M> {
    fn source<'a>(&'a self, entity: &'a NoEntity) -> &'a str {
        match *entity {}
    }
}

#[cfg(test)]
#[path = "scenery.test.rs"]
pub(super) mod tests;
