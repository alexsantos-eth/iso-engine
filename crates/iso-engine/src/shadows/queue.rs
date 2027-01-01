use std::rc::Rc;

use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::projection::{GridPoint, ProjectionConfig, project_block};
use iso_engine_core::scene_order::{DrawKey, ground_key};
use iso_engine_core::terrain::{Material, MaterialKind, TerrainColumn};
use macroquad::prelude::{screen_height, screen_width};

use super::BakedShadows;
use crate::sprites::SpriteDraw;

/// The corners of a quad on the screen, or of what it reads of a texture.
type Quad<T> = [(T, T); 4];

/// The corners of a square, in the order of a quad: the one nearest to the camera first.
const CORNERS: Quad<f64> = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

impl BakedShadows {
    /// Queues the shadows on the ground of `chunk`, whose `columns` are those of the world.
    pub fn collect_ground<M: Material>(
        &self,
        chunk: ChunkCoord,
        columns: &[TerrainColumn<M>],
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        let (Some(baked), Some(origin)) = (self.chunks.get(&chunk), self.atlas.origin_of(chunk))
        else {
            return;
        };
        let opacity = self.opacity_of(chunk);
        for (column, covered) in columns.iter().zip(&baked.shades.ground) {
            if !covered || column.surface.kind() == MaterialKind::Stairs {
                continue;
            }
            let WorldCoord { x, y } = column.coord;
            let Some(square) = self.atlas.layout.square(chunk, x, y) else {
                continue;
            };
            let level = f64::from(column.elevation);
            let corners = cell_corners(column.coord, level, projection);
            if on_screen(&corners) {
                out.push(SpriteDraw::ground_shadow(
                    self.key_of(column.coord, level, projection),
                    corners,
                    self.texels(origin, square, self.config.pixels_per_tile),
                    opacity,
                ));
            }
        }
    }

    /// Queues the shadows on the exposed sides of the ground of `chunk`.
    pub fn collect_faces(
        &self,
        chunk: ChunkCoord,
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        let Some(baked) = self.chunks.get(&chunk) else {
            return;
        };
        let opacity = self.opacity_of(chunk);
        for (face, shade) in &baked.shades.faces {
            let corners = CORNERS.map(|(along, down)| {
                let (x, y, level) = face.point(along, down);
                place(x, y, level, projection)
            });
            if on_screen(&corners) {
                let cell = WorldCoord {
                    x: face.x,
                    y: face.y,
                };
                out.push(SpriteDraw::face_shadow(
                    self.key_of(cell, face.top, projection),
                    corners,
                    Rc::clone(shade),
                    opacity,
                ));
            }
        }
    }

    /// Queues the shadows of the fires planned for this frame, over ground whose level `level_at` knows.
    pub fn collect_fires(
        &self,
        level_at: impl Fn(WorldCoord) -> Option<f64>,
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        for patch in &self.fire_patches {
            let origin = self.atlas.layout.fire_origin(patch.slot);
            for (cell, square) in patch.cells() {
                let Some(level) = level_at(cell) else {
                    continue;
                };
                out.push(SpriteDraw::ground_shadow(
                    self.key_of(cell, level, projection),
                    cell_corners(cell, level, projection),
                    self.texels(origin, square, self.config.fire.pixels_per_tile),
                    patch.opacity,
                ));
            }
        }
    }

    fn opacity_of(&self, chunk: ChunkCoord) -> f32 {
        (self.light().opacity() * f64::from(self.fade_of(chunk))) as f32
    }

    fn key_of(&self, cell: WorldCoord, level: f64, projection: ProjectionConfig) -> DrawKey {
        ground_key(
            f64::from(cell.x) + 0.5,
            f64::from(cell.y) + 0.5,
            level,
            self.config.layer,
            projection.tile_height,
        )
    }

    /// What a cell reads of the atlas: up to the middle of its outer texels, so that it takes nothing of the next.
    fn texels(&self, origin: (u32, u32), square: (u32, u32), side: u32) -> Quad<f32> {
        let (near, far) = (0.5, f64::from(side) - 0.5);
        CORNERS.map(|(x, y)| {
            let at = |from: u32, share: f64| f64::from(from) + if share > 0.0 { far } else { near };
            self.atlas
                .layout
                .uv(origin, (at(square.0, x), at(square.1, y)))
        })
    }
}

fn place(x: f64, y: f64, level: f64, projection: ProjectionConfig) -> (f64, f64) {
    let point = project_block(GridPoint { x, y }, level, projection);
    (point.screen_x, point.screen_y)
}

fn cell_corners(cell: WorldCoord, level: f64, projection: ProjectionConfig) -> Quad<f64> {
    let (x, y) = (f64::from(cell.x), f64::from(cell.y));
    CORNERS.map(|(dx, dy)| place(x + dx, y + dy, level, projection))
}

fn on_screen(corners: &Quad<f64>) -> bool {
    let (width, height) = (f64::from(screen_width()), f64::from(screen_height()));
    touches(corners, (width, height))
}

/// Whether any of a quad may be seen on a `screen`.
fn touches(corners: &Quad<f64>, screen: (f64, f64)) -> bool {
    !(corners.iter().all(|corner| corner.0 < 0.0)
        || corners.iter().all(|corner| corner.0 > screen.0)
        || corners.iter().all(|corner| corner.1 < 0.0)
        || corners.iter().all(|corner| corner.1 > screen.1))
}

#[cfg(test)]
#[path = "queue.test.rs"]
mod tests;
