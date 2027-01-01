use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use iso_engine_core::grid::{ChunkCoord, WorldCoord, WorldRect};
use iso_engine_core::lighting::{
    BoxMetrics, MapArea, MapPatch, PhaseLight, ShadeGrid, ShadowCaster, ShadowMap, ShadowPoint,
    ShadowReceiver, ShadowVolumes, chunk_map_area_with, patch_of_with,
};
use macroquad::prelude::{Texture2D, get_time};

use super::atlas::ShadowAtlas;
use super::casters::{Shapes, lattice_of};
use super::config::eased;
use super::fire::{FirePatch, FireShadows};
use super::job::{ChunkJob, ChunkShades, PatchJob, Progress};
use super::slots::AtlasLayout;
use super::sun::Sun;
use super::{BakedShadowConfig, FireCaster, FireSource, ShadowWorld, SilhouetteMasks};
use crate::sprites::ShadeLattice;

/// A chunk with its shadows.
pub(super) struct Baked {
    pub(super) shades: ChunkShades,
    /// Which of the chunks around it were loaded when it was baked.
    against: u16,
    /// Seconds its shadows have been easing in.
    age: f32,
}

/// The shadows of the chunks on screen, baked a little each frame and kept until something changes.
pub struct BakedShadows {
    pub(super) config: BakedShadowConfig,
    sun: Sun,
    pub(super) chunks: HashMap<ChunkCoord, Baked>,
    pub(super) atlas: ShadowAtlas,
    /// The map being laid. It is large, and only one chunk is baked at a time.
    map: ShadowMap,
    job: Option<ChunkJob>,
    /// Parts of maps to bake again because something left the world.
    stale: VecDeque<MapPatch>,
    /// The map of the patch being laid.
    patch_map: ShadowMap,
    patch: Option<PatchJob>,
    /// Whether the sun has moved and the chunks are still being baked for it.
    rebaking: bool,
    fire: FireShadows,
    pub(super) fire_patches: Vec<FirePatch>,
}

impl BakedShadows {
    /// Shadows of the engine's look for sprites of `metrics`. It needs the window to be open.
    pub fn new(
        masks: SilhouetteMasks,
        volumes: ShadowVolumes,
        metrics: BoxMetrics,
        light: PhaseLight,
    ) -> Self {
        Self::with_config(BakedShadowConfig::DEFAULT, masks, volumes, metrics, light)
    }

    /// Shadows as `config` describes them.
    pub fn with_config(
        config: BakedShadowConfig,
        masks: SilhouetteMasks,
        volumes: ShadowVolumes,
        metrics: BoxMetrics,
        light: PhaseLight,
    ) -> Self {
        let layout = AtlasLayout::new(config);
        let blank = |area| ShadowMap::new(area, config.pixels_per_tile);
        let shapes = Shapes {
            masks,
            volumes,
            metrics,
        };
        Self {
            config,
            sun: Sun::new(config, shapes, light),
            chunks: HashMap::new(),
            atlas: ShadowAtlas::new(layout),
            map: blank(chunk_map_area_with(
                config.grid,
                ChunkCoord { cx: 0, cy: 0 },
                config.margin,
            )),
            job: None,
            stale: VecDeque::new(),
            patch_map: blank(MapArea::around(0, 0, 0, 0)),
            patch: None,
            rebaking: false,
            fire: FireShadows::new(config.fire, layout.fire_slots()),
            fire_patches: Vec::new(),
        }
    }

    /// The texture with every shadow, for [`SceneMaterial::load`](crate::scene::SceneMaterial::load).
    pub fn texture(&self) -> &Texture2D {
        self.atlas.texture()
    }

    /// The light the shadows are baked for.
    pub fn light(&self) -> PhaseLight {
        self.sun.light()
    }

    /// Whether this light casts any shadow. Nothing is baked while it does not.
    pub fn casts(&self) -> bool {
        self.light().opacity() > 0.0
    }

