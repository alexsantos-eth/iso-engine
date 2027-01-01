use super::save::SavedEntity;
use crate::grid::{ChunkCoord, ChunkGrid, WorldCoord};
use crate::terrain::{Material, TerrainColumn, TerrainGenerator, TerrainMaterial};

/// Something that stands on the world, usually a type of the game's own.
pub trait WorldEntity: Send + 'static {
    /// The column it is anchored to, which decides its chunk.
    fn cell(&self) -> WorldCoord;

    /// Whether it stands on `cell`.
    fn covers(&self, cell: WorldCoord) -> bool {
        self.cell() == cell
    }
}

/// A chunk once its entities are placed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlacedChunk<E, M = TerrainMaterial> {
    /// Its columns, which placing entities may have changed: a road to a house, say.
    pub columns: Vec<TerrainColumn<M>>,
    /// What stands on it.
    pub entities: Vec<E>,
}

/// The placing of the entities of one chunk, in steps short enough to fit in a frame.
pub trait PlacementTask<E, M = TerrainMaterial>: Send + 'static {
    /// Does a little more, and hands the chunk over when it is finished.
    fn step(&mut self) -> Option<PlacedChunk<E, M>>;
}

/// What a game fills its world with.
pub trait WorldContent {
    /// What the terrain is made of.
    type Material: Material + Send + 'static;
    /// What stands on it.
    type Entity: WorldEntity;
    /// How the entities of a chunk are placed; [`PlacedAtOnce`] for those that need no steps.
    type Task: PlacementTask<Self::Entity, Self::Material>;

    /// The columns of `chunk`, in the order of [`ChunkGrid::columns`].
    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn<Self::Material>>;

    /// Starts to place entities on `chunk`. It depends on nothing but the chunk and the content.
    fn place(&self, chunk: ChunkCoord, columns: Vec<TerrainColumn<Self::Material>>) -> Self::Task;

    /// How `entity` is written in a save.
    fn save_entity(&self, entity: &Self::Entity) -> SavedEntity;

    /// The entity a save describes, or `None` when the game no longer has anything like it.
    fn restore_entity(&self, saved: &SavedEntity) -> Option<Self::Entity>;
}

/// A chunk placed in a single step.
#[derive(Clone, Debug)]
pub struct PlacedAtOnce<E, M = TerrainMaterial>(Option<PlacedChunk<E, M>>);

impl<E, M> PlacedAtOnce<E, M> {
    /// A task that hands over `columns` and `entities` in its first step.
    pub fn new(columns: Vec<TerrainColumn<M>>, entities: Vec<E>) -> Self {
        Self(Some(PlacedChunk { columns, entities }))
    }
}

impl<E: Send + 'static, M: Send + 'static> PlacementTask<E, M> for PlacedAtOnce<E, M> {
    fn step(&mut self) -> Option<PlacedChunk<E, M>> {
        self.0.take()
    }
}

/// The entity of a world that has none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoEntity {}

impl WorldEntity for NoEntity {
    fn cell(&self) -> WorldCoord {
        match *self {}
    }
}

/// A generator on its own is a world of bare terrain.
impl<M: Material + Send + 'static> WorldContent for TerrainGenerator<M> {
    type Material = M;
    type Entity = NoEntity;
    type Task = PlacedAtOnce<NoEntity, M>;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn<M>> {
        self.generate_chunk_with(grid, chunk)
    }

    fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn<M>>) -> Self::Task {
        PlacedAtOnce::new(columns, Vec::new())
    }

    fn save_entity(&self, entity: &NoEntity) -> SavedEntity {
        match *entity {}
    }

    fn restore_entity(&self, _: &SavedEntity) -> Option<NoEntity> {
        None
    }
}

#[cfg(test)]
#[path = "content.test.rs"]
mod tests;
