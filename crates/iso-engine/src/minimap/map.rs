use iso_engine_core::grid::WorldCoord;
use iso_engine_core::minimap::{MapGrid, MapMark, MapRefresh, MinimapConfig, marks_around};
use iso_engine_core::terrain::{Material, TerrainColumn};
use macroquad::prelude::*;

/// Radians the picture is turned, so that it looks the way the world does on the screen.
const TURN: f32 = -std::f32::consts::FRAC_PI_4;

/// The world around the player, kept as a texture, and the signs on it.
#[derive(Debug)]
pub struct Minimap<K = ()> {
    config: MinimapConfig,
    refresh: MapRefresh,
    centre: WorldCoord,
    texture: Option<Texture2D>,
    marks: Vec<MapMark<K>>,
}

impl<K> Minimap<K> {
    /// A map that is empty until its first [`update`](Self::update).
    pub fn with_config(config: MinimapConfig) -> Self {
        Self {
            config,
            refresh: MapRefresh::default(),
            centre: WorldCoord { x: 0, y: 0 },
            texture: None,
            marks: Vec::new(),
        }
    }

    /// Makes it again around `centre` if it is due, and returns whether it did. Call it every frame it is shown.
    pub fn update<M: Material>(
        &mut self,
        centre: WorldCoord,
        elapsed_ms: f64,
        column: impl Fn(WorldCoord) -> Option<TerrainColumn<M>>,
        colour: impl Fn(&TerrainColumn<M>) -> [u8; 3],
    ) -> bool {
        if !self.refresh.is_due(&self.config, centre, elapsed_ms) {
            return false;
        }
        self.centre = centre;
        let grid = MapGrid::sample(centre, self.config.radius, column);
        let side = grid.side() as u16;
        let image = Image {
            bytes: self
                .config
                .paint(&grid, |column| (colour(column), column.elevation)),
            width: side,
            height: side,
        };
        match &self.texture {
            Some(texture) => texture.update(&image),
            None => {
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear);
                self.texture = Some(texture);
            }
        }
        true
    }

    /// Puts a sign on each of `places` that the map reaches, instead of those it had.
    pub fn set_marks(&mut self, places: impl IntoIterator<Item = (WorldCoord, K)>) {
        self.marks = marks_around(self.centre, self.config.radius, places);
    }

    /// Columns from its middle to its edge.
    pub fn radius(&self) -> i32 {
        self.config.radius.max(1)
    }

    /// The signs on it.
    pub fn marks(&self) -> &[MapMark<K>] {
        &self.marks
    }

    /// The column in its middle.
    pub fn centre(&self) -> WorldCoord {
        self.centre
    }

    /// Where each sign goes when the map is drawn with its middle there and `width` pixels wide.
    pub fn placed_marks(
        &self,
        middle: (f32, f32),
        width: f32,
    ) -> impl Iterator<Item = (&K, (f32, f32))> {
        let column = width / (2 * self.radius() + 1) as f32;
        self.marks.iter().map(move |mark| {
            let (right, down) = mark.offset(column);
            (&mark.kind, (middle.0 + right, middle.1 + down))
        })
    }

    /// Draws the land alone, as a circle `width` pixels wide. Nothing before the first update.
    pub fn draw_land(&self, middle: (f32, f32), width: f32) {
        let Some(texture) = &self.texture else { return };
        let corner = (middle.0 - width / 2.0, middle.1 - width / 2.0);
        let params = DrawTextureParams {
            dest_size: Some(Vec2::splat(width)),
            rotation: TURN,
            ..Default::default()
        };
        draw_texture_ex(texture, corner.0, corner.1, WHITE, params);
    }
}

impl<K> Default for Minimap<K> {
    fn default() -> Self {
        Self::with_config(MinimapConfig::DEFAULT)
    }
}

#[cfg(test)]
#[path = "map.test.rs"]
mod tests;
