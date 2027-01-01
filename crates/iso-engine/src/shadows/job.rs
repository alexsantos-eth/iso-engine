use std::collections::HashMap;
use std::rc::Rc;

use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::lighting::{
    GroundBake, HeightField, MapArea, MapPatch, ShadeGrid, ShadowCaster, ShadowMap, ShadowPoint,
    ShadowReceiver, TerrainFace, chunk_map_area_with, copy_patch, terrain_faces,
};
use iso_engine_core::terrain::{Material, MaterialKind, stairs_direction};

use super::atlas::ShadowAtlas;
use super::casters::extent_of_ink;
use super::sun::Sun;
use super::world::level_at;
use super::{BakedShadowConfig, ShadowWorld};
use crate::sprites::ShadeLattice;

/// The shadows on one exposed side of the ground.
pub(super) type FaceShade = (TerrainFace<MaterialKind>, Rc<ShadeLattice>);

/// The shadows of a chunk, besides its map in the atlas.
#[derive(Default)]
pub(super) struct ChunkShades {
    /// Whether any shadow falls on each column, in the order of the world's columns.
    pub(super) ground: Vec<bool>,
    /// The shadows that fall on what stands in the chunk.
    pub(super) standing: HashMap<WorldCoord, ShadeGrid>,
    /// The shadows that fall on its stairs.
    pub(super) stairs: HashMap<WorldCoord, ShadeGrid>,
    /// The shadows that fall on the exposed sides of its ground.
    pub(super) faces: Vec<FaceShade>,
    /// What stands in the chunk, as casters.
    pub(super) casters: Vec<ShadowCaster>,
}

/// What a bake does next.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Laying the map of the ground.
    Map,
    /// Sending the map to the atlas, from this row on.
    Upload(u32),
    /// Looking for the columns with shadow, from this one on.
    Ground(usize),
    /// Shading what stands in the chunk, from this sprite on.
    Standing(usize),
    /// Shading the exposed sides of the ground, from this one on.
    Faces(usize),
}

/// Where a bake is after a piece of work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Progress {
    /// There is more to do.
    More,
    /// Its map took the slot of another chunk, which has to forget its own. There is more to do.
    Took(ChunkCoord),
    /// The chunk is baked.
    Done,
}

/// The bake of a chunk, part way through.
pub(super) struct ChunkJob {
    config: BakedShadowConfig,
    pub(super) chunk: ChunkCoord,
    /// The neighbours it was started with. It starts again if they change.
    pub(super) against: u16,
    pub(super) shades: ChunkShades,
    /// What stands in the chunk and around it.
    casters: Vec<ShadowCaster>,
    heights: HeightField,
    bake: GroundBake,
    walls: Vec<TerrainFace<MaterialKind>>,
    stage: Stage,
}

impl ChunkJob {
    /// Starts the bake of `chunk`, with what it casts itself in `own` and what is around it in `others`.
    pub(super) fn start<W: ShadowWorld>(
        (config, sun, world): (BakedShadowConfig, &Sun, &W),
        (chunk, against): (ChunkCoord, u16),
        (own, others): (Vec<ShadowCaster>, Vec<ShadowCaster>),
        map: &mut ShadowMap,
    ) -> Self {
        let area = chunk_map_area_with(config.grid, chunk, config.margin);
        map.move_to(area);
        let mut casters = own.clone();
        casters.extend(others);
        Self {
            config,
            chunk,
            against,
            shades: ChunkShades {
                casters: own,
                ..ChunkShades::default()
            },
            casters,
            heights: sun.heights(world, area),
            bake: sun.ground_bake(world, map),
            walls: Vec::new(),
            stage: Stage::Map,
        }
    }

