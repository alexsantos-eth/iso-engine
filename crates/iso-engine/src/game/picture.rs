use std::rc::Rc;

use iso_engine_core::actors::column_of;
use iso_engine_core::assets::ink_layout;
use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::lighting::{BoxMetrics, SilhouetteCaster};
use iso_engine_core::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso_engine_core::scene_order::{DrawKey, Occludee, OcclusionFades, scene_key};
use iso_engine_core::terrain::TerrainColumn;
use iso_engine_core::water::{Wake, WaterCell};
use macroquad::prelude::{clear_background, get_time, warn};

use super::standing::Standing;
use super::{Actor, Artwork, Engine, EngineConfig, Land, Scenery, Sky};
use crate::blocks::{BlockLook, BlockWorld, collect_blocks_with};
use crate::gpu::ShaderError;
use crate::presentation::{
    DepthFrame, DepthMap, DepthMaterial, Focus, FrameLook, GradeMaterial, GradeTransition,
    SceneTarget, ScreenEffect,
};
use crate::scene::{SceneLight, SceneMaterial, SceneWater};
use crate::shadows::{BakedShadows, SilhouetteArt, push_silhouette_shadow, receiver_of};
use crate::sprites::{
    ATLAS_TEXTURE, ShadeLattice, SpriteAtlas, SpriteDraw, draw_depth, draw_sorted,
};

/// Everything that turns a world into a picture. What fails to load is left out.
pub(super) struct Picture<L> {
    atlas: SpriteAtlas,
    look: L,
    shadows: BakedShadows,
    scene: Option<SceneMaterial>,
    target: SceneTarget,
    last_pass: Option<GradeMaterial>,
    depth: Option<(DepthMap, DepthMaterial)>,
    grade: GradeTransition,
    fades: OcclusionFades,
    wake: Wake,
}

/// The ground as its blocks see it: with the shadows on its stairs.
struct Shaded<'a, W: Scenery> {
    land: &'a Land<W>,
    shadows: &'a BakedShadows,
}

impl<W: Scenery> BlockWorld for Shaded<'_, W> {
    type Material = W::Material;

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn<W::Material>> {
        self.land.column_at(cell)
    }

    fn water_at(&self, cell: WorldCoord) -> Option<WaterCell> {
        self.land.water_at(cell)
    }

    fn shade_on_stairs(&self, cell: WorldCoord) -> Option<Rc<ShadeLattice>> {
        let chunk = self.land.chunks().grid().chunk_of(cell);
        self.shadows.shade_on_stairs(chunk, cell)
    }
}

/// An actor laid out on the screen.
struct Placed<'a> {
    actor: &'a Actor<'a>,
    art: SilhouetteArt,
    area: iso_engine_core::assets::SpriteLayout,
    feet: ScreenPoint,
    foot: (f64, f64),
    key: DrawKey,
}

/// `loaded`, or nothing and a warning that says what the picture goes without.
fn or_without<T>(loaded: Result<T, ShaderError>, what: &str) -> Option<T> {
    loaded
        .inspect_err(|error| {
            warn!("the picture goes without {what}: {error}");
        })
        .ok()
}

/// The point of the screen where `at`, counted from a corner, is.
fn point_of((x, y): (f64, f64), elevation: f64, view: ProjectionConfig) -> ScreenPoint {
    let on = project_block(GridPoint { x, y }, elevation, view);
    ScreenPoint {
        x: on.screen_x,
        y: on.screen_y,
    }
}

impl<L: BlockLook> Picture<L> {
    /// Loads the shaders and makes the textures, under `sky`.
    pub(super) fn new(config: &EngineConfig, artwork: Artwork<L>, sky: Sky) -> Self {
        let metrics = BoxMetrics {
            tile_width: config.tile.tile_width,
            box_height: config.block_height(),
        };
        let (masks, volumes) = (artwork.masks, artwork.volumes);
        let shadows =
            BakedShadows::with_config(config.shadows, masks, volumes, metrics, sky.shadows);
        let (width, height) = (
            macroquad::prelude::screen_width(),
            macroquad::prelude::screen_height(),
        );
        let scene = SceneMaterial::load(config.scene, shadows.texture());
        let last_pass = GradeMaterial::load(config.grade, &ScreenEffect::default());
        let depth = config
            .depth_of_field
            .then(|| or_without(DepthMaterial::load(), "depth of field"))
            .flatten()
            .map(|material| {
                let map = DepthMap::with_config(width, height, &config.grade.depth);
                (map, material)
            });
        Self {
            atlas: artwork.atlas,
            look: artwork.look,
            scene: or_without(scene, "light or water"),
            shadows,
            target: SceneTarget::new(width, height),
            last_pass: or_without(last_pass, "its last pass"),
            depth,
            grade: GradeTransition::with_seconds(sky.grade, config.grade_seconds),
            fades: OcclusionFades::with_config(config.occlusion),
            wake: Wake::with_config(config.wake),
        }
    }

