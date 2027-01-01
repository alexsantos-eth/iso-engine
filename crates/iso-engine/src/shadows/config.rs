use iso_engine_core::grid::ChunkGrid;
use iso_engine_core::lighting::{
    FireShadowConfig, GroundBakeConfig, GroundRayConfig, SHADE_COLUMNS, SHADE_ROWS,
    SHADOW_MAP_MARGIN, SHADOW_MAP_PIXELS_PER_TILE,
};

/// How much of a chunk is done in one piece of work. Smaller pieces keep closer to the budget of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BakeSteps {
    /// Rows of texels sent to the GPU.
    pub upload_rows: u32,
    /// Columns looked at for shadow.
    pub columns: usize,
    /// Standing sprites shaded.
    pub sprites: usize,
    /// Exposed sides of the ground shaded.
    pub faces: usize,
}

impl BakeSteps {
    /// Pieces of well under a millisecond on a phone.
    pub const DEFAULT: Self = Self {
        upload_rows: 204,
        columns: 128,
        sprites: 16,
        faces: 8,
    };
}

impl Default for BakeSteps {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The shadows fires throw, planned every frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CastFireConfig {
    /// How far a fire reaches and how long its shadows run.
    pub reach: FireShadowConfig,
    /// Texels of a shadow per tile.
    pub pixels_per_tile: u32,
    /// Side of the square of the atlas each shadow takes, in texels. As many as fit across it are drawn.
    pub slot_texels: u32,
    /// The darkest a shadow gets next to a fire of full brightness.
    pub opacity: f32,
    /// Strength under which a shadow is not drawn.
    pub faintest: f32,
    /// Seconds a shadow takes to appear when something comes into reach.
    pub fade_seconds: f32,
    /// Radius of the blur that rounds its corners, in texels.
    pub soften_texels: u32,
    /// Shadows kept to be used again before all are forgotten.
    pub kept: usize,
}

impl CastFireConfig {
    /// Dark, short shadows that fade in quickly.
    pub const DEFAULT: Self = Self {
        reach: FireShadowConfig::DEFAULT,
        pixels_per_tile: 24,
        slot_texels: 256,
        opacity: 0.7,
        faintest: 0.02,
        fade_seconds: 0.6,
        soften_texels: 1,
        kept: 256,
    };
}

impl Default for CastFireConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How the shadows of the world are baked and drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BakedShadowConfig {
    /// The chunks of the world.
    pub grid: ChunkGrid,
    /// Texels of a chunk's map per tile.
    pub pixels_per_tile: u32,
    /// Tiles a map reaches past its chunk, at least as wide as the blur.
    pub margin: i32,
    /// Maps along each side of the atlas: its square is how many chunks may be on screen at once.
    pub slots_across: u32,
    /// Milliseconds a frame may spend baking.
    pub budget_ms: f64,
    /// How much is done in each piece of that work.
    pub steps: BakeSteps,
    /// Seconds the shadows take to appear after the sun has moved.
    pub fade_seconds: f32,
    /// The layer of a cell the shadows are drawn in: over the ground, under what stands on it.
    pub layer: i32,
    /// How the shadows on the ground look.
    pub ground: GroundBakeConfig,
    /// How the ground shades itself.
    pub rays: GroundRayConfig,
    /// Blocks down an exposed side of the ground that receive shadows.
    pub face_depth: f64,
    /// Parts an exposed side is divided in, across and down.
    pub face_parts: u32,
    /// Parts a standing sprite is divided in to receive shadows, across and down.
    pub standing_parts: (u32, u32),
    /// Parts a moving sprite is divided in, across and down.
    pub moving_parts: (u32, u32),
    /// The shadows of the fires.
    pub fire: CastFireConfig,
}

impl BakedShadowConfig {
    /// Sharp shadows for up to nine chunks on screen, within two milliseconds a frame.
    pub const DEFAULT: Self = Self {
        grid: ChunkGrid::DEFAULT,
        pixels_per_tile: SHADOW_MAP_PIXELS_PER_TILE,
        margin: SHADOW_MAP_MARGIN,
        slots_across: 3,
        budget_ms: 2.0,
        steps: BakeSteps::DEFAULT,
        fade_seconds: 0.6,
        layer: 1,
        ground: GroundBakeConfig::DEFAULT,
        rays: GroundRayConfig::DEFAULT,
        face_depth: 10.0,
        face_parts: 3,
        standing_parts: (6, 10),
        moving_parts: (SHADE_COLUMNS, SHADE_ROWS),
        fire: CastFireConfig::DEFAULT,
    };

    /// How many chunks have room in the atlas: the most that should be on screen at once.
    pub const fn chunks(&self) -> usize {
        (self.slots_across * self.slots_across) as usize
    }
}

impl Default for BakedShadowConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How far in something is after `elapsed` of `duration` seconds, from 0 to 1, easing at both ends.
pub(super) fn eased(elapsed: f32, duration: f32) -> f32 {
    if duration <= 0.0 {
        return 1.0;
    }
    let t = (elapsed / duration).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
