use macroquad::prelude::*;

/// The shadows of the clouds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CloudConfig {
    /// Tiles the pattern repeats over, along both axes of the screen.
    pub period: f64,
    /// How dark it is. Clouds are one flat shade, so those that overlap never add up.
    pub opacity: f32,
    /// How fast it drifts, in tiles per second: across the screen and down it.
    pub drift: (f64, f64),
}

impl CloudConfig {
    /// Large, slow and faint clouds.
    pub const DEFAULT: Self = Self {
        period: 12.0,
        opacity: 0.18,
        drift: (2.0 / 40.0, 0.5 / 20.0),
    };

    /// The drift `elapsed_ms` later, each axis wrapped into one period.
    fn drift_after(&self, drift: (f64, f64), elapsed_ms: f64) -> (f64, f64) {
        (
            (drift.0 + self.drift.0 * elapsed_ms / 1000.0) % self.period,
            (drift.1 + self.drift.1 * elapsed_ms / 1000.0) % self.period,
        )
    }
}

impl Default for CloudConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// The drifting pattern of cloud shadows.
pub struct CloudShadows {
    config: CloudConfig,
    texture: Texture2D,
    /// How far the pattern has drifted, in tiles: `x` across the screen, `y` down it.
    drift: (f64, f64),
}

impl CloudShadows {
    /// The engine's clouds, painted by `texture`: white with the clouds in its alpha, and able to repeat.
    pub fn new(texture: Texture2D) -> Self {
        Self::with_config(CloudConfig::DEFAULT, texture)
    }

    /// The clouds `config` describes, painted by `texture`.
    pub fn with_config(config: CloudConfig, texture: Texture2D) -> Self {
        texture.set_filter(FilterMode::Linear);
        Self {
            config,
            texture,
            drift: (0.0, 0.0),
        }
    }

    /// Moves the clouds on by `elapsed_ms` of real time.
    pub fn advance(&mut self, elapsed_ms: f64) {
        self.drift = self.config.drift_after(self.drift, elapsed_ms);
    }

    /// Draws the clouds over a `screen`, where the world starts at `origin` and a tile measures `tile`.
    pub fn draw(&self, origin: (f64, f64), tile: (f64, f64), screen: (f64, f64)) {
        let period = (self.config.period * tile.0, self.config.period * tile.1);
        let colour = Color::new(0.0, 0.0, 0.0, self.config.opacity);
        for (x, y) in cloud_copies(
            (
                origin.0 - self.drift.0 * tile.0,
                origin.1 - self.drift.1 * tile.1,
            ),
            period,
            screen,
        ) {
            draw_texture_ex(
                &self.texture,
                x as f32,
                y as f32,
                colour,
                DrawTextureParams {
                    dest_size: Some(vec2(period.0 as f32, period.1 as f32)),
                    ..Default::default()
                },
            );
        }
    }
}

/// Where each copy of the pattern goes to cover a `screen`.
fn cloud_copies(anchor: (f64, f64), period: (f64, f64), screen: (f64, f64)) -> Vec<(f64, f64)> {
    if !(period.0 > 0.0 && period.1 > 0.0) {
        return Vec::new();
    }
    let start = |anchor: f64, period: f64| anchor - (anchor / period).ceil() * period;
    let (first_x, first_y) = (start(anchor.0, period.0), start(anchor.1, period.1));
    let mut copies = Vec::new();
    let mut y = first_y;
    while y < screen.1 {
        let mut x = first_x;
        while x < screen.0 {
            copies.push((x, y));
            x += period.0;
        }
        y += period.1;
    }
    copies
}

#[cfg(test)]
#[path = "clouds.test.rs"]
mod tests;
