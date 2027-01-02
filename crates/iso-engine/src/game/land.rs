use std::collections::{HashMap, HashSet};

use iso_engine_core::actors::{Ground, Obstacle, column_of};
use iso_engine_core::building::level_ground;
use iso_engine_core::grid::{ChunkCoord, WorldCoord, WorldRect, chunks_around};
use iso_engine_core::maker::Dressing;
use iso_engine_core::projection::GridPoint;
use iso_engine_core::sound::columns_between;
use iso_engine_core::terrain::{Material, MaterialKind, TerrainColumn};
use iso_engine_core::water::{ShoreField, WaterCell};
use iso_engine_core::world::{
    ChunkArchive, ChunkManager, EditError, LoadReport, PlacedChunk, PlacementBudget, SavedChunk,
    WorldContent, WorldEntity, WorldSave,
};
use serde_json::Value;

use super::{LandConfig, Scenery};
use crate::shadows::{ShadowWorld, StandingSprite};

/// What the shore of a chunk was measured from: which chunks around it were there, and which were filled.
type ShoreState = u32;

/// How far from dry land the water of a chunk is.
struct Shore {
    measured_from: ShoreState,
    field: ShoreField,
    wet: bool,
}

/// The world of a game: made around the player, remembered when they leave and drawn by the engine.
pub struct Land<W: Scenery> {
    config: LandConfig,
    chunks: ChunkManager<W>,
    archive: ChunkArchive<W::Material>,
    touched: HashSet<ChunkCoord>,
    shores: HashMap<ChunkCoord, Shore>,
    changed: Vec<WorldRect>,
    dressing: Dressing,
}

impl<W: Scenery> Land<W> {
    /// A world made by `content`, with nothing of it in memory yet.
    pub fn new(content: W, config: LandConfig) -> Self {
        let mut chunks = ChunkManager::with_config(content, config.stream);
        if cfg!(target_arch = "wasm32") {
            chunks.set_placement_budget(Some(PlacementBudget {
                now_ms: || macroquad::time::get_time() * 1000.0,
                ms_per_tick: config.placing_ms,
            }));
        }
        Self {
            config,
            chunks,
            archive: ChunkArchive::default(),
            touched: HashSet::new(),
            shores: HashMap::new(),
            changed: Vec::new(),
            dressing: Dressing::default(),
        }
    }

    /// The chunks in memory.
    pub const fn chunks(&self) -> &ChunkManager<W> {
        &self.chunks
    }

    /// What makes the world.
    pub fn content(&self) -> &W {
        self.chunks.content()
    }

    /// The column at `cell`, or `None` if it is not in memory.
    pub fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn<W::Material>> {
        self.chunks.column_at(cell)
    }

    /// The first entity that covers `cell`.
    pub fn entity_at(&self, cell: WorldCoord) -> Option<&W::Entity> {
        self.near(cell).find(|entity| entity.covers(cell))
    }

    /// The entities anchored in the chunks that the square of `reach` cells around `cell` touches.
    pub fn entities_around(
        &self,
        cell: WorldCoord,
        reach: i32,
    ) -> impl Iterator<Item = &W::Entity> {
        let chunks = self.chunks.grid().chunks_in(around(cell, reach));
        let entities = chunks
            .into_iter()
            .filter_map(|chunk| self.chunks.entities(chunk));
        entities.flatten()
    }

    /// The level something on `cells` would stand at, if they are dry, on one level and free.
    pub fn room_for(&self, cells: &[WorldCoord]) -> Option<i32> {
        let level = level_ground(cells, |cell| self.column_at(cell))?;
        let is_free = cells.iter().all(|&cell| self.entity_at(cell).is_none());
        is_free.then_some(level)
    }

    /// The entities that may cover `cell`.
    fn near(&self, cell: WorldCoord) -> impl Iterator<Item = &W::Entity> {
        self.entities_around(cell, self.config.entity_reach)
    }

