use std::collections::{BTreeSet, HashMap};

use super::config::{ChunkRadii, PlacementBudget, StreamConfig};
use super::content::{WorldContent, WorldEntity};
use super::job::{Outcome, PlacementJob};
use super::save::{SavedChunk, SavedColumn, WorldSave};
use super::stream::StreamTargets;
use super::terrain_world::{EditError, TerrainWorld};
use crate::grid::{ChunkCoord, ChunkGrid, WorldCoord};
use crate::terrain::TerrainColumn;

type Job<C> = PlacementJob<
    <C as WorldContent>::Task,
    <C as WorldContent>::Entity,
    <C as WorldContent>::Material,
>;

/// What a save held that this world could not take.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LoadReport {
    /// Blueprints the game does not have, sorted; their entities were left out.
    pub unknown_blueprints: Vec<String>,
    /// Chunks with a column of no blocks; they were left out and will be made again.
    pub damaged_chunks: Vec<ChunkCoord>,
}

/// Makes the chunks around the player, shows them, and lets go of those left behind.
pub struct ChunkManager<C: WorldContent> {
    content: C,
    config: StreamConfig,
    targets: StreamTargets,
    budget: Option<PlacementBudget>,
    world: TerrainWorld<C::Material>,
    entities: HashMap<ChunkCoord, Vec<C::Entity>>,
    jobs: Vec<Job<C>>,
    failed: Vec<ChunkCoord>,
    revision: u64,
}

impl<C: WorldContent> ChunkManager<C> {
    /// An empty world, streamed with the engine's own values.
    pub fn new(content: C) -> Self {
        Self::with_config(content, StreamConfig::DEFAULT)
    }

    /// An empty world, streamed as `config` says.
    pub fn with_config(content: C, config: StreamConfig) -> Self {
        Self {
            content,
            config,
            targets: StreamTargets::new(config.radii),
            budget: None,
            world: TerrainWorld::new(config.grid),
            entities: HashMap::new(),
            jobs: Vec::new(),
            failed: Vec::new(),
            revision: 0,
        }
    }

    /// What the world is filled with.
    pub fn content(&self) -> &C {
        &self.content
    }

    /// What the world is filled with, to change it; chunks made before keep what they have.
    pub fn content_mut(&mut self) -> &mut C {
        &mut self.content
    }

    /// The chunks the world is made of.
    pub fn grid(&self) -> ChunkGrid {
        self.config.grid
    }

    /// The radii in use, normalized.
    pub fn radii(&self) -> ChunkRadii {
        self.targets.radii()
    }

    /// Places entities on this thread within a budget, or with `None` on threads of their own.
    pub fn set_placement_budget(&mut self, budget: Option<PlacementBudget>) {
        self.budget = budget;
    }

    /// Moves the chunks the world is streamed around: usually the one the player or the camera is in.
    pub fn set_focus(&mut self, focus: &[ChunkCoord]) {
        self.targets.set_focus(focus);
    }

    /// The chunks the world is streamed around.
    pub fn focus(&self) -> &[ChunkCoord] {
        self.targets.focus()
    }

    /// Advances one frame, and returns the chunks discovered in it. Their entities may come some ticks later.
    pub fn tick(&mut self) -> Vec<ChunkCoord> {
        self.advance_jobs();
        let discovered = self.discover();
        self.show();
        self.hide();
        discovered
    }

    /// Makes the terrain of the nearest missing chunks and starts to place their entities.
    fn discover(&mut self) -> Vec<ChunkCoord> {
        let missing: Vec<ChunkCoord> = self
            .targets
            .ahead()
            .iter()
            .copied()
            .filter(|&coord| !self.world.is_discovered(coord))
            .take(self.config.discovered_per_tick)
            .collect();
        for &coord in &missing {
            let columns = self.content.terrain(self.config.grid, coord);
            self.world.discover_chunk(coord, || columns.clone());
            let task = self.content.place(coord, columns);
            self.jobs.push(match self.budget {
                Some(_) => PlacementJob::stepped(coord, task),
                None => PlacementJob::spawned(coord, task),
            });
        }
        missing
    }

