use std::rc::Rc;

use iso_engine_core::actors::column_of;
use iso_engine_core::assets::{SpriteLayout, ink_layout, sway_cut};
use iso_engine_core::grid::{ChunkCoord, WorldCoord};
use iso_engine_core::lighting::{BoxMetrics, SilhouetteCaster};
use iso_engine_core::maker::CellDressing;
use iso_engine_core::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_block};
use iso_engine_core::scene_order::{DrawKey, Occludee, OcclusionFades, scene_key};
use iso_engine_core::terrain::TerrainColumn;
use iso_engine_core::water::{Wake, WaterCell};
use iso_engine_core::wind::sway_phase;
use macroquad::prelude::{clear_background, warn};

use super::lit::{Lit, Moment};
use super::mirrored::push_mirrored;
use super::standing::{Piece, Standing};
use super::{Actor, Artwork, Engine, EngineConfig, Ghost, Land, Mirrored, Scenery, Sky};
use crate::blocks::{BlockLook, BlockWorld, collect_blocks_with};
use crate::gpu::ShaderError;
use crate::lights::GlowMaterial;
use crate::presentation::{
    DepthFrame, DepthMap, DepthMaterial, Focus, FrameLook, GradeMaterial, GradeTransition,
    SceneTarget, ScreenEffect,
};
use crate::reflections::ReflectionSprite;
use crate::scene::{SceneLight, SceneMaterial, SceneWater};
use crate::shadows::{BakedShadows, SilhouetteArt, push_silhouette_shadow, receiver_of};
use crate::sprites::{ShadeLattice, SpriteAtlas, SpriteDraw, draw_depth, draw_sorted};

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
    night: f32,
    lit: Lit,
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

    fn dressing_at(&self, cell: WorldCoord) -> CellDressing {
        self.land.dressing().at(cell)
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
    area: SpriteLayout,
    feet: ScreenPoint,
    foot: (f64, f64),
    key: DrawKey,
}

/// How a frame looks at the world: its projection, the size of the screen, its clock and the seconds it lasted.
type Frame = (ProjectionConfig, (f64, f64), f64, f32);

/// `pieces` of `layout` cut at the height where it bends, the parts over it leaning `lean` pixels.
fn swayed(pieces: Vec<Piece>, layout: SpriteLayout, cut: f64, lean: f64) -> Vec<Piece> {
    let bent = pieces.iter().flat_map(|&(cell, band)| {
        let still = sway_cut(band, layout, cut, 0.0, false);
        let leaning = sway_cut(band, layout, cut, lean, true);
        [still, leaning]
            .into_iter()
            .flatten()
            .map(move |band| (cell, band))
    });
    let bent: Vec<Piece> = bent.collect();
    if bent.is_empty() { pieces } else { bent }
}