    /// Puts `entity` on the world; says whether its chunk was there to take it.
    pub fn put(&mut self, entity: W::Entity) -> bool {
        let cell = entity.cell();
        self.chunks.settle_chunk(self.chunks.grid().chunk_of(cell));
        let taken = self.chunks.put_entity(entity);
        if taken {
            self.touch(cell);
        }
        taken
    }

    /// Takes away the entity that covers `cell`.
    pub fn take(&mut self, cell: WorldCoord) -> Option<W::Entity> {
        let anchor = self.entity_at(cell)?.cell();
        let taken = self.chunks.remove_entity_at(anchor)?;
        self.touch(anchor);
        Some(taken)
    }

    /// Changes the ground at `cell`.
    pub fn edit(
        &mut self,
        cell: WorldCoord,
        elevation: i32,
        surface: W::Material,
    ) -> Result<(), EditError> {
        self.chunks.settle_chunk(self.chunks.grid().chunk_of(cell));
        self.chunks.edit_column(cell, elevation, surface)?;
        self.forget_shores(self.chunks.grid().chunk_of(cell));
        self.touch(cell);
        Ok(())
    }

    /// Puts back a whole chunk; says whether it was there to take it.
    pub fn put_back(
        &mut self,
        chunk: ChunkCoord,
        contents: PlacedChunk<W::Entity, W::Material>,
    ) -> bool {
        if !self.chunks.terrain().is_discovered(chunk) {
            return false;
        }
        self.chunks.load_columns(chunk, contents.columns);
        self.chunks.set_entities(chunk, contents.entities);
        self.forget_shores(chunk);
        self.touched.insert(chunk);
        let (rect, reach) = (self.chunks.grid().rect(chunk), self.config.shadow_reach);
        self.changed.push(WorldRect {
            min_x: rect.min_x - reach,
            min_y: rect.min_y - reach,
            max_x: rect.max_x + reach,
            max_y: rect.max_y + reach,
        });
        true
    }

    /// The colours and tops chosen by hand. [`save`](Self::save) leaves them out, for the game to keep.
    pub const fn dressing(&self) -> &Dressing {
        &self.dressing
    }

    /// The same, to change them or to put back saved ones.
    pub const fn dressing_mut(&mut self) -> &mut Dressing {
        &mut self.dressing
    }

    /// Takes note of a change at `cell`: its chunk is to be kept, and its shadows made again.
    fn touch(&mut self, cell: WorldCoord) {
        self.touched.insert(self.chunks.grid().chunk_of(cell));
        self.changed.push(around(cell, self.config.shadow_reach));
    }

    /// Makes everything around `cell` at once. Do it before looking for a place to start at.
    pub fn make_around(&mut self, cell: WorldCoord) {
        let home = self.chunks.grid().chunk_of(cell);
        let needed = chunks_around(home, self.chunks.radii().load);
        for _ in 0..needed.len() {
            self.follow(cell);
        }
        self.chunks.settle();
    }

    /// Whether everything around `cell` is made, with what stands on it.
    pub fn is_made_around(&self, cell: WorldCoord) -> bool {
        let home = self.chunks.grid().chunk_of(cell);
        let needed = chunks_around(home, self.chunks.radii().load);
        needed
            .into_iter()
            .all(|chunk| self.chunks.entities(chunk).is_some())
    }

    /// Waits for everything that is being placed.
    pub(super) fn settle(&mut self) {
        self.chunks.settle();
    }

    /// Makes what is missing around `cell`, a little per frame, and lets go of what was left behind.
    pub fn follow(&mut self, cell: WorldCoord) {
        let home = self.chunks.grid().chunk_of(cell);
        if self.chunks.focus() != [home] {
            self.chunks.set_focus(&[home]);
        }
        for chunk in self.chunks.tick() {
            self.remember(chunk);
        }
        if let Some(far) = self.chunks.next_unload_candidate()
            && let Some(saved) = self.chunks.unload_chunk(far)
        {
            if self.touched.contains(&far) {
                self.archive.put(saved);
            }
            self.shores.remove(&far);
        }
    }

