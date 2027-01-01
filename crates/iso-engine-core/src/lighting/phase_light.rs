use super::ShadowProjection;

/// The sun of one phase of the day, and how strongly its shadows read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseLight {
    /// Where its shadows fall.
    pub shadow: ShadowProjection,
    /// How much of their opacity is left, from 0 to 1.
    pub shadow_strength: f64,
}

impl PhaseLight {
    /// The opacity its shadows are drawn with.
    pub fn opacity(&self) -> f64 {
        self.shadow.alpha * self.shadow_strength
    }
}

#[cfg(test)]
#[path = "phase_light.test.rs"]
mod tests;
