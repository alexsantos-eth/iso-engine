use iso_engine_core::camera::{
    CAMERA_FOLLOW_HALF_LIFE_MS, CameraBounds, CameraLimits, ChunkViewConfig, FocusConfig,
};
use iso_engine_core::projection::ProjectionConfig;
use iso_engine_core::scene_order::OcclusionConfig;
use iso_engine_core::simulation::{DEFAULT_MAX_FRAME_MS, STEP_MS, StepperOptions};
use iso_engine_core::sound::HearingConfig;
use iso_engine_core::water::{ShoreConfig, WakeConfig};
use iso_engine_core::wind::WindConfig;
use iso_engine_core::world::StreamConfig;
use macroquad::prelude::Color;

use super::GhostStyle;
use crate::blocks::BlockConfig;
use crate::lights::LampConfig;
use crate::presentation::{GradeConfig, GradeTransition};
use crate::reflections::ReflectionStyle;
use crate::scene::SceneConfig;
use crate::shadows::{BakedShadowConfig, SilhouetteStyle};

/// How the camera of a game looks at its world.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraConfig {
    /// The zoom a game starts at.
    pub zoom: f64,
    /// How far it goes and zooms.
    pub limits: CameraLimits,
    /// Milliseconds it takes to cover half the way to who it follows.
    pub follow_half_life_ms: f64,
    /// How it goes up and down with them.
    pub focus: FocusConfig,
    /// Blocks over the level 0 that anything may reach, to know what is on screen.
    pub rise: f64,
    /// Blocks under the level 0 that the ground may reach.
    pub drop: f64,
}

impl CameraConfig {
    /// Close to the player, in a world with no end.
    pub const DEFAULT: Self = Self {
        zoom: 1.0,
        limits: CameraLimits {
            min_zoom: 0.5,
            max_zoom: 2.0,
            bounds: CameraBounds {
                min_x: f64::MIN,
                min_y: f64::MIN,
                max_x: f64::MAX,
                max_y: f64::MAX,
            },
        },
        follow_half_life_ms: CAMERA_FOLLOW_HALF_LIFE_MS,
        focus: FocusConfig::DEFAULT,
        rise: ChunkViewConfig::DEFAULT.rise,
        drop: ChunkViewConfig::DEFAULT.drop,
    };
}

impl Default for CameraConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How the world of a game is kept in memory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LandConfig {
    /// The chunks around the player.
    pub stream: StreamConfig,
    /// How the distance to the shore is measured.
    pub shore: ShoreConfig,
    /// Cells from its anchor that the largest entity reaches.
    pub entity_reach: i32,
    /// Milliseconds of a frame that placing entities may take in a browser, which has no threads.
    pub placing_ms: f64,
    /// Cells around a change whose shadows are made again.
    pub shadow_reach: i32,
}

impl LandConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        stream: StreamConfig::DEFAULT,
        shore: ShoreConfig::DEFAULT,
        entity_reach: 4,
        placing_ms: 2.0,
        shadow_reach: 8,
    };
}

impl Default for LandConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How what stands on the world is laid over its ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerConfig {
    /// The layer of a cell that entities are drawn in.
    pub entities: i32,
    /// The layer of a cell that actors are drawn in.
    pub actors: i32,
    /// Pixels the parts of an entity of several cells overlap, so that no line shows between them.
    pub bleed: f64,
}

impl LayerConfig {
    /// The engine's own values: over the ground, its shadows and its foam.
    pub const DEFAULT: Self = Self {
        entities: 3,
        actors: 3,
        bleed: 0.5,
    };
}

impl Default for LayerConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Every value an [`Engine`](super::Engine) works with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EngineConfig {
    /// A block on the screen, at a zoom of 1; its origin is not used.
    pub tile: ProjectionConfig,
    /// How time is cut into steps.
    pub time: StepperOptions,
    /// The camera.
    pub camera: CameraConfig,
    /// The world in memory.
    pub land: LandConfig,
    /// What is drawn over what.
    pub layers: LayerConfig,
    /// The blocks of the ground.
    pub blocks: BlockConfig,
    /// The light on things and the look of the water.
    pub scene: SceneConfig,
    /// The level of the water, in blocks.
    pub water_level: f64,
    /// What stirs the water.
    pub wake: WakeConfig,
    /// What the water shows of what is by it.
    pub reflections: ReflectionStyle,
    /// The wind, which sways the artwork that says how in the manifest.
    pub wind: WindConfig,
    /// How the lights of entities and actors shine.
    pub lamps: LampConfig,
    /// How far things are heard.
    pub hearing: HearingConfig,
    /// The shadows of the ground and of entities.
    pub shadows: BakedShadowConfig,
    /// The shadows of actors.
    pub silhouettes: SilhouetteStyle,
    /// What turns see-through to let the player be seen.
    pub occlusion: OcclusionConfig,
    /// How what is not there yet is shown.
    pub ghosts: GhostStyle,
    /// The last pass over the picture.
    pub grade: GradeConfig,
    /// Seconds the light takes to change from one moment of the day to the next.
    pub grade_seconds: f32,
    /// Whether what is far from the player is blurred.
    pub depth_of_field: bool,
    /// The colour where there is no world.
    pub background: Color,
}

impl EngineConfig {
    /// The engine's own values, each one that of its own system.
    pub const DEFAULT: Self = Self {
        tile: ProjectionConfig {
            tile_width: 64.0,
            tile_height: 32.0,
            elevation_step: Some(20.0),
            origin_x: 0.0,
            origin_y: 0.0,
        },
        time: StepperOptions {
            step_ms: STEP_MS,
            max_frame_ms: DEFAULT_MAX_FRAME_MS,
            time_scale: 1.0,
        },
        camera: CameraConfig::DEFAULT,
        land: LandConfig::DEFAULT,
        layers: LayerConfig::DEFAULT,
        blocks: BlockConfig::DEFAULT,
        scene: SceneConfig::DEFAULT,
        water_level: -1.0,
        wake: WakeConfig::DEFAULT,
        reflections: ReflectionStyle::DEFAULT,
        wind: WindConfig::DEFAULT,
        lamps: LampConfig::DEFAULT,
        hearing: HearingConfig::DEFAULT,
        shadows: BakedShadowConfig::DEFAULT,
        silhouettes: SilhouetteStyle::DEFAULT,
        occlusion: OcclusionConfig::DEFAULT,
        ghosts: GhostStyle::DEFAULT,
        grade: GradeConfig::DEFAULT,
        grade_seconds: GradeTransition::SECONDS,
        depth_of_field: true,
        background: Color::new(0.145, 0.204, 0.275, 1.0),
    };

    /// The height of a block on the screen, at a zoom of 1.
    pub fn block_height(&self) -> f64 {
        let tile = self.tile;
        tile.elevation_step.unwrap_or(tile.tile_height / 2.0)
    }
}

impl Default for EngineConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