    /// Whether the chunks on screen have all their shadows.
    #[cfg(test)]
    pub(super) fn settled<W: Scenery>(&self, engine: &Engine<W>) -> bool {
        self.shadows.settled(&engine.land, &engine.shown())
    }

    /// Draws a frame: the world of `engine`, its `actors` and what the game put in `queue`.
    pub(super) fn draw<W>(
        &mut self,
        engine: &mut Engine<W>,
        actors: &[Actor<'_>],
        sky: Sky,
        queue: Vec<SpriteDraw>,
        seconds: f32,
    ) where
        W: Scenery<Material = L::Material>,
    {
        let shown = engine.shown();
        let config = *engine.config();
        let view = engine.view();
        engine.land.measure_shores(&shown);
        self.shadows.set_light(sky.shadows);
        for area in engine.land.changes() {
            self.shadows.erase(&engine.land, area);
        }
        self.shadows.update(&engine.land, &shown, seconds);
        self.grade.set_target(sky.grade);
        let grade = self.grade.advance(seconds);

        let land = &engine.land;
        let screen = (engine.screen().width, engine.screen().height);
        let mut queue = queue;
        self.ground((land, &config), &shown, view, screen, &mut queue);
        let placed: Vec<Placed<'_>> = actors
            .iter()
            .filter_map(|actor| self.place(&config, actor, view))
            .collect();
        let subject = placed.iter().find(|placed| placed.actor.followed);
        self.entities((land, &config), &shown, subject, view, seconds, &mut queue);
        for placed in &placed {
            self.actor((land, &config), placed, sky, view, &mut queue);
        }

        self.light_up((land, &config), subject, sky, grade, view, seconds);
        self.target.resize(screen.0 as f32, screen.1 as f32);
        self.target.begin();
        clear_background(config.background);
        let material = self.scene.as_ref().map(SceneMaterial::material);
        draw_sorted(&mut self.atlas, material, &mut queue);

        let (foot, level) = subject.map_or_else(
            || ((engine.camera.x + 0.5, engine.camera.y + 0.5), 0.0),
            |placed| (placed.foot, placed.actor.at.elevation),
        );
        let feet = GridPoint {
            x: foot.0,
            y: foot.1,
        };
        let frame = DepthFrame::new(view, level, screen.1 as f32, feet);
        let frame = frame.with_config(&config.grade.depth);
        if let Some((map, material)) = &mut self.depth {
            map.resize(screen.0 as f32, screen.1 as f32);
            map.begin(material, &frame);
            draw_depth(&mut self.atlas, &queue, &frame);
            map.end();
        }
        let look = FrameLook {
            grade,
            night: sky.night,
            depth: self.depth.as_ref().map(|(map, _)| (map, &frame)),
            ..FrameLook::default()
        };
        self.target.present(self.last_pass.as_ref(), &look);
    }

    /// Queues the blocks of the `shown` chunks and the shadows on them.
    fn ground<W>(
        &self,
        (land, config): (&Land<W>, &EngineConfig),
        shown: &[ChunkCoord],
        view: ProjectionConfig,
        screen: (f64, f64),
        queue: &mut Vec<SpriteDraw>,
    ) where
        W: Scenery<Material = L::Material>,
    {
        let shaded = Shaded {
            land,
            shadows: &self.shadows,
        };
        for &chunk in shown {
            let columns = land.chunks().terrain().chunk(chunk).unwrap_or_default();
            let with = (&shaded, &self.look);
            collect_blocks_with(&config.blocks, with, columns, view, screen, queue);
            self.shadows.collect_ground(chunk, columns, view, queue);
            self.shadows.collect_faces(chunk, view, queue);
        }
    }

    /// Queues the entities of the `shown` chunks; those that hide `subject` fade.
    fn entities<W: Scenery>(
        &mut self,
        (land, config): (&Land<W>, &EngineConfig),
        shown: &[ChunkCoord],
        subject: Option<&Placed<'_>>,
        view: ProjectionConfig,
        seconds: f32,
        queue: &mut Vec<SpriteDraw>,
    ) {
        self.fades.begin(f64::from(seconds) * 1000.0);
        let subject = subject.map(|placed| Occludee {
            area: placed.area,
            key: placed.key,
        });
        let layer = config.layers.entities;
        for &chunk in shown {
            for entity in land.chunks().entities(chunk).unwrap_or_default() {
                let sprite = land.standing_of(entity);
                let cell = (
                    f64::from(sprite.cell.x) + 0.5,
                    f64::from(sprite.cell.y) + 0.5,
                );
                let anchor = point_of(cell, sprite.elevation, view);
                let found = self.atlas.standing(sprite.source, anchor, view.tile_width);
                let Some((frame, layout)) = found.filter(|found| SpriteAtlas::on_screen(found.1))
                else {
                    continue;
                };
                let standing = Standing {
                    layout,
                    mask: self.atlas.cover_mask(sprite.source),
                    cell,
                    elevation: sprite.elevation,
                    anchor,
                    footprint: sprite.footprint,
                    bleed: config.layers.bleed,
                };
                let hiding = land.content().steps_aside(entity)
                    && subject.as_ref().is_some_and(|subject| {
                        standing.hides(&config.occlusion, subject, layer, view)
                    });
                let opacity = if hiding || !self.fades.is_idle() {
                    let id = format!("{},{}", sprite.cell.x, sprite.cell.y);
                    self.fades.opacity(&id, hiding) as f32
                } else {
                    1.0
                };
                let shade = self.shadows.shade_on(chunk, sprite.cell);
                let pieces = standing.pieces(view);
                let whole = pieces.len() == 1;
                let nearest = scene_key(cell.0, cell.1, sprite.elevation, layer, view.tile_height);
                for ((x, y), band) in pieces {
                    let key = scene_key(x, y, sprite.elevation, layer, view.tile_height);
                    let band = (!whole).then_some(band);
                    let mut draw = match (shade.clone(), band) {
                        (Some(shade), None) => {
                            SpriteDraw::shaded(key, ATLAS_TEXTURE, frame, layout, shade)
                        }
                        (Some(shade), Some(band)) => {
                            SpriteDraw::shaded_band(key, ATLAS_TEXTURE, frame, layout, shade, band)
                        }
                        (None, band) => SpriteDraw::band(key, ATLAS_TEXTURE, frame, layout, band),
                    };
                    if !whole {
                        draw.focus = Focus::Spanning {
                            depth: nearest.depth,
                        };
                    }
                    queue.push(draw.see_through(opacity));
                }
            }
        }
    }

    /// Lays `actor` out on the screen, or nothing if the atlas lacks its artwork.
    fn place<'a>(
        &self,
        config: &EngineConfig,
        actor: &'a Actor<'a>,
        view: ProjectionConfig,
    ) -> Option<Placed<'a>> {
        let (texture, frame, ink) = actor.find(&self.atlas)?;
        let foot = (actor.at.x + 0.5, actor.at.y + 0.5);
        let feet = point_of(foot, actor.feet(), view);
        let layer = config.layers.actors;
        Some(Placed {
            actor,
            art: SilhouetteArt { texture, frame },
            area: ink_layout(feet, ink, view.tile_width),
            feet,
            foot,
            key: scene_key(foot.0, foot.1, actor.feet(), layer, view.tile_height),
        })
    }

    /// Queues an actor and its shadow.
    fn actor<W: Scenery>(
        &self,
        (land, config): (&Land<W>, &EngineConfig),
        placed: &Placed<'_>,
        sky: Sky,
        view: ProjectionConfig,
        queue: &mut Vec<SpriteDraw>,
    ) {
        let Placed {
            actor,
            art,
            area,
            feet,
            foot,
            key,
        } = *placed;
        if actor.shadow {
            let (right, bottom) = (area.x + area.width, area.y + area.height);
            let caster = SilhouetteCaster {
                quad: [
                    (area.x, area.y),
                    (right, area.y),
                    (right, bottom),
                    (area.x, bottom),
                ],
                feet: (feet.x, feet.y),
                foot,
                elevation: actor.feet(),
            };
            let light = (land, sky.shadows, Some(&self.shadows));
            push_silhouette_shadow(&config.silhouettes, light, (art, &caster), view, queue);
        }
        let receiver = receiver_of(area, feet, foot, actor.feet());
        let draw = match self.shadows.shade_moving(land, &receiver) {
            Some(shade) => SpriteDraw::shaded(key, art.texture, art.frame, area, shade),
            None => SpriteDraw::whole(key, art.texture, art.frame, area),
        };
        let mut draw = draw.tinted_by(actor.tint);
        if actor.followed {
            draw.focus = Focus::Subject;
        }
        queue.push(draw);
    }

    /// Sets the light and the water of the frame.
    fn light_up<W: Scenery>(
        &mut self,
        (land, config): (&Land<W>, &EngineConfig),
        subject: Option<&Placed<'_>>,
        sky: Sky,
        grade: crate::presentation::PhaseGrade,
        view: ProjectionConfig,
        seconds: f32,
    ) {
        let wading = subject.map(|placed| placed.actor.at).filter(|at| {
            let cell = column_of(GridPoint { x: at.x, y: at.y });
            at.height <= 0.0 && land.water_at(cell).is_some()
        });
        let body = wading.map(|at| ((at.x + 0.5) as f32, (at.y + 0.5) as f32));
        self.wake.advance(seconds * 1000.0, body);
        let Some(scene) = &self.scene else {
            return;
        };
        let light = SceneLight {
            sun: grade.sun,
            moon: sky.night,
            relief: grade.relief,
            shade: grade.shade,
            lamps: None,
        };
        let screen = (
            macroquad::prelude::screen_width(),
            macroquad::prelude::screen_height(),
        );
        scene.set_light(&light, screen);
        scene.set_water(&SceneWater {
            seconds: get_time() as f32,
            wake: &self.wake.points(),
            view,
            level: config.water_level,
        });
    }
}

#[cfg(test)]
#[path = "picture.test.rs"]
mod tests;