    /// Moves the sun. Every chunk is baked again, and its shadows ease in.
    pub fn set_light(&mut self, light: PhaseLight) {
        if self.light() == light {
            return;
        }
        self.sun.move_to(light);
        self.rebaking = true;
        self.stale.clear();
        self.patch = None;
        if let Some(job) = self.job.take() {
            self.atlas.release(job.chunk);
        }
        for (chunk, _) in self.chunks.drain() {
            self.atlas.release(chunk);
        }
    }

    /// Bakes `chunk` again from nothing, after something was added to it.
    pub fn forget(&mut self, chunk: ChunkCoord) {
        self.stale.retain(|patch| patch.coord != chunk);
        self.patch.take_if(|job| job.patch.coord == chunk);
        self.job.take_if(|job| job.chunk == chunk);
        self.drop_chunk(chunk);
    }

    /// Takes the shadow of something that left `world` off the cells of `area`, without baking whole chunks.
    pub fn erase<W: ShadowWorld>(&mut self, world: &W, area: WorldRect) {
        let margin = self.config.margin;
        let reach = WorldRect {
            min_x: area.min_x - margin,
            min_y: area.min_y - margin,
            max_x: area.max_x + margin,
            max_y: area.max_y + margin,
        };
        for chunk in self.config.grid.chunks_in(reach) {
            self.job.take_if(|job| job.chunk == chunk);
            let Some(baked) = self.chunks.get_mut(&chunk) else {
                continue;
            };
            baked.shades.casters = self.sun.casters_in(world, chunk);
            if self.atlas.holds(chunk) {
                let patch = patch_of_with(self.config.grid, chunk, area, margin);
                self.stale.extend(patch);
            }
        }
    }

    /// Brings the shadows of the `shown` chunks up to date, within the budget of a frame. Call it every frame.
    pub fn update<W: ShadowWorld>(&mut self, world: &W, shown: &[ChunkCoord], dt_seconds: f32) {
        let gone: Vec<ChunkCoord> = self
            .chunks
            .keys()
            .copied()
            .filter(|chunk| !world.is_loaded(*chunk))
            .collect();
        for chunk in gone {
            self.drop_chunk(chunk);
        }
        for baked in self.chunks.values_mut() {
            baked.age = (baked.age + dt_seconds.max(0.0)).min(self.config.fade_seconds);
        }
        let shown = self.that_fit(shown);
        for chunk in shown {
            self.atlas.touch(*chunk);
        }
        if !self.casts() {
            return;
        }
        self.job.take_if(|job| {
            !world.is_loaded(job.chunk) || neighbours(world, job.chunk) != job.against
        });
        let until = get_time() + self.config.budget_ms / 1000.0;
        while self.patch.is_some() || self.start_patch(world) {
            self.advance_patch(world);
            if get_time() >= until {
                return;
            }
        }
        while self.job.is_some() || self.start_job(world, shown) {
            self.advance_job(world);
            if get_time() >= until {
                return;
            }
        }
        self.rebaking = false;
    }

    /// Whether the `shown` chunks have all their shadows, fully eased in.
    pub fn settled<W: ShadowWorld>(&self, world: &W, shown: &[ChunkCoord]) -> bool {
        let shown = self.that_fit(shown);
        !self.casts()
            || (self.job.is_none()
                && self.patch.is_none()
                && self.stale.is_empty()
                && self.next_to_bake(world, shown).is_none()
                && shown.iter().all(|chunk| self.fade_of(*chunk) >= 1.0))
    }

    /// How far in the shadows of `chunk` are, from 0 when they are baked to 1.
    pub fn fade_of(&self, chunk: ChunkCoord) -> f32 {
        self.chunks
            .get(&chunk)
            .map_or(0.0, |baked| eased(baked.age, self.config.fade_seconds))
    }

    /// The shadows on what stands on `cell` of `chunk`, to draw it with.
    pub fn shade_on(&self, chunk: ChunkCoord, cell: WorldCoord) -> Option<Rc<ShadeLattice>> {
        let grid = self.chunks.get(&chunk)?.shades.standing.get(&cell)?;
        lattice_of(grid, self.fade_of(chunk))
    }

