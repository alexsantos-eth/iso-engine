use super::config::{StepConfig, WanderConfig};
use crate::random::RandomStream;

/// Salt that keeps the stream of the looks apart from the one a creature wanders with.
const LOOK_SALT: u64 = 0x6c6f_6f6b;

/// What tells one kind of creature from another; usually an enum of the game.
pub trait Species: Copy {
    /// How it wanders.
    fn wander(&self) -> WanderConfig {
        WanderConfig::DEFAULT
    }

    /// How its steps over stairs, ledges and edges go.
    fn steps(&self) -> StepConfig {
        StepConfig::DEFAULT
    }

    /// Side and height of its body at scale one, in blocks.
    fn body(&self) -> (f64, f64) {
        (0.2, 0.4)
    }

    /// The tints and sizes it comes in.
    fn looks(&self) -> LookRule {
        LookRule::DEFAULT
    }
}

/// The tints and sizes a species comes in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookRule {
    /// Tints of its artwork, as `0xRRGGBB`; none leaves it as drawn.
    pub tints: &'static [u32],
    /// Smallest and largest it is drawn, as a share of its artwork.
    pub scale: (f64, f64),
}

/// How one creature looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// What its artwork is multiplied by, as `0xRRGGBB`.
    pub tint: u32,
    /// Its size, as a share of its artwork.
    pub scale: f64,
}

impl LookRule {
    /// The engine's own values: as drawn.
    pub const DEFAULT: Self = Self {
        tints: &[0xff_ff_ff],
        scale: (1.0, 1.0),
    };

    /// The look of the creature `id`: always the same.
    pub fn look_of(&self, id: u64) -> Look {
        let (small, large) = self.scale;
        let mut random = RandomStream::new(id ^ LOOK_SALT);
        let coat = (random.roll() * self.tints.len() as f64) as usize;
        let last = self.tints.len().saturating_sub(1);
        Look {
            tint: self
                .tints
                .get(coat.min(last))
                .copied()
                .unwrap_or(0xff_ff_ff),
            scale: small + (large - small) * random.roll(),
        }
    }
}

impl Default for LookRule {
    fn default() -> Self {
        Self::DEFAULT
    }
}

#[cfg(test)]
#[path = "species.test.rs"]
mod tests;
