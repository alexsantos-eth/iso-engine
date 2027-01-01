use std::collections::HashMap;

use serde_json::Value;

use super::save::{SaveError, SaveFormat, SavedChunk, WorldSave};
use crate::grid::ChunkCoord;
use crate::terrain::TerrainMaterial;

/// Every chunk discovered in a game, including those no longer in memory as terrain.
#[derive(Clone, Debug)]
pub struct ChunkArchive<M = TerrainMaterial> {
    chunks: HashMap<ChunkCoord, SavedChunk<M>>,
}

impl<M> Default for ChunkArchive<M> {
    fn default() -> Self {
        Self {
            chunks: HashMap::new(),
        }
    }
}

impl<M: Clone> ChunkArchive<M> {
    /// An empty archive.
    pub fn new() -> Self {
        Self::default()
    }

    /// The archive of a save.
    pub fn restore(save: &WorldSave<M>) -> Self {
        let chunks = save.chunks.iter().cloned();
        Self {
            chunks: chunks.map(|chunk| (chunk.coord(), chunk)).collect(),
        }
    }

    /// Keeps `chunk`, instead of any older copy of it.
    pub fn put(&mut self, chunk: SavedChunk<M>) {
        self.chunks.insert(chunk.coord(), chunk);
    }

    /// A copy of the chunk at `(cx, cy)`, or `None` when it was never discovered.
    pub fn get(&self, cx: i32, cy: i32) -> Option<SavedChunk<M>> {
        self.chunks.get(&ChunkCoord { cx, cy }).cloned()
    }

    /// A copy of the chunk at `(cx, cy)`, made and kept the first time it is asked for.
    pub fn get_or_generate(
        &mut self,
        cx: i32,
        cy: i32,
        generate: impl FnOnce(i32, i32) -> SavedChunk<M>,
    ) -> Result<SavedChunk<M>, SaveError> {
        if let Some(existing) = self.get(cx, cy) {
            return Ok(existing);
        }
        let created = generate(cx, cy);
        if created.coord() != (ChunkCoord { cx, cy }) {
            return Err(SaveError::InvalidStructure {
                detail: format!(
                    "chunk ({cx},{cy}) was generated as ({},{})",
                    created.cx, created.cy
                ),
            });
        }
        self.put(created.clone());
        Ok(created)
    }

    /// Every chunk, row by row.
    pub fn chunks(&self) -> impl Iterator<Item = &SavedChunk<M>> {
        let mut chunks: Vec<_> = self.chunks.values().collect();
        chunks.sort_by_key(|chunk| (chunk.cy, chunk.cx));
        chunks.into_iter()
    }

    /// A save of the engine's own format.
    pub fn snapshot(&self, player: Value, systems: Value) -> WorldSave<M> {
        self.snapshot_with(SaveFormat::DEFAULT, player, systems)
    }

    /// A save of the game's own format. Its chunks are always in the same order.
    pub fn snapshot_with(&self, format: SaveFormat, player: Value, systems: Value) -> WorldSave<M> {
        format.save(self.chunks().cloned().collect(), player, systems)
    }
}

#[cfg(test)]
#[path = "archive.test.rs"]
mod tests;
