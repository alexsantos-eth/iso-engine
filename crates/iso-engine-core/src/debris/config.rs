/// How things come apart, fall and go together. Lengths are columns, heights are blocks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DebrisConfig {
    /// Milliseconds from the blast until the last piece is gone.
    pub duration_ms: f64,
    /// Milliseconds from the blast until the pieces start to fade and shrink.
    pub fade_at_ms: f64,
    /// Share of its size a piece shrinks to as it goes, and grows from as it arrives.
    pub min_scale: f64,
    /// Blocks per second squared the pieces fall at.
    pub gravity: f64,
    /// Share of its falling speed a piece keeps when it bounces.
    pub bounce: f64,
    /// Share of its sideways speed a piece keeps when it bounces.
    pub slide: f64,
    /// Slowest and fastest columns per second the pieces fly out at.
    pub speed: (f64, f64),
    /// Lowest and highest blocks per second they are thrown up at.
    pub throw: (f64, f64),
    /// Blocks per second of throw added for each block of height a piece stood at.
    pub throw_per_block: f64,
    /// Widest turn away from straight out, in radians, half to each side.
    pub scatter: f64,
    /// Seconds of one step of a fall over terrain, more than zero.
    pub fall_step: f64,
    /// Seconds after which a falling piece rests wherever it is.
    pub fall_limit: f64,
    /// Blocks per second under which a piece stays down instead of bouncing.
    pub rest_speed: f64,
    /// Share of its sideways speed a piece keeps when a taller column turns it back.
    pub wall_bounce: f64,
    /// Share of its sideways speed a piece keeps when it lands in water.
    pub water_drag: f64,
    /// Milliseconds a piece waits for each block of height when it goes together.
    pub build_delay_ms: f64,
    /// Share of its flight a piece takes to grow and turn solid when it goes together.
    pub build_fade_in: f64,
}

impl DebrisConfig {
    /// The engine's own values.
    pub const DEFAULT: Self = Self {
        duration_ms: 1900.0,
        fade_at_ms: 1300.0,
        min_scale: 0.55,
        gravity: 22.0,
        bounce: 0.3,
        slide: 0.4,
        speed: (0.8, 2.2),
        throw: (2.4, 4.4),
        throw_per_block: 0.35,
        scatter: 0.7,
        fall_step: 1.0 / 120.0,
        fall_limit: 4.0,
        rest_speed: 0.9,
        wall_bounce: 0.35,
        water_drag: 0.15,
        build_delay_ms: 320.0,
        build_fade_in: 0.35,
    };
}

impl Default for DebrisConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How many units of the model make a tile and a block.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModelUnits {
    /// Units along the side of a tile.
    pub per_tile: f64,
    /// Units in a block of height.
    pub per_block: f64,
}

impl ModelUnits {
    /// The engine's own values, those of its modelling kit.
    pub const DEFAULT: Self = Self {
        per_tile: 128.0,
        per_block: 85.0,
    };
}

impl Default for ModelUnits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