    /// Shows the nearest discovered chunks that are needed.
    fn show(&mut self) {
        let mut left = self.config.shown_per_tick;
        for &coord in self.targets.needed() {
            if left == 0 {
                break;
            }
            if !self.world.is_visible(coord) && self.world.show_chunk(coord) {
                left -= 1;
            }
        }
    }

    /// Hides chunks that are out of reach.
    fn hide(&mut self) {
        let far = self
            .world
            .visible_chunks()
            .into_iter()
            .filter(|&coord| !self.targets.keeps(coord))
            .take(self.config.hidden_per_tick);
        for coord in far {
            self.world.hide_chunk(coord);
        }
    }

    /// Runs the jobs that need this thread and applies those that are ready, in the order they started.
    fn advance_jobs(&mut self) {
        let started = self.budget.map(|budget| (budget.now_ms)());
        let mut spent = false;
        for mut job in std::mem::take(&mut self.jobs) {
            match (self.budget, started) {
                (Some(budget), Some(started)) if !spent => {
                    let mut out_of_time = || (budget.now_ms)() - started >= budget.ms_per_tick;
                    job.advance(&mut out_of_time);
                    spent = out_of_time();
                }
                (Some(_), _) => {}
                (None, _) => job.advance(&mut || false),
            }
            if job.is_finished() {
                self.apply(job.coord, job.wait());
            } else {
                self.jobs.push(job);
            }
        }
    }

    /// Finishes every placement that has started.
    pub fn settle(&mut self) {
        for job in std::mem::take(&mut self.jobs) {
            self.apply(job.coord, job.wait());
        }
    }

    /// Finishes the placement of one chunk, if it has started.
    pub fn settle_chunk(&mut self, coord: ChunkCoord) {
        if let Some(at) = self.jobs.iter().position(|job| job.coord == coord) {
            let job = self.jobs.remove(at);
            self.apply(coord, job.wait());
        }
    }

    /// Hands a placed chunk to the world, unless it has gone or has entities from somewhere else.
    fn apply(&mut self, coord: ChunkCoord, outcome: Outcome<C::Entity, C::Material>) {
        let Ok(placed) = outcome else {
            self.failed.push(coord);
            return;
        };
        if self.entities.contains_key(&coord) {
            return;
        }
        if self.world.replace_columns(coord, placed.columns) {
            self.entities.insert(coord, placed.entities);
        }
    }

    /// Chunks whose placement panicked: they keep their terrain and have no entities.
    pub fn failed_chunks(&self) -> &[ChunkCoord] {
        &self.failed
    }

    /// The terrain, with the chunks that are discovered and shown.
    pub fn terrain(&self) -> &TerrainWorld<C::Material> {
        &self.world
    }

    /// The column at `coord`, or `None` when its chunk has not been discovered.
    pub fn column_at(&self, coord: WorldCoord) -> Option<TerrainColumn<C::Material>> {
        self.world.column_at(coord).copied()
    }

    /// The entities of a chunk, or `None` while they are not placed.
    pub fn entities(&self, coord: ChunkCoord) -> Option<&[C::Entity]> {
        self.entities.get(&coord).map(Vec::as_slice)
    }

    /// Goes up with each edit: a column or an entity changed by hand, not by streaming.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Puts in a chunk made by hand, without entities, and shows it.
    pub fn load_columns(&mut self, coord: ChunkCoord, columns: Vec<TerrainColumn<C::Material>>) {
        self.revision += 1;
        self.settle_chunk(coord);
        self.world.load_chunk(coord, columns);
        self.entities.insert(coord, Vec::new());
    }

    /// Changes a discovered column, as [`TerrainWorld::edit_column`] does.
    pub fn edit_column(
        &mut self,
        coord: WorldCoord,
        elevation: i32,
        surface: C::Material,
    ) -> Result<(), EditError> {
        self.revision += 1;
        self.world.edit_column(coord, elevation, surface)
    }

    /// Puts `entity` on its chunk; says whether that chunk was there to take it.
    pub fn put_entity(&mut self, entity: C::Entity) -> bool {
        let coord = self.config.grid.chunk_of(entity.cell());
        if !self.world.is_discovered(coord) {
            return false;
        }
        self.revision += 1;
        self.entities.entry(coord).or_default().push(entity);
        true
    }