/// `loaded`, or nothing and a warning that says what the picture goes without.
fn or_without<T>(loaded: Result<T, ShaderError>, what: &str) -> Option<T> {
    loaded
        .inspect_err(|error| {
            warn!("the picture goes without {}: {}", what, error);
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
        let mut atlas = artwork.atlas;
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
        if depth.is_some() {
            atlas.set_glow_material(or_without(GlowMaterial::load(), "covered light"));
        }
        Self {
            atlas,
            look: artwork.look,
            scene: or_without(scene, "light or water"),
            shadows,
            target: SceneTarget::new(width, height),
            last_pass: or_without(last_pass, "its last pass"),
            depth,
            grade: GradeTransition::with_seconds(sky.grade, config.grade_seconds),
            night: sky.night,
            lit: Lit::new(config, (width, height)),
            fades: OcclusionFades::with_config(config.occlusion),
            wake: Wake::with_config(config.wake),
        }
    }

    /// Whether the chunks on screen have all their shadows, and the light is that of its moment.
    pub(super) fn settled<W: Scenery>(&self, engine: &Engine<W>) -> bool {
        self.grade.is_settled() && self.shadows.settled(&engine.land, &engine.shown())
    }

    /// Draws a frame: the world of `engine`, its `actors`, its `ghosts` and what the game put in `queue`.
    pub(super) fn draw<W>(
        &mut self,
        engine: &mut Engine<W>,
        (actors, ghosts): (&[Actor<'_>], &[Ghost<'_>]),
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
        let step = seconds / config.grade_seconds.max(f32::EPSILON);
        self.night += (sky.night - self.night).clamp(-step, step);
        let moment = Moment {
            grade: self.grade.advance(seconds),
            night: self.night,
            seconds,
        };

        let land = &engine.land;
        let screen = (engine.screen().width, engine.screen().height);
        let mut queue = queue;
        self.ground((land, &config), &shown, view, screen, &mut queue);
        let placed: Vec<Placed<'_>> = actors
            .iter()
            .filter_map(|actor| self.place(&config, actor, view))
            .collect();
        let subject = placed.iter().find(|placed| placed.actor.followed);
        self.shine(
            (land, &config),
            &engine.lit_chunks(),
            actors,
            moment,
            view,
            &mut queue,
        );
        let frame = (view, screen, engine.clock_ms(), seconds);
        self.entities((land, &config), &shown, subject, frame, &mut queue);
        for placed in &placed {
            self.actor((land, &config), placed, sky, view, &mut queue);
        }
        for ghost in ghosts {
            if let Some(ground) = land.column_at(ghost.cell) {
                let ghost = (ghost, f64::from(ground.elevation));
                let layer = config.layers.entities;
                config
                    .ghosts
                    .push(&self.atlas, ghost, layer, view, &mut queue);
            }
        }

        self.lit.take_glows(&mut queue);
        self.light_up((land, &config), subject, moment, frame);
        let pixels = (screen.0 as f32, screen.1 as f32);
        self.target.resize(pixels.0, pixels.1);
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
        let depth = self.depth.as_ref().map(|(map, _)| (map, &frame));
        let covering = depth.filter(|_| self.last_pass.is_some());
        let covered = self.lit.draw_covered(&mut self.atlas, pixels, covering);
        let look = FrameLook {
            grade: moment.grade,
            night: moment.night,
            depth,
            glow: covered.then(|| self.lit.covered()),
            lamps: self.lit.glow(),
            ..FrameLook::default()
        };
        self.target.present(self.last_pass.as_ref(), &look);
        self.lit.draw_left(&mut self.atlas, &queue);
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

    /// Finds the lights of the world and queues the shadows they throw.
    fn shine<W: Scenery>(
        &mut self,
        (land, config): (&Land<W>, &EngineConfig),
        chunks: &[ChunkCoord],
        actors: &[Actor<'_>],
        moment: Moment,
        view: ProjectionConfig,
        queue: &mut Vec<SpriteDraw>,
    ) {
        let carried = actors.iter().filter_map(|actor| {
            let (x, y) = (actor.at.x + 0.5, actor.at.y + 0.5);
            let shine = actor.shine?;
            Some(shine.spot(GridPoint { x, y }, actor.feet(), &config.lamps))
        });
        let with = (land, config);
        self.lit.gather(with, chunks, carried, &self.shadows);
        self.lit.cast(with, moment, &mut self.shadows, view, queue);
    }

    /// Queues the entities of the `shown` chunks; those that hide `subject` fade.
    fn entities<W: Scenery>(
        &mut self,
        (land, config): (&Land<W>, &EngineConfig),
        shown: &[ChunkCoord],
        subject: Option<&Placed<'_>>,
        (view, screen, clock_ms, seconds): Frame,
        queue: &mut Vec<SpriteDraw>,
    ) {
        self.fades.begin(f64::from(seconds) * 1000.0);
        let subject = subject.map(|placed| Occludee {
            area: placed.area,
            key: placed.key,
        });
        let layer = config.layers.entities;
        let zoom = view.tile_width / config.tile.tile_width;
        for &chunk in shown {
            let by_water = land.is_by_water(chunk);
            for entity in land.chunks().entities(chunk).unwrap_or_default() {
                let sprite = land.standing_of(entity);
                let cell = (
                    f64::from(sprite.cell.x) + 0.5,
                    f64::from(sprite.cell.y) + 0.5,
                );
                let anchor = point_of(cell, sprite.elevation, view);
                let Some(asset) = self.atlas.asset(sprite.source) else {
                    continue;
                };
                let (texture, frame) = (asset.texture, asset.frame);
                let Some(ink) = asset.ink else {
                    continue;
                };
                let layout = ink_layout(anchor, ink, view.tile_width);
                if by_water && config.reflections.may_show(layout, anchor.y, view, screen) {
                    let mirrored = ReflectionSprite {
                        texture,
                        frame,
                        layout,
                        feet: anchor,
                        elevation: sprite.elevation,
                        lift: 0.0,
                    };
                    let shown = (&mirrored, land.content().mirrored(entity));
                    push_mirrored((land, config), &self.atlas, shown, view, queue);
                }
                if !SpriteAtlas::on_screen(layout) {
                    continue;
                }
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
                let mut pieces = standing.pieces(view);
                if let Some(sway) = asset.sway {
                    let strength =
                        config.wind.strength * land.content().wind_at(sprite.cell) * zoom;
                    let phase = sway_phase(&format!("{},{}", sprite.cell.x, sprite.cell.y));
                    let lean = config.wind.sway(&sway, phase, clock_ms, strength);
                    pieces = swayed(pieces, layout, sway.cut, lean);
                }
                let whole = pieces.len() == 1;
                let nearest = scene_key(cell.0, cell.1, sprite.elevation, layer, view.tile_height);
                for ((x, y), band) in pieces {
                    let key = scene_key(x, y, sprite.elevation, layer, view.tile_height);
                    let band = (!whole).then_some(band);
                    let mut draw = match (shade.clone(), band) {
                        (Some(shade), None) => {
                            SpriteDraw::shaded(key, texture, frame, layout, shade)
                        }
                        (Some(shade), Some(band)) => {
                            SpriteDraw::shaded_band(key, texture, frame, layout, shade, band)
                        }
                        (None, band) => SpriteDraw::band(key, texture, frame, layout, band),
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

    /// Queues an actor, its shadow and its reflection.
    fn actor<W: Scenery>(
        &self,
        (land, config): (&Land<W>, &EngineConfig),
        placed: &Placed<'_>,
        sky: Sky,
        view: ProjectionConfig,
        queue: &mut Vec<SpriteDraw>,
    ) {
        let home = land.chunks().grid().chunk_of(column_of(GridPoint {
            x: placed.actor.at.x,
            y: placed.actor.at.y,
        }));
        if placed.actor.mirrored && land.is_by_water(home) {
            let sprite = ReflectionSprite {
                texture: placed.art.texture,
                frame: placed.art.frame,
                layout: placed.area,
                feet: placed.feet,
                elevation: placed.actor.feet(),
                lift: placed.actor.at.height,
            };
            let shown = (&sprite, Mirrored::Standing);
            push_mirrored((land, config), &self.atlas, shown, view, queue);
        }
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
        moment: Moment,
        (view, _, clock_ms, _): Frame,
    ) {
        let Moment {
            grade,
            night,
            seconds,
        } = moment;
        let wading = subject.map(|placed| placed.actor.at).filter(|at| {
            let cell = column_of(GridPoint { x: at.x, y: at.y });
            at.height <= 0.0 && land.water_at(cell).is_some()
        });
        let body = wading.map(|at| ((at.x + 0.5) as f32, (at.y + 0.5) as f32));
        self.wake.advance(seconds * 1000.0, body);
        let screen = (
            macroquad::prelude::screen_width(),
            macroquad::prelude::screen_height(),
        );
        self.lit.paint(config, moment, view, screen);
        let Some(scene) = &self.scene else {
            return;
        };
        let light = SceneLight {
            sun: grade.sun,
            moon: night,
            relief: grade.relief,
            shade: grade.shade,
            lamps: self.lit.aim(),
        };
        scene.set_light(&light, screen);
        scene.set_water(&SceneWater {
            seconds: (clock_ms / 1000.0) as f32,
            wake: &self.wake.points(),
            view,
            level: config.water_level,
        });
    }
}

#[cfg(test)]
#[path = "picture.test.rs"]
mod tests;