    /// Puts back what the archive has of a chunk that was just made again.
    fn remember(&mut self, chunk: ChunkCoord) {
        let Some(saved) = self.archive.get(chunk.cx, chunk.cy) else {
            return;
        };
        let mut only = ChunkArchive::default();
        only.put(saved);
        self.chunks
            .load_from_save(&only.snapshot(Value::Null, Value::Null));
        self.forget_shores(chunk);
    }

    /// Every chunk that was changed, with a value of the game for its player and another for its systems.
    pub fn save(&mut self, player: Value, systems: Value) -> WorldSave<W::Material> {
        for &chunk in &self.touched {
            if let Some(saved) = self.chunks.save_chunk(chunk) {
                self.archive.put(saved);
            }
        }
        self.archive.snapshot(player, systems)
    }

    /// Goes back to a saved world. What changed in memory and is not in it is made again.
    pub fn load(&mut self, save: &WorldSave<W::Material>) -> LoadReport {
        self.archive = ChunkArchive::restore(save);
        let saved = save.chunks.iter().map(SavedChunk::coord).collect();
        for chunk in std::mem::replace(&mut self.touched, saved) {
            if !self.touched.contains(&chunk) {
                let _ = self.chunks.unload_chunk(chunk);
                self.forget_shores(chunk);
            }
        }
        let here = self.chunks.terrain().discovered_chunks();
        let mut only = ChunkArchive::default();
        for chunk in here {
            self.forget_shores(chunk);
            self.changed.push(self.chunks.grid().rect(chunk));
            if let Some(saved) = self.archive.get(chunk.cx, chunk.cy) {
                only.put(saved);
            }
        }
        self.chunks
            .load_from_save(&only.snapshot(Value::Null, Value::Null))
    }

    /// The places whose shadows have to be made again, since the last time this was asked.
    pub(super) fn changes(&mut self) -> Vec<WorldRect> {
        std::mem::take(&mut self.changed)
    }

    /// Measures again the shore of the `shown` chunks that changed, or whose neighbours did.
    pub(super) fn measure_shores(&mut self, shown: &[ChunkCoord]) {
        for &chunk in shown {
            let state = self.shore_state(chunk);
            if self
                .shores
                .get(&chunk)
                .is_some_and(|shore| shore.measured_from == state)
            {
                continue;
            }
            let rect = self.chunks.grid().rect(chunk);
            let reach = self.config.shore.reach.ceil() as i32 + 1;
            let open = |x, y| self.column_at(WorldCoord { x, y }).is_none_or(is_liquid);
            let field = ShoreField::with_config(
                self.config.shore,
                (rect.min_x - reach, rect.min_y - reach),
                (rect.max_x + reach, rect.max_y + reach),
                open,
            );
            let columns = self.chunks.terrain().chunk(chunk).unwrap_or_default();
            let shore = Shore {
                measured_from: state,
                field,
                wet: columns.iter().copied().any(is_liquid),
            };
            self.shores.insert(chunk, shore);
        }
    }

    /// Forgets the shores that the ground of `chunk` has to do with.
    fn forget_shores(&mut self, chunk: ChunkCoord) {
        for near in chunks_around(chunk, 1) {
            self.shores.remove(&near);
        }
    }

    fn shore_state(&self, chunk: ChunkCoord) -> ShoreState {
        chunks_around(chunk, 1).iter().fold(0, |bits, &chunk| {
            let there = self.chunks.terrain().is_discovered(chunk);
            let filled = self.chunks.entities(chunk).is_some();
            bits << 2 | u32::from(there) << 1 | u32::from(filled)
        })
    }

    /// Columns from `from` to the middle of the nearest one that `is`, no more than `reach` away.
    pub fn nearest(
        &self,
        from: GridPoint,
        reach: f64,
        is: impl Fn(TerrainColumn<W::Material>) -> bool,
    ) -> Option<f64> {
        let home = column_of(from);
        let mut best = f64::INFINITY;
        for ring in 0..=reach.ceil() as i32 {
            if f64::from(ring) - 0.5 > best {
                break;
            }
            for cell in ring_around(home, ring) {
                if self.column_at(cell).is_some_and(&is) {
                    let (x, y) = (f64::from(cell.x), f64::from(cell.y));
                    best = best.min(columns_between(from, GridPoint { x, y }));
                }
            }
        }
        (best <= reach).then_some(best)
    }