    /// Changes all the entities of a discovered chunk; says whether that chunk was there.
    pub fn set_entities(&mut self, coord: ChunkCoord, entities: Vec<C::Entity>) -> bool {
        if !self.world.is_discovered(coord) {
            return false;
        }
        self.revision += 1;
        self.entities.insert(coord, entities);
        true
    }

    /// Takes away the first entity that stands on `cell`, among those anchored to the same chunk.
    pub fn remove_entity_at(&mut self, cell: WorldCoord) -> Option<C::Entity> {
        let coord = self.config.grid.chunk_of(cell);
        let entities = self.entities.get_mut(&coord)?;
        self.revision += 1;
        let at = entities.iter().position(|entity| entity.covers(cell))?;
        Some(entities.remove(at))
    }

    /// Discovered chunks too far from every focus to keep, the farthest first.
    pub fn unload_candidates(&self) -> Vec<ChunkCoord> {
        let mut far: Vec<ChunkCoord> = self.far_chunks().collect();
        far.sort_by_key(|&coord| self.targets.unload_order(coord));
        far
    }

    /// The first of [`Self::unload_candidates`], without building the list.
    pub fn next_unload_candidate(&self) -> Option<ChunkCoord> {
        self.far_chunks()
            .min_by_key(|&coord| self.targets.unload_order(coord))
    }

    /// Discovered chunks no focus keeps, in no particular order.
    fn far_chunks(&self) -> impl Iterator<Item = ChunkCoord> + '_ {
        self.world
            .discovered_chunks_unordered()
            .filter(|&coord| !self.targets.keeps(coord))
    }

    /// Takes a chunk out of memory and hands over its save.
    #[must_use = "the returned chunk is the only copy left; store it or its edits are lost"]
    pub fn unload_chunk(&mut self, coord: ChunkCoord) -> Option<SavedChunk<C::Material>> {
        self.settle_chunk(coord);
        let saved = self.save_chunk(coord)?;
        self.world.unload_chunk(coord);
        self.entities.remove(&coord);
        Some(saved)
    }

    /// The save of a discovered chunk.
    pub fn save_chunk(&self, coord: ChunkCoord) -> Option<SavedChunk<C::Material>> {
        let columns = self.world.chunk(coord)?;
        let entities = self.entities(coord).unwrap_or_default();
        Some(SavedChunk {
            cx: coord.cx,
            cy: coord.cy,
            columns: columns.iter().map(SavedColumn::from).collect(),
            entities: entities
                .iter()
                .map(|entity| self.content.save_entity(entity))
                .collect(),
            changes: serde_json::json!({}),
        })
    }

    /// The save of every discovered chunk, row by row, once their entities are placed.
    pub fn save_all(&mut self) -> Vec<SavedChunk<C::Material>> {
        self.settle();
        let mut coords = self.world.discovered_chunks();
        coords.sort_by_key(|coord| (coord.cy, coord.cx));
        coords
            .into_iter()
            .filter_map(|coord| self.save_chunk(coord))
            .collect()
    }

    /// Puts in the chunks of a save, over whatever was there, and says what it could not take.
    pub fn load_from_save(&mut self, save: &WorldSave<C::Material>) -> LoadReport {
        let mut unknown = BTreeSet::new();
        let mut damaged_chunks = Vec::new();
        for chunk in &save.chunks {
            let coord = chunk.coord();
            let columns: Option<Vec<_>> = chunk.columns.iter().map(SavedColumn::top).collect();
            let Some(columns) = columns else {
                damaged_chunks.push(coord);
                continue;
            };
            let mut entities = Vec::with_capacity(chunk.entities.len());
            for saved in &chunk.entities {
                match self.content.restore_entity(saved) {
                    Some(entity) => entities.push(entity),
                    None => drop(unknown.insert(saved.blueprint_id.clone())),
                }
            }
            self.world.load_chunk(coord, columns);
            self.entities.insert(coord, entities);
        }
        LoadReport {
            unknown_blueprints: unknown.into_iter().collect(),
            damaged_chunks,
        }
    }
}

#[cfg(test)]
#[path = "manager.test.rs"]
mod tests;
