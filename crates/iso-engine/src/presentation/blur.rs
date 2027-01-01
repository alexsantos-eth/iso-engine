/// A blur of the whole scene that comes and goes, for what is behind an open menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BlurFade {
    /// Radius once it is complete, in pixels of the scene.
    pub radius: f32,
    /// Milliseconds from sharp to complete, and back.
    pub fade_ms: f32,
}

impl BlurFade {
    /// A soft blur in a fifth of a second.
    pub const DEFAULT: Self = Self {
        radius: 7.0,
        fade_ms: 180.0,
    };

    /// The radius a frame of `frame_ms` after it was `radius`, on its way to complete if `on`, or to sharp.
    pub fn step(&self, radius: f32, on: bool, frame_ms: f64) -> f32 {
        let step = self.radius * frame_ms as f32 / self.fade_ms;
        if on {
            (radius + step).min(self.radius)
        } else {
            (radius - step).max(0.0)
        }
    }
}

impl Default for BlurFade {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "blur.test.rs"]
mod tests;
