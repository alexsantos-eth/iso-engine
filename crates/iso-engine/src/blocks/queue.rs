use iso_engine_core::assets::ink_layout;
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso_engine_core::scene_order::{DrawKey, ground_key};
use iso_engine_core::terrain::{Material, MaterialKind, TerrainColumn};
use iso_engine_core::water::{WaterCell, cell_top};
use macroquad::prelude::Color;

use super::{BlockArt, BlockConfig, BlockLook, BlockPlace, BlockWorld};
use crate::sprites::{ATLAS_TEXTURE, SpriteAtlas, SpriteDraw};

/// Cells between the foam on a side facing x and the one facing y, so that their waves do not match.
const FACING_X_OFFSET: f32 = 37.0;

/// Queues the blocks of `columns` that show on a screen of `screen` pixels, and the water on them.
pub fn collect_blocks<W, L>(
    world: &W,
    look: &L,
    columns: &[TerrainColumn<W::Material>],
    projection: ProjectionConfig,
    screen: (f64, f64),
    out: &mut Vec<SpriteDraw>,
) where
    W: BlockWorld,
    L: BlockLook<Material = W::Material>,
{
    collect_blocks_with(
        &BlockConfig::DEFAULT,
        (world, look),
        columns,
        projection,
        screen,
        out,
    );
}

/// [`collect_blocks`] with the values of `config`.
pub fn collect_blocks_with<W, L>(
    config: &BlockConfig,
    (world, look): (&W, &L),
    columns: &[TerrainColumn<W::Material>],
    projection: ProjectionConfig,
    screen: (f64, f64),
    out: &mut Vec<SpriteDraw>,
) where
    W: BlockWorld,
    L: BlockLook<Material = W::Material>,
{
    let step = block_height(projection);
    let (above, below) = look.reach();
    let above = above * projection.tile_width;
    let below = below * projection.tile_width + f64::from(config.deepest) * step;
    for &column in columns {
        let top = project_block(middle(column), f64::from(column.elevation), projection);
        let half = projection.tile_width / 2.0;
        if top.screen_x + half >= 0.0
            && top.screen_x - half <= screen.0
            && top.screen_y + below >= 0.0
            && top.screen_y - above <= screen.1
        {
            let top = ScreenPoint {
                x: top.screen_x,
                y: top.screen_y,
            };
            let pen = Pen {
                config,
                world,
                projection,
                screen,
            };
            pen.column(look, column, top, out);
        }
    }
}

/// The height of a block on the screen.
fn block_height(projection: ProjectionConfig) -> f64 {
    projection
        .elevation_step
        .unwrap_or(projection.tile_height / 2.0)
}

fn middle<M>(column: TerrainColumn<M>) -> GridPoint {
    GridPoint {
        x: f64::from(column.coord.x) + 0.5,
        y: f64::from(column.coord.y) + 0.5,
    }
}

/// The cell `dx`, `dy` away.
fn beside(cell: WorldCoord, dx: i32, dy: i32) -> WorldCoord {
    WorldCoord {
        x: cell.x.saturating_add(dx),
        y: cell.y.saturating_add(dy),
    }
}

/// What every column of a frame is drawn with.
struct Pen<'a, W> {
    config: &'a BlockConfig,
    world: &'a W,
    projection: ProjectionConfig,
    screen: (f64, f64),
}

