use iso_engine_core::actors::column_of;
use iso_engine_core::camera::{
    Camera, CameraFocus, ChunkViewConfig, ScreenSize, camera_transform, follow_camera,
    visible_chunks_with,
};
use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso_engine_core::simulation::{FixedStepper, InvalidStepperOptions};
use iso_engine_core::terrain::TerrainColumn;
use macroquad::prelude::{get_frame_time, next_frame, screen_height, screen_width};

use super::picture::Picture;
use super::{Actor, Artwork, EngineConfig, Game, Land, Scenery};

/// A world, the camera that looks at it and the loop that keeps them going.
pub struct Engine<W: Scenery> {
    /// The world.
    pub land: Land<W>,
    /// Where the player looks. The engine moves it after the actor that is followed.
    pub camera: Camera,
    /// How time advances: pause it or change its speed here.
    pub time: FixedStepper,
    pub(super) config: EngineConfig,
    pub(super) focus: Option<CameraFocus>,
    screen: ScreenSize,
    listener: GridPoint,
    clock_ms: f64,
}

impl<W: Scenery> Engine<W> {
    /// An engine for the world that `content` makes, looking at its origin.
    pub fn new(config: EngineConfig, content: W) -> Result<Self, InvalidStepperOptions> {
        let mut config = config;
        config.shadows.grid = config.land.stream.grid;
        config.scene.lights = config.grade.lights;
        Ok(Self {
            land: Land::new(content, config.land),
            camera: Camera {
                x: 0.0,
                y: 0.0,
                zoom: config.camera.zoom,
            },
            time: FixedStepper::new(config.time)?,
            config,
            focus: None,
            screen: ScreenSize {
                width: 1.0,
                height: 1.0,
            },
            listener: GridPoint { x: 0.0, y: 0.0 },
            clock_ms: 0.0,
        })
    }

    /// The values it works with.
    pub const fn config(&self) -> &EngineConfig {
        &self.config
    }

    /// The size of the screen in this frame, in pixels.
    pub const fn screen(&self) -> ScreenSize {
        self.screen
    }

    /// Milliseconds on the screen since it started, for what is seen and not played, such as the wind.
    pub const fn clock_ms(&self) -> f64 {
        self.clock_ms
    }

    /// Where the world is heard from: who the camera follows, or the middle of the screen.
    pub const fn listener(&self) -> GridPoint {
        self.listener
    }

    /// How loud something at `at` is heard, from 0 to 1: the level of its sound in a mixer.
    pub fn loudness(&self, at: GridPoint) -> f64 {
        self.config.hearing.gain_between(at, self.listener)
    }

    /// How loud the nearest column that `sounds` is heard, such as the water of a shore.
    pub fn loudness_of(&self, sounds: impl Fn(TerrainColumn<W::Material>) -> bool) -> f64 {
        let hearing = self.config.hearing;
        let nearest = self.land.nearest(self.listener, hearing.far, sounds);
        nearest.map_or(0.0, |away| hearing.gain(away))
    }

    /// Brings the camera closer, or farther if `factor` is under 1.
    pub fn zoom_by(&mut self, factor: f64) {
        let limits = self.config.camera.limits;
        self.camera.zoom = (self.camera.zoom * factor).clamp(limits.min_zoom, limits.max_zoom);
    }

    /// Where things are drawn now. Here cells are counted from their corner: the middle of the first is at a half.
    pub fn view(&self) -> ProjectionConfig {
        let tile = ProjectionConfig {
            origin_x: 0.0,
            origin_y: 0.0,
            ..self.config.tile
        };
        let on = camera_transform(self.camera, self.screen, tile);
        ProjectionConfig {
            tile_width: tile.tile_width * on.scale,
            tile_height: tile.tile_height * on.scale,
            elevation_step: Some(self.config.block_height() * on.scale),
            origin_x: on.x,
            origin_y: on.y + tile.tile_height * on.scale / 2.0,
        }
    }

    /// The point of the screen where something at `at` and the level `elevation` is.
    pub fn on_screen(&self, at: GridPoint, elevation: f64) -> ScreenPoint {
        let middle = GridPoint {
            x: at.x + 0.5,
            y: at.y + 0.5,
        };
        let on = project_block(middle, elevation, self.view());
        ScreenPoint {
            x: on.screen_x,
            y: on.screen_y,
        }
    }

