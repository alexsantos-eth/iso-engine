use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::maker::{Dressing, EditableWorld};
use iso_engine_core::terrain::TerrainColumn;
use iso_engine_core::world::{PlacedChunk, WorldEntity};

use super::{Blueprints, put_blueprint};
use crate::game::Land;

impl<W: Blueprints<Entity: Clone>> EditableWorld for Land<W> {
    type Material = W::Material;
    type Entity = W::Entity;

    fn chunk_of(&self, cell: WorldCoord) -> ChunkCoord {
        self.chunks().grid().chunk_of(cell)
    }

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn<W::Material>> {
        self.column_at(cell)
    }

    fn edit_column(&mut self, cell: WorldCoord, elevation: i32, surface: W::Material) -> bool {
        self.edit(cell, elevation, surface).is_ok()
    }

    fn blueprint_count(&self) -> usize {
        (0..)
            .take_while(|index| self.content().blueprint_id(*index).is_some())
            .count()
    }

    fn turned(&self, blueprint: usize) -> Option<usize> {
        self.content().turned(blueprint)
    }

    fn place(&mut self, blueprint: usize, cell: WorldCoord) -> bool {
        let id = self.content().blueprint_id(blueprint).map(str::to_owned);
        id.is_some_and(|id| put_blueprint(self, cell, &id).is_ok())
    }

    fn anchor_at(&self, cell: WorldCoord) -> Option<WorldCoord> {
        self.entity_at(cell).map(WorldEntity::cell)
    }

    fn erase(&mut self, anchor: WorldCoord) -> bool {
        self.take(anchor).is_some()
    }

    fn dressing(&self) -> &Dressing {
        self.dressing()
    }

    fn dressing_mut(&mut self) -> &mut Dressing {
        self.dressing_mut()
    }

    fn contents(&self, chunk: ChunkCoord) -> Option<PlacedChunk<W::Entity, W::Material>> {
        Some(PlacedChunk {
            entities: self.chunks().entities(chunk)?.to_vec(),
            columns: self.chunks().terrain().chunk(chunk)?.to_vec(),
        })
    }

    fn put_back(
        &mut self,
        chunk: ChunkCoord,
        contents: PlacedChunk<W::Entity, W::Material>,
    ) -> bool {
        self.put_back(chunk, contents)
    }
}

#[cfg(test)]
#[path = "world.test.rs"]
mod tests;