    /// Whether anything standing in `chunk` may have water by it.
    pub(super) fn is_by_water(&self, chunk: ChunkCoord) -> bool {
        let mut shores = chunks_around(chunk, 1)
            .into_iter()
            .filter_map(|chunk| self.shores.get(&chunk));
        shores.any(|shore| shore.wet)
    }

    /// The water on `cell`, or `None` if it is dry.
    pub fn water_at(&self, cell: WorldCoord) -> Option<WaterCell> {
        let column = self.column_at(cell).filter(|column| is_liquid(*column))?;
        let shore = self.shores.get(&self.chunks.grid().chunk_of(cell))?;
        Some(WaterCell {
            level: f64::from(column.elevation),
            elevation: f64::from(column.elevation),
            shore: shore.field.corners(cell.x, cell.y),
        })
    }
}

/// The cells `ring` cells away from `cell`, in a square.
fn ring_around(cell: WorldCoord, ring: i32) -> impl Iterator<Item = WorldCoord> {
    let sides = (-ring..ring.max(1)).flat_map(move |along| {
        let turns = [
            (along, -ring),
            (ring, along),
            (-along, ring),
            (-ring, -along),
        ];
        turns.into_iter().take(if ring == 0 { 1 } else { 4 })
    });
    sides.map(move |(x, y)| WorldCoord {
        x: cell.x.saturating_add(x),
        y: cell.y.saturating_add(y),
    })
}

/// The cells up to `reach` from `cell`.
fn around(cell: WorldCoord, reach: i32) -> WorldRect {
    WorldRect {
        min_x: cell.x.saturating_sub(reach),
        min_y: cell.y.saturating_sub(reach),
        max_x: cell.x.saturating_add(reach),
        max_y: cell.y.saturating_add(reach),
    }
}

fn is_liquid<M: Material>(column: TerrainColumn<M>) -> bool {
    column.surface.kind() == MaterialKind::Liquid
}

impl<W: Scenery> Ground<W::Material> for Land<W> {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn<W::Material>> {
        self.chunks.column_at(WorldCoord { x, y })
    }

    fn obstacles_at(&self, x: i32, y: i32) -> Vec<Obstacle> {
        let cell = WorldCoord { x, y };
        self.near(cell)
            .filter(|entity| entity.covers(cell))
            .filter_map(|entity| self.content().obstacle(entity, cell))
            .collect()
    }

    fn is_made(&self, cell: WorldCoord) -> bool {
        let chunk = self.chunks.grid().chunk_of(cell);
        self.chunks.entities(chunk).is_some()
    }
}

impl<W: Scenery> ShadowWorld for Land<W> {
    type Material = <W as WorldContent>::Material;

    fn columns(&self, chunk: ChunkCoord) -> Option<&[TerrainColumn<W::Material>]> {
        self.chunks.entities(chunk)?;
        self.chunks.terrain().chunk(chunk)
    }

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn<W::Material>> {
        self.chunks.column_at(cell)
    }

    fn standing(&self, chunk: ChunkCoord) -> impl Iterator<Item = StandingSprite<'_>> {
        let entities = self.chunks.entities(chunk).unwrap_or_default();
        entities.iter().map(|entity| self.standing_of(entity))
    }
}

impl<W: Scenery> Land<W> {
    /// How `entity` stands on its ground.
    pub(super) fn standing_of<'a>(&'a self, entity: &'a W::Entity) -> StandingSprite<'a> {
        let cell = entity.cell();
        let level = self.column_at(cell).map_or(0, |column| column.elevation);
        StandingSprite {
            source: self.content().source(entity),
            cell,
            footprint: self.content().footprint(entity),
            elevation: f64::from(level),
        }
    }
}

#[cfg(test)]
#[path = "land.test.rs"]
mod tests;