    /// The cell whose top is under a point of the screen, such as the one of the mouse.
    pub fn cell_under(&self, point: ScreenPoint) -> Option<WorldCoord> {
        let view = self.view();
        let camera = self.config.camera;
        let levels = -(camera.drop.ceil() as i32)..=camera.rise.ceil() as i32;
        levels.rev().find_map(|level| {
            let lift = f64::from(level) * view.elevation_step.unwrap_or_default();
            let across = (point.x - view.origin_x) / view.tile_width;
            let up = (view.origin_y - lift - point.y) / view.tile_height;
            let cell = WorldCoord {
                x: (up + across).floor() as i32,
                y: (up - across).floor() as i32,
            };
            let column = self.land.column_at(cell)?;
            (column.elevation == level).then_some(cell)
        })
    }

    /// The chunks on screen that can be drawn, the nearest first.
    pub(super) fn shown(&self) -> Vec<ChunkCoord> {
        self.shown_within(0.0)
    }

    /// The same, with a screen that is `margin` times its size larger on each side.
    pub(super) fn shown_within(&self, margin: f64) -> Vec<ChunkCoord> {
        let camera = self.config.camera;
        let config = ChunkViewConfig {
            rise: camera.rise,
            drop: camera.drop,
            grid: self.land.chunks().grid(),
        };
        let tile = self.config.tile;
        let mut shown = visible_chunks_with(&config, self.camera, self.screen, tile, margin);
        shown.retain(|&chunk| self.land.chunks().terrain().is_visible(chunk));
        shown
    }

    /// The chunks whose lights may reach the screen.
    pub(super) fn lit_chunks(&self) -> Vec<ChunkCoord> {
        let reach = self.config.lamps.margin * self.view().tile_width;
        self.shown_within(reach / self.screen.width.min(self.screen.height).max(1.0))
    }

    /// Takes the camera after the actor it follows, if there is one, and the world after the camera.
    fn follow(&mut self, actors: &[Actor<'_>], elapsed_ms: f64) {
        let Some(actor) = actors.iter().find(|actor| actor.followed) else {
            self.listener = GridPoint {
                x: self.camera.x,
                y: self.camera.y,
            };
            self.land.follow(column_of(self.listener));
            return;
        };
        let config = self.config.camera;
        let at = actor.at;
        let mut focus = self
            .focus
            .unwrap_or_else(|| CameraFocus::with_config(&at, config.focus));
        focus.advance(&at, actor.climbing, elapsed_ms);
        let target = focus.ground(&at, self.config.tile);
        let half_life = config.follow_half_life_ms;
        self.camera = if self.focus.is_some() {
            follow_camera(self.camera, target, elapsed_ms, config.limits, half_life)
        } else {
            Camera {
                x: target.x,
                y: target.y,
                ..self.camera
            }
        };
        self.focus = Some(focus);
        self.listener = GridPoint { x: at.x, y: at.y };
        self.land.follow(column_of(self.listener));
    }

    /// Plays `game` until it is over, and gives it back.
    pub async fn run<G: Game<World = W>>(
        mut self,
        artwork: Artwork<G::Look>,
        mut game: G,
    ) -> (Self, G) {
        let mut picture = Picture::new(&self.config, artwork, game.sky());
        while !game.is_over() {
            self.frame(&mut picture, &mut game, get_frame_time());
            next_frame().await;
        }
        (self, game)
    }

    /// One frame: what the player asks for, the steps that are due, and the picture.
    pub(super) fn frame<G: Game<World = W>>(
        &mut self,
        picture: &mut Picture<G::Look>,
        game: &mut G,
        seconds: f32,
    ) {
        let input = |engine: &mut Self, game: &mut G| game.input(engine, seconds);
        self.frame_with(picture, game, seconds, input);
    }

    /// The same, with `input` in place of the player's.
    pub(super) fn frame_with<G: Game<World = W>>(
        &mut self,
        picture: &mut Picture<G::Look>,
        game: &mut G,
        seconds: f32,
        input: impl FnOnce(&mut Self, &mut G),
    ) {
        self.screen = ScreenSize {
            width: f64::from(screen_width()),
            height: f64::from(screen_height()),
        };
        let elapsed_ms = f64::from(seconds) * 1000.0;
        self.clock_ms += elapsed_ms;
        input(self, game);
        for _ in 0..self.time.consume_frame(elapsed_ms) {
            game.step(self);
        }
        let actors = game.actors(self.time.interpolation_alpha());
        self.follow(&actors, elapsed_ms);
        let mut queue = Vec::new();
        game.draw(self, &mut queue);
        let ghosts = game.ghosts();
        picture.draw(self, (&actors, &ghosts), game.sky(), queue, seconds);
        for ghost in &ghosts {
            if let Some(ground) = self.land.column_at(ghost.cell) {
                let (level, view) = (f64::from(ground.elevation), self.view());
                self.config.ghosts.draw_outline(ghost, level, view);
            }
        }
        drop((actors, ghosts));
        game.interface(self);
    }
}

#[cfg(test)]
#[path = "engine.test.rs"]
mod tests;