    /// Does one piece of the bake.
    pub(super) fn advance<W: ShadowWorld>(
        &mut self,
        (sun, world): (&Sun, &W),
        map: &mut ShadowMap,
        atlas: &mut ShadowAtlas,
    ) -> Progress {
        let steps = self.config.steps;
        match self.stage {
            Stage::Map => {
                if !sun.lay(map, &mut self.bake, &self.casters, &self.heights) {
                    self.stage = Stage::Upload(0);
                }
            }
            Stage::Upload(from) => {
                let rows = steps.upload_rows.max(1);
                let turned_out = atlas.put_rows(self.chunk, map, from, rows);
                self.stage = if from + rows >= map.height {
                    Stage::Ground(0)
                } else {
                    Stage::Upload(from + rows)
                };
                if let Some(chunk) = turned_out {
                    return Progress::Took(chunk);
                }
            }
            Stage::Ground(from) => {
                let columns = world.columns(self.chunk).unwrap_or_default();
                let to = columns.len().min(from + steps.columns.max(1));
                let covered = columns[from.min(to)..to]
                    .iter()
                    .map(|column| is_covered(map, column.coord));
                self.shades.ground.extend(covered);
                self.stage = if to <= from {
                    Stage::Standing(0)
                } else {
                    Stage::Ground(to)
                };
            }
            Stage::Standing(from) => {
                let count = steps.sprites.max(1);
                let done = self.shade_standing((sun, world), from, count);
                self.stage = if done == 0 {
                    self.shade_stairs(sun, world);
                    self.walls = walls_of(world, self.chunk, self.config.face_depth);
                    Stage::Faces(0)
                } else {
                    Stage::Standing(from + done)
                };
            }
            Stage::Faces(from) => {
                let to = self.walls.len().min(from + steps.faces.max(1));
                if to <= from {
                    return Progress::Done;
                }
                for index in from..to {
                    let face = self.walls[index];
                    let shade = self.shade_face(sun, &face);
                    self.shades.faces.extend(shade.map(|shade| (face, shade)));
                }
                self.stage = Stage::Faces(to);
            }
        }
        Progress::More
    }

    /// Shades `count` of what stands in the chunk, and returns how many there were.
    fn shade_standing<W: ShadowWorld>(
        &mut self,
        (sun, world): (&Sun, &W),
        from: usize,
        count: usize,
    ) -> usize {
        let mut done = 0;
        for sprite in world.standing(self.chunk).skip(from).take(count) {
            done += 1;
            let Some(receiver) = sun.shapes.receiver_of(&sprite) else {
                continue;
            };
            let own: Vec<(f64, f64)> = sprite
                .footprint
                .cells(sprite.cell)
                .into_iter()
                .map(middle_of)
                .collect();
            let others: Vec<ShadowCaster> = self
                .casters
                .iter()
                .filter(|caster| !own.contains(&caster.foot))
                .copied()
                .collect();
            let parts = self.config.standing_parts;
            if let Some(grid) = sun.shade(&receiver, &others, &self.heights, parts) {
                self.shades.standing.insert(sprite.cell, grid);
            }
        }
        done
    }

    /// Shades the stairs of the chunk, as sprites.
    fn shade_stairs<W: ShadowWorld>(&mut self, sun: &Sun, world: &W) {
        for column in world.columns(self.chunk).unwrap_or_default() {
            if column.surface.kind() != MaterialKind::Stairs {
                continue;
            }
            let ink = stairs_direction(column.coord, column.elevation, |at| {
                let other = world.column_at(at)?;
                Some((other.surface, other.elevation))
            })
            .and_then(|up| world.stairs_source(up))
            .and_then(|source| sun.shapes.masks.ink_of(source));
            let Some(ink) = ink else {
                continue;
            };
            let mut extent = extent_of_ink(ink, sun.shapes.metrics.tile_width);
            extent.top += sun.shapes.metrics.box_height;
            let receiver = ShadowReceiver {
                foot: middle_of(column.coord),
                elevation: f64::from(column.elevation),
                extent,
            };
            let parts = self.config.standing_parts;
            if let Some(grid) = sun.shade(&receiver, &self.casters, &self.heights, parts) {
                self.shades.stairs.insert(column.coord, grid);
            }
        }
    }

