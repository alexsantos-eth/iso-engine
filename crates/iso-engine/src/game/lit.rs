use iso_engine_core::grid::ChunkCoord;
use iso_engine_core::projection::{GridPoint, ProjectionConfig};
use macroquad::prelude::get_time;

use super::{EngineConfig, Land, Scenery};
use crate::lights::{GlowTarget, Lamp, LampSpot, LightMap, LightView};
use crate::presentation::{DepthFrame, DepthMap, PhaseGrade};
use crate::shadows::{BakedShadows, FireCaster, FireSource};
use crate::sprites::{DrawKind, SpriteAtlas, SpriteDraw, draw_sorted, hide_behind_scene};

/// Everything that gives light in a frame, and the maps that the shaders read it from.
pub(super) struct Lit {
    map: LightMap,
    target: GlowTarget,
    spots: Vec<LampSpot>,
    casters: Vec<FireCaster>,
    shaping: Vec<Lamp>,
    shown: bool,
    glows: Vec<SpriteDraw>,
    time_ms: f64,
}

/// The light a frame is seen under.
#[derive(Clone, Copy)]
pub(super) struct Moment {
    /// The colour of the moment.
    pub(super) grade: PhaseGrade,
    /// How much of a night it is.
    pub(super) night: f32,
    /// Seconds since the last frame.
    pub(super) seconds: f32,
}

impl Lit {
    /// Nothing lit, on a screen of `screen` pixels.
    pub(super) fn new(config: &EngineConfig, screen: (f32, f32)) -> Self {
        Self {
            map: LightMap::with_config(config.grade.lights),
            target: GlowTarget::new(screen.0, screen.1),
            spots: Vec::new(),
            casters: Vec::new(),
            shaping: Vec::new(),
            shown: false,
            glows: Vec::new(),
            time_ms: get_time() * 1000.0,
        }
    }

    /// Finds what shines in `chunks`, besides the `carried` lights, and what throws a shadow next to it.
    pub(super) fn gather<W: Scenery>(
        &mut self,
        (land, config): (&Land<W>, &EngineConfig),
        chunks: &[ChunkCoord],
        carried: impl Iterator<Item = LampSpot>,
        shadows: &BakedShadows,
    ) {
        self.spots.clear();
        self.spots.extend(carried);
        self.casters.clear();
        let entities = chunks
            .iter()
            .flat_map(|&chunk| land.chunks().entities(chunk).unwrap_or_default());
        for entity in entities {
            let sprite = land.standing_of(entity);
            if let Some(volume) = shadows.volume_of(sprite.source) {
                let cell = sprite.cell;
                self.casters.push(FireCaster { volume, cell });
            }
            if let Some(shine) = land.content().shine(entity) {
                let (across, along) = sprite.footprint.size();
                let middle = GridPoint {
                    x: f64::from(sprite.cell.x) + f64::from(across) / 2.0,
                    y: f64::from(sprite.cell.y) + f64::from(along) / 2.0,
                };
                let spot = shine.spot(middle, sprite.elevation, &config.lamps);
                self.spots.push(spot);
            }
        }
    }

    /// Plans and queues the shadows that the lights throw at night.
    pub(super) fn cast<W: Scenery>(
        &self,
        (land, config): (&Land<W>, &EngineConfig),
        moment: Moment,
        shadows: &mut BakedShadows,
        view: ProjectionConfig,
        queue: &mut Vec<SpriteDraw>,
    ) {
        let strength = config.lamps.response(&moment.grade) * moment.night;
        let fires: Vec<FireSource> = self
            .spots
            .iter()
            .filter(|_| strength > 0.0)
            .map(|spot| {
                let flicker = if spot.steady {
                    1.0
                } else {
                    config.lamps.flicker(self.time_ms, spot.phase())
                };
                let intensity = strength * spot.light * flicker;
                let (x, y) = (spot.x, spot.y);
                FireSource { x, y, intensity }
            })
            .collect();
        shadows.plan_fires(&self.casters, &fires, moment.seconds);
        let level_at = |cell| {
            land.column_at(cell)
                .map(|column| f64::from(column.elevation))
        };
        shadows.collect_fires(level_at, view, queue);
    }

    /// Paints the maps of the frame.
    pub(super) fn paint(
        &mut self,
        config: &EngineConfig,
        moment: Moment,
        view: ProjectionConfig,
        screen: (f32, f32),
    ) {
        self.time_ms += f64::from(moment.seconds) * 1000.0;
        let response = config.lamps.response(&moment.grade);
        let lamps = config
            .lamps
            .lamps(&self.spots, self.time_ms, view, response, screen);
        let on = LightView {
            screen,
            tile: (view.tile_width as f32, view.tile_height as f32),
        };
        self.shaping = Lamp::dimmed(&lamps, moment.night);
        self.map.paint_aim(&self.shaping, &[], on);
        self.map.paint_glow(&lamps, &[], on, response);
        self.shown = !lamps.is_empty();
    }

    /// The lamps that shape what faces them, or `None` when nothing is lit or it is day.
    pub(super) fn aim(&self) -> Option<&LightMap> {
        (!self.shaping.is_empty()).then_some(&self.map)
    }

    /// The pools and halos of the lamps, or `None` when nothing is lit.
    pub(super) fn glow(&self) -> Option<&LightMap> {
        self.shown.then_some(&self.map)
    }

    /// Takes the light out of `queue`, which is drawn apart.
    pub(super) fn take_glows(&mut self, queue: &mut Vec<SpriteDraw>) {
        let is_light = |draw: &mut SpriteDraw| matches!(draw.kind, DrawKind::Glow { .. });
        self.glows.clear();
        self.glows.extend(queue.extract_if(.., is_light));
    }

    /// Draws the light on a texture, covered by what is in front; says whether there was any.
    pub(super) fn draw_covered(
        &mut self,
        atlas: &mut SpriteAtlas,
        screen: (f32, f32),
        depth: Option<(&DepthMap, &DepthFrame)>,
    ) -> bool {
        let Some((map, frame)) = depth else {
            return false;
        };
        if self.glows.is_empty() || !atlas.aim_glow(map, frame) {
            return false;
        }
        self.target.resize(screen.0, screen.1);
        self.target.begin();
        draw_sorted(atlas, None, &mut self.glows);
        atlas.release_glow();
        self.glows.clear();
        true
    }

    /// The light that was drawn covered, for the last pass to add.
    pub(super) const fn covered(&self) -> &GlowTarget {
        &self.target
    }

    /// Draws on the screen the light that is left, for a device that cannot tell what covers it pixel by pixel.
    pub(super) fn draw_left(&mut self, atlas: &mut SpriteAtlas, scene: &[SpriteDraw]) {
        if self.glows.is_empty() {
            return;
        }
        hide_behind_scene(atlas, scene, &mut self.glows);
        draw_sorted(atlas, None, &mut self.glows);
        self.glows.clear();
    }
}

#[cfg(test)]
#[path = "lit.test.rs"]
mod tests;
