/// How big the stick is and where it rests, in pixels of a screen of the reference height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickLayoutConfig {
    /// Height of the screen these sizes are for; on others they grow or shrink with it.
    pub screen_height: f32,
    /// The least and the most they shrink and grow.
    pub scale: (f32, f32),
    /// From the centre of the stick at rest to the right and to the bottom edges.
    pub margin: f32,
    /// How far the knob goes from the centre.
    pub radius: f32,
    /// Radius of the knob.
    pub knob_radius: f32,
}

impl StickLayoutConfig {
    /// The default sizes.
    pub const DEFAULT: Self = Self {
        screen_height: 600.0,
        scale: (0.75, 1.4),
        margin: 96.0,
        radius: 60.0,
        knob_radius: 28.0,
    };

    /// The stick of a screen of `width` by `height` pixels.
    pub fn at(&self, width: f32, height: f32) -> StickLayout {
        let scale = (height / self.screen_height).clamp(self.scale.0, self.scale.1);
        let margin = self.margin * scale;
        StickLayout {
            rest: (width - margin, height - margin),
            radius: self.radius * scale,
            knob_radius: self.knob_radius * scale,
        }
    }
}

impl Default for StickLayoutConfig {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// Where the stick rests on a screen and how big it is, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StickLayout {
    /// Its centre while nobody touches it.
    pub rest: (f32, f32),
    /// How far the knob goes from the centre.
    pub radius: f32,
    /// Radius of the knob.
    pub knob_radius: f32,
}

#[cfg(test)]
#[path = "layout.test.rs"]
mod tests;