    /// The shadows on the stairs of `cell` of `chunk`.
    pub fn shade_on_stairs(&self, chunk: ChunkCoord, cell: WorldCoord) -> Option<Rc<ShadeLattice>> {
        let grid = self.chunks.get(&chunk)?.shades.stairs.get(&cell)?;
        lattice_of(grid, self.fade_of(chunk))
    }

    /// The shadows on something that moves, worked out now.
    pub fn shade_moving<W: ShadowWorld>(
        &self,
        world: &W,
        receiver: &ShadowReceiver,
    ) -> Option<Rc<ShadeLattice>> {
        let cell = cell_of(receiver.foot);
        let home = self.config.grid.chunk_of(cell);
        let fade = self.fade_of(home);
        if fade <= 0.0 {
            return None;
        }
        let area = MapArea {
            min_x: cell.x,
            min_y: cell.y,
            max_x: cell.x,
            max_y: cell.y,
        };
        let heights = self.sun.heights(world, area);
        let casters = self.baked_casters(home);
        let grid: ShadeGrid =
            self.sun
                .shade(receiver, &casters, &heights, self.config.moving_parts)?;
        lattice_of(&grid, fade)
    }

    /// How dark the shadows already make each of `points`, which are near each other, from 0 to 1.
    pub fn darkness_at<W: ShadowWorld>(&self, world: &W, points: &[ShadowPoint]) -> Vec<f32> {
        let Some(first) = points.first() else {
            return Vec::new();
        };
        let (mut low, mut high) = ((first.x, first.y), (first.x, first.y));
        for point in points {
            low = (low.0.min(point.x), low.1.min(point.y));
            high = (high.0.max(point.x), high.1.max(point.y));
        }
        let (low, high) = (cell_of(low), cell_of(high));
        let area = MapArea {
            min_x: low.x,
            min_y: low.y,
            max_x: high.x,
            max_y: high.y,
        };
        let heights = self.sun.heights(world, area);
        let home = self.config.grid.chunk_of(cell_of((first.x, first.y)));
        let casters = self.baked_casters(home);
        let opacity = self.light().opacity();
        points
            .iter()
            .map(|point| {
                let cover = self.sun.cover(*point, &casters, &heights);
                (cover.clamp(0.0, 1.0) * opacity) as f32
            })
            .collect()
    }

    /// The volume of the artwork called `source`, for a [`FireCaster`].
    pub fn volume_of(&self, source: &str) -> Option<u32> {
        self.sun.shapes.volumes.index_of(source)
    }

    /// Plans the shadows `fires` throw on this frame; those of the `casters` nearest to a fire are kept.
    pub fn plan_fires(&mut self, casters: &[FireCaster], fires: &[FireSource], dt_seconds: f32) {
        let shapes = &self.sun.shapes;
        let (patches, writes) =
            self.fire
                .plan(casters, fires, &shapes.volumes, shapes.metrics, dt_seconds);
        for write in writes {
            self.atlas.put_fire(write.slot, &write.stamp);
        }
        self.fire_patches = patches;
    }

