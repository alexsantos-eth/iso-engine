use iso_engine_core::actors::RenderPosition;
use iso_engine_core::assets::{InkBox, SpriteFrame};
use macroquad::prelude::{Color, WHITE};

use super::Shine;
use crate::sprites::SpriteAtlas;

/// The artwork of an actor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ActorArt<'a> {
    /// A sprite of the atlas, by its name.
    Sprite(&'a str),
    /// A pose of a sheet.
    Pose {
        /// The name of the sheet.
        sheet: &'a str,
        /// The row, which is the way the actor faces.
        facing: usize,
        /// The column, which is the moment of its animation.
        pose: usize,
    },
}

/// Someone or something that moves, as it is drawn in one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Actor<'a> {
    /// What it looks like.
    pub art: ActorArt<'a>,
    /// Where it is: what [`render_position`](iso_engine_core::actors::Walker::render_position) gives.
    pub at: RenderPosition,
    /// The colour its artwork is multiplied by.
    pub tint: Color,
    /// Whether the camera follows it. Only the first one counts.
    pub followed: bool,
    /// Whether the camera goes up with its feet, as in a climb, and not only with the ground under them.
    pub climbing: bool,
    /// Whether it throws a shadow.
    pub shadow: bool,
    /// Whether the water shows it.
    pub mirrored: bool,
    /// The light it carries, if any.
    pub shine: Option<Shine>,
}

/// An actor's artwork found in an atlas: its texture, its frame there and where it stands on a tile.
pub(super) type FoundArt = (usize, SpriteFrame, InkBox);

impl<'a> Actor<'a> {
    /// An actor drawn with `art`, which the camera does not follow.
    pub const fn new(art: ActorArt<'a>, at: RenderPosition) -> Self {
        Self {
            art,
            at,
            tint: WHITE,
            followed: false,
            climbing: false,
            shadow: true,
            mirrored: true,
            shine: None,
        }
    }

    /// The same one, followed by the camera.
    pub const fn followed(self) -> Self {
        Self {
            followed: true,
            ..self
        }
    }

    /// The same one, carrying a light.
    pub const fn shining(self, shine: Shine) -> Self {
        Self {
            shine: Some(shine),
            ..self
        }
    }

    /// The level of its feet, in blocks.
    pub fn feet(&self) -> f64 {
        self.at.elevation + self.at.height
    }

    /// Its artwork in `atlas`, or `None` if it is not there.
    pub(super) fn find(&self, atlas: &SpriteAtlas) -> Option<FoundArt> {
        match self.art {
            ActorArt::Sprite(source) => {
                let asset = atlas.asset(source)?;
                Some((asset.texture, asset.frame, asset.ink?))
            }
            ActorArt::Pose {
                sheet,
                facing,
                pose,
            } => {
                let sheet = atlas.sheet(sheet)?;
                Some((sheet.texture, sheet.frame(facing, pose), sheet.ink))
            }
        }
    }
}

#[cfg(test)]
#[path = "actor.test.rs"]
mod tests;