    /// The shadows on a side of the ground, or `None` if none fall there. Stairs are shaded as sprites instead.
    fn shade_face(&self, sun: &Sun, face: &TerrainFace<MaterialKind>) -> Option<Rc<ShadeLattice>> {
        if face.material == MaterialKind::Stairs {
            return None;
        }
        let parts = self.config.face_parts.max(1);
        let share = |part: u32| f64::from(part) / f64::from(parts);
        let corners = (0..=parts).flat_map(|row| (0..=parts).map(move |column| (column, row)));
        let cover: Vec<f32> = corners
            .map(|(column, row)| {
                let (x, y, elevation) = face.point(share(column), share(row));
                let point = ShadowPoint { x, y, elevation };
                sun.cover(point, &self.casters, &self.heights) as f32
            })
            .collect();
        cover
            .iter()
            .any(|cover| *cover > 0.0)
            .then(|| Rc::new(ShadeLattice::from_coverage(parts, parts, cover)))
    }
}

/// A part of the map of a chunk being baked again, part way through.
pub(super) struct PatchJob {
    pub(super) patch: MapPatch,
    casters: Vec<ShadowCaster>,
    heights: HeightField,
    bake: GroundBake,
}

impl PatchJob {
    /// Starts to bake `patch` again with the `casters` that are left.
    pub(super) fn start<W: ShadowWorld>(
        (config, sun, world): (BakedShadowConfig, &Sun, &W),
        patch: MapPatch,
        casters: Vec<ShadowCaster>,
        map: &mut ShadowMap,
    ) -> Self {
        map.move_to(patch.baked);
        let area = chunk_map_area_with(config.grid, patch.coord, config.margin);
        Self {
            patch,
            casters,
            heights: sun.heights(world, area),
            bake: sun.ground_bake(world, map),
        }
    }

    /// Lays one more piece, and says whether there is more.
    pub(super) fn advance(&mut self, sun: &Sun, map: &mut ShadowMap) -> bool {
        sun.lay(map, &mut self.bake, &self.casters, &self.heights)
    }

    /// Puts the patch over the map of its chunk, and in the list of its columns with shadow.
    pub(super) fn finish<W: ShadowWorld>(
        &self,
        (config, world): (BakedShadowConfig, &W),
        map: &ShadowMap,
        atlas: &mut ShadowAtlas,
        shades: &mut ChunkShades,
    ) {
        let MapPatch { coord, inner, .. } = self.patch;
        let whole = chunk_map_area_with(config.grid, coord, config.margin);
        atlas.put_patch(coord, &copy_patch(map, inner, whole));
        let columns = world.columns(coord).unwrap_or_default();
        for (column, covered) in columns.iter().zip(&mut shades.ground) {
            if contains(inner, column.coord) {
                *covered = is_covered(map, column.coord);
            }
        }
    }
}

/// The middle of a cell.
fn middle_of(cell: WorldCoord) -> (f64, f64) {
    (f64::from(cell.x) + 0.5, f64::from(cell.y) + 0.5)
}

fn contains(area: MapArea, cell: WorldCoord) -> bool {
    (area.min_x..=area.max_x).contains(&cell.x) && (area.min_y..=area.max_y).contains(&cell.y)
}

/// Whether `map` has any shadow on `cell`.
fn is_covered(map: &ShadowMap, cell: WorldCoord) -> bool {
    let Some((left, top)) = map.square_of(cell.x, cell.y) else {
        return false;
    };
    let side = map.pixels_per_tile;
    (top..top + side).any(|row| {
        let start = (row * map.width + left) as usize;
        map.alpha[start..start + side as usize]
            .iter()
            .any(|&texel| texel > 0)
    })
}

/// The exposed sides of the ground of `chunk`, down to `depth` blocks.
fn walls_of<W: ShadowWorld>(
    world: &W,
    chunk: ChunkCoord,
    depth: f64,
) -> Vec<TerrainFace<MaterialKind>> {
    let columns = world.columns(chunk).unwrap_or_default().iter().map(|c| {
        (
            c.coord.x,
            c.coord.y,
            f64::from(c.elevation),
            c.surface.kind(),
        )
    });
    terrain_faces(columns, |x, y| level_at(world, x, y), depth)
}

#[cfg(test)]
#[path = "job.test.rs"]
mod tests;
