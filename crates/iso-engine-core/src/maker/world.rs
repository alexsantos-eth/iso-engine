use super::Dressing;
use crate::grid::{ChunkCoord, WorldCoord};
use crate::terrain::{Material, TerrainColumn};
use crate::world::PlacedChunk;

/// A world that an editor can change.
pub trait EditableWorld {
    /// What its ground is made of.
    type Material: Material;
    /// What stands on it.
    type Entity: Clone;

    /// The chunk of `cell`.
    fn chunk_of(&self, cell: WorldCoord) -> ChunkCoord;

    /// The column at `cell`, or `None` if the world is not made there.
    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn<Self::Material>>;

    /// Changes the ground at `cell`; says whether it could.
    fn edit_column(&mut self, cell: WorldCoord, elevation: i32, surface: Self::Material) -> bool;

    /// How many blueprints the game has: what can be put up, counted from 0.
    fn blueprint_count(&self) -> usize;

    /// The blueprint that is `blueprint` turned a quarter turn, if there is one.
    fn turned(&self, _blueprint: usize) -> Option<usize> {
        None
    }

    /// Puts up a blueprint with its lowest corner on `cell`; says whether it fitted.
    fn place(&mut self, blueprint: usize, cell: WorldCoord) -> bool;

    /// The cell that what stands on `cell` is anchored to.
    fn anchor_at(&self, cell: WorldCoord) -> Option<WorldCoord>;

    /// Takes away what is anchored to `anchor`; says whether anything was.
    fn erase(&mut self, anchor: WorldCoord) -> bool;

    /// The colours and tops chosen by hand.
    fn dressing(&self) -> &Dressing;

    /// The same, to change them.
    fn dressing_mut(&mut self) -> &mut Dressing;

    /// A copy of what `chunk` has, or `None` if it is not made.
    fn contents(&self, chunk: ChunkCoord) -> Option<PlacedChunk<Self::Entity, Self::Material>>;

    /// Puts back what `chunk` had; says whether it was there to take it.
    fn put_back(
        &mut self,
        chunk: ChunkCoord,
        contents: PlacedChunk<Self::Entity, Self::Material>,
    ) -> bool;
}

#[cfg(test)]
#[path = "world.test.rs"]
pub(super) mod tests;