impl<W: BlockWorld> Pen<'_, W> {
    /// The key of something on a cell, in a layer.
    fn key(&self, at: GridPoint, elevation: f64, layer: i32) -> DrawKey {
        ground_key(at.x, at.y, elevation, layer, self.projection.tile_height)
    }

    /// Queues a column whose top is at `top` on the screen, from its lowest block that shows.
    fn column<L: BlockLook<Material = W::Material>>(
        &self,
        look: &L,
        column: TerrainColumn<W::Material>,
        top: ScreenPoint,
        out: &mut Vec<SpriteDraw>,
    ) {
        let cell = column.coord;
        let in_front = [(0, -1), (-1, 0), (-1, -1)].map(|(dx, dy)| {
            let column = self.world.column_at(beside(cell, dx, dy))?;
            Some(column.elevation)
        });
        let covered = [(0, -1), (-1, 0)]
            .into_iter()
            .filter_map(|(dx, dy)| self.world.water_at(beside(cell, dx, dy)))
            .map(|water| water.elevation)
            .fold(f64::NEG_INFINITY, f64::max);
        let is_liquid = |material: W::Material| material.kind() == MaterialKind::Liquid;
        let floor = exposed_floor(column.elevation, in_front, self.config.deepest);
        for block in column.blocks_from(floor) {
            if !is_liquid(column.surface) && f64::from(block.elevation) <= covered {
                continue;
            }
            let place = BlockPlace {
                world: self.world,
                column,
                material: block.material,
                on_top: block.elevation == column.elevation,
            };
            let Some(pick) = look.pick(&place) else {
                continue;
            };
            let rise = f64::from(column.elevation - block.elevation + 1);
            let anchor = ScreenPoint {
                y: top.y + rise * block_height(self.projection),
                ..top
            };
            let layout = ink_layout(anchor, pick.art.ink, self.projection.tile_width);
            if !SpriteAtlas::on_screen_in(layout, (self.screen.0 as f32, self.screen.1 as f32)) {
                continue;
            }
            let water_top = place.on_top && is_liquid(block.material);
            let sides_hidden = water_top
                && in_front
                    .iter()
                    .all(|level| level.is_some_and(|level| level >= column.elevation));
            let key = self.key(
                middle(column),
                f64::from(block.elevation),
                self.config.layer,
            );
            let surface = f64::from(column.elevation);
            if !sides_hidden {
                let shade = (place.on_top && block.material.kind() == MaterialKind::Stairs)
                    .then(|| self.world.shade_on_stairs(cell))
                    .flatten();
                let dressing = self.world.dressing_at(cell);
                let own = look.tint_dressed(block.material, cell, dressing);
                let tint = pick.blend.map_or(own, |blend| {
                    let cover = self.config.fringe_cover[blend.corners.min(4) as usize];
                    mixed(own, look.tint_dressed(blend.fringe, cell, dressing), cover)
                });
                let frame = pick.art.frame;
                let draw = match shade {
                    Some(shade) => SpriteDraw::shaded(key, ATLAS_TEXTURE, frame, layout, shade),
                    None => SpriteDraw::tinted(key, ATLAS_TEXTURE, frame, layout, tint),
                };
                out.push(draw.on_surface(surface));
                if let Some((BlockArt { frame, ink }, material)) = pick.patch {
                    let layout = ink_layout(anchor, ink, self.projection.tile_width);
                    let tint = look.tint_dressed(material, cell, dressing);
                    out.push(
                        SpriteDraw::tinted(key, ATLAS_TEXTURE, frame, layout, tint)
                            .on_surface(surface),
                    );
                }
            }
            if water_top && let Some(water) = self.world.water_at(cell) {
                self.water(column, water, key, out);
            }
        }
    }

    /// Queues the top of a cell of water, the foam on it and the one that climbs the banks behind it.
    fn water(
        &self,
        column: TerrainColumn<W::Material>,
        water: WaterCell,
        key: DrawKey,
        out: &mut Vec<SpriteDraw>,
    ) {
        let WorldCoord { x, y } = column.coord;
        let surface = f64::from(column.elevation);
        let corners = cell_top((x, y), water.level, self.projection);
        let (left, near) = (x as f32, y as f32);
        let world = [
            (left, near),
            (left + 1.0, near),
            (left + 1.0, near + 1.0),
            (left, near + 1.0),
        ];
        out.push(SpriteDraw::water(key, corners, world, water.shore).on_surface(surface));

        let foam_key = self.key(middle(column), water.elevation, self.config.foam_layer);
        let sides = [
            ((0, 1), [(0, 1), (1, 1)], left),
            ((1, 0), [(1, 0), (1, 1)], near + FACING_X_OFFSET),
        ];
        for ((dx, dy), ends, along) in sides {
            let bank = self.world.column_at(beside(column.coord, dx, dy));
            if bank.is_some_and(|bank| f64::from(bank.elevation) > water.elevation) {
                let foot = ends.map(|(dx, dy)| {
                    let at = GridPoint {
                        x: f64::from(x) + f64::from(dx),
                        y: f64::from(y) + f64::from(dy),
                    };
                    let at = project_block(at, water.level, self.projection);
                    (at.screen_x, at.screen_y)
                });
                out.push(self.wall_foam(foam_key, foot, along));
            }
        }
        if water
            .shore
            .iter()
            .any(|&reach| reach < self.config.foam_reach)
        {
            out.push(SpriteDraw::foam(foam_key, corners, world, water.shore).on_surface(surface));
        }
    }

    /// The foam on the side of a bank whose foot goes between two points, `along` cells into the waves.
    fn wall_foam(&self, key: DrawKey, foot: [(f64, f64); 2], along: f32) -> SpriteDraw {
        let height = self.config.wall_foam_height;
        let rise = height * block_height(self.projection);
        let [(ax, ay), (bx, by)] = foot;
        SpriteDraw::wall_foam(
            key,
            [(ax, ay), (bx, by), (bx, by - rise), (ax, ay - rise)],
            [
                (along, 0.0),
                (along + 1.0, 0.0),
                (along + 1.0, height as f32),
                (along, height as f32),
            ],
        )
    }
}

/// The lowest block of a column that shows: the level of the lowest column `in_front`, but not too `deep`.
fn exposed_floor(elevation: i32, in_front: [Option<i32>; 3], deep: i32) -> i32 {
    let lowest = in_front.into_iter().flatten().min().unwrap_or(elevation);
    lowest.clamp(elevation - deep.max(0), elevation)
}

/// The tint of a block of which `fringe` has the share `cover`.
fn mixed(own: Color, fringe: Color, cover: f32) -> Color {
    let mix = |from: f32, to: f32| from + (to - from) * cover;
    Color::new(
        mix(own.r, fringe.r),
        mix(own.g, fringe.g),
        mix(own.b, fringe.b),
        own.a,
    )
}

#[cfg(test)]
#[path = "queue.test.rs"]
mod tests;
