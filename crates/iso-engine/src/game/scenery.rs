use iso_engine_core::actors::Obstacle;
use iso_engine_core::footprint::Footprint;
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::terrain::{Material, TerrainGenerator};
use iso_engine_core::world::{NoEntity, WorldContent};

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
