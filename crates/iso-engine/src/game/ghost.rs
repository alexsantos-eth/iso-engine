use iso_engine_core::assets::ink_layout;
use iso_engine_core::footprint::Footprint;
use iso_engine_core::grid::WorldCoord;
use iso_engine_core::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso_engine_core::scene_order::{DrawKey, scene_key};
use macroquad::prelude::{Color, draw_line};

use crate::sprites::{SpriteAtlas, SpriteDraw};

/// Something that is not there yet, shown see-through where it would go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ghost<'a> {
    /// The name of its artwork in the atlas, or `None` to show its cells alone.
    pub source: Option<&'a str>,
    /// Its lowest corner.
    pub cell: WorldCoord,
    /// The cells it takes.
    pub footprint: Footprint,
    /// Whether it can go there, which decides its colour.
    pub fits: bool,
}

/// How a [`Ghost`] looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GhostStyle {
    /// The colour its artwork is multiplied by where it fits.
    pub tint: Color,
    /// The same where it does not.
    pub taken_tint: Color,
    /// The edge of its cells where it fits.
    pub outline: Color,
    /// The same where it does not.
    pub taken_outline: Color,
    /// Pixels of that edge.
    pub outline_width: f32,
    /// Cells towards the viewer it is drawn ahead of its own, so that the plants in front do not hide it.
    pub ahead: f64,
}

impl GhostStyle {
    /// White where it fits and red where it does not.
    pub const DEFAULT: Self = Self {
        tint: Color::new(1.0, 1.0, 1.0, 0.55),
        taken_tint: Color::new(1.0, 0.45, 0.38, 0.5),
        outline: Color::new(1.0, 1.0, 1.0, 0.8),
        taken_outline: Color::new(1.0, 0.35, 0.28, 0.9),
        outline_width: 2.0,
        ahead: 0.45,
    };

    /// Queues the artwork of `ghost` on ground of the level `elevation`, if it has any.
    pub(super) fn push(
        &self,
        atlas: &SpriteAtlas,
        (ghost, elevation): (&Ghost<'_>, f64),
        layer: i32,
        view: ProjectionConfig,
        queue: &mut Vec<SpriteDraw>,
    ) {
        let Some(asset) = ghost.source.and_then(|source| atlas.asset(source)) else {
            return;
        };
        let Some(ink) = asset.ink else { return };
        let (x, y) = (f64::from(ghost.cell.x) + 0.5, f64::from(ghost.cell.y) + 0.5);
        let on = project_block(GridPoint { x, y }, elevation, view);
        let anchor = ScreenPoint {
            x: on.screen_x,
            y: on.screen_y,
        };
        let (wide, deep) = ghost.footprint.size();
        let (far_x, far_y) = (x + f64::from(wide - 1), y + f64::from(deep - 1));
        let key = scene_key(far_x, far_y, elevation, layer, view.tile_height);
        let key = DrawKey {
            depth: key.depth + self.ahead * view.tile_height,
            ..key
        };
        let tint = if ghost.fits {
            self.tint
        } else {
            self.taken_tint
        };
        let layout = ink_layout(anchor, ink, view.tile_width);
        queue.push(SpriteDraw::tinted(
            key,
            asset.texture,
            asset.frame,
            layout,
            tint,
        ));
    }

    /// Draws the edge of the cells of `ghost` over the picture.
    pub(super) fn draw_outline(&self, ghost: &Ghost<'_>, elevation: f64, view: ProjectionConfig) {
        let colour = if ghost.fits {
            self.outline
        } else {
            self.taken_outline
        };
        for cell in ghost.footprint.cells(ghost.cell) {
            draw_cell_edge(cell, elevation, view, (self.outline_width, colour));
        }
    }
}

/// Draws the edge of the top of `cell`, as many pixels wide as the pen says and of its colour.
pub(crate) fn draw_cell_edge(
    cell: WorldCoord,
    elevation: f64,
    view: ProjectionConfig,
    (width, colour): (f32, Color),
) {
    let corners = [(0, 0), (1, 0), (1, 1), (0, 1)].map(|(dx, dy)| {
        let corner = GridPoint {
            x: f64::from(cell.x + dx),
            y: f64::from(cell.y + dy),
        };
        let on = project_block(corner, elevation, view);
        (on.screen_x as f32, on.screen_y as f32)
    });
    for (index, from) in corners.into_iter().enumerate() {
        let to = corners[(index + 1) % 4];
        draw_line(from.0, from.1, to.0, to.1, width, colour);
    }
}

impl Default for GhostStyle {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "ghost.test.rs"]
mod tests;