    /// As many of the `shown` chunks as the atlas has room for. Baking more would never end.
    fn that_fit<'a>(&self, shown: &'a [ChunkCoord]) -> &'a [ChunkCoord] {
        &shown[..shown.len().min(self.atlas.layout.slots())]
    }

    fn drop_chunk(&mut self, chunk: ChunkCoord) {
        self.chunks.remove(&chunk);
        self.atlas.release(chunk);
    }

    /// What casts in the baked chunks in and around `home`.
    fn baked_casters(&self, home: ChunkCoord) -> Vec<ShadowCaster> {
        around(home)
            .iter()
            .filter_map(|chunk| self.chunks.get(chunk))
            .flat_map(|baked| baked.shades.casters.iter().copied())
            .collect()
    }

    /// Starts the next patch whose chunk still has a map.
    fn start_patch<W: ShadowWorld>(&mut self, world: &W) -> bool {
        while let Some(patch) = self.stale.pop_front() {
            if !self.chunks.contains_key(&patch.coord) || !self.atlas.holds(patch.coord) {
                continue;
            }
            let casters = around(patch.coord)
                .iter()
                .flat_map(|chunk| self.sun.casters_in(world, *chunk))
                .collect();
            let with = (self.config, &self.sun, world);
            self.patch = Some(PatchJob::start(with, patch, casters, &mut self.patch_map));
            return true;
        }
        false
    }

    fn advance_patch<W: ShadowWorld>(&mut self, world: &W) {
        let Some(mut job) = self.patch.take() else {
            return;
        };
        if job.advance(&self.sun, &mut self.patch_map) {
            self.patch = Some(job);
        } else if let Some(baked) = self.chunks.get_mut(&job.patch.coord) {
            let with = (self.config, world);
            job.finish(with, &self.patch_map, &mut self.atlas, &mut baked.shades);
        }
    }

    /// Starts to bake the chunk that needs it most, if any does.
    fn start_job<W: ShadowWorld>(&mut self, world: &W, shown: &[ChunkCoord]) -> bool {
        let Some(chunk) = self.next_to_bake(world, shown) else {
            return false;
        };
        let own = self.sun.casters_in(world, chunk);
        let mut others = Vec::new();
        for other in around(chunk).into_iter().filter(|other| *other != chunk) {
            match self.chunks.get(&other) {
                Some(baked) => others.extend_from_slice(&baked.shades.casters),
                None => others.extend(self.sun.casters_in(world, other)),
            }
        }
        self.job = Some(ChunkJob::start(
            (self.config, &self.sun, world),
            (chunk, neighbours(world, chunk)),
            (own, others),
            &mut self.map,
        ));
        true
    }

    fn advance_job<W: ShadowWorld>(&mut self, world: &W) {
        let Some(mut job) = self.job.take() else {
            return;
        };
        match job.advance((&self.sun, world), &mut self.map, &mut self.atlas) {
            Progress::More => self.job = Some(job),
            Progress::Took(chunk) => {
                self.chunks.remove(&chunk);
                self.job = Some(job);
            }
            Progress::Done => {
                let baked = Baked {
                    shades: job.shades,
                    against: job.against,
                    age: if self.rebaking {
                        0.0
                    } else {
                        self.config.fade_seconds
                    },
                };
                self.chunks.insert(job.chunk, baked);
            }
        }
    }

    /// The next chunk to bake: first those without shadows, then those whose neighbours have changed.
    fn next_to_bake<W: ShadowWorld>(&self, world: &W, shown: &[ChunkCoord]) -> Option<ChunkCoord> {
        let mut again = None;
        for chunk in shown.iter().filter(|chunk| world.is_shown(**chunk)) {
            let Some(baked) = self.chunks.get(chunk) else {
                return Some(*chunk);
            };
            if baked.against != neighbours(world, *chunk) || !self.atlas.holds(*chunk) {
                again = again.or(Some(*chunk));
            }
        }
        again
    }
}

fn cell_of((x, y): (f64, f64)) -> WorldCoord {
    WorldCoord {
        x: x.floor() as i32,
        y: y.floor() as i32,
    }
}

/// A chunk and the eight around it, always in the same order.
fn around(chunk: ChunkCoord) -> [ChunkCoord; 9] {
    std::array::from_fn(|index| ChunkCoord {
        cx: chunk.cx + index as i32 % 3 - 1,
        cy: chunk.cy + index as i32 / 3 - 1,
    })
}

/// Which of the chunks in and around `chunk` are loaded, as a bit each.
fn neighbours<W: ShadowWorld>(world: &W, chunk: ChunkCoord) -> u16 {
    around(chunk)
        .iter()
        .enumerate()
        .filter(|(_, other)| world.is_loaded(**other))
        .fold(0, |bits, (index, _)| bits | 1 << index)
}

#[cfg(test)]
#[path = "baked.test.rs"]
mod tests;
