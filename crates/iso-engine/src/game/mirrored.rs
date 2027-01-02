use iso_engine_core::projection::{ProjectionConfig, ScreenPoint};

use super::{EngineConfig, Land, Scenery};
use crate::reflections::{Reflected, ReflectionSprite, push_reflection};
use crate::sprites::{SpriteAtlas, SpriteDraw};

/// What the water shows of something that stands by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mirrored<'a> {
    /// Nothing.
    Nothing,
    /// Its own artwork upside down, which is right for what is thin where it touches the ground.
    Standing,
    /// The artwork of this name, already drawn as the water shows it.
    Artwork(&'a str),
}

/// Queues what the water of `land` shows of `sprite`.
pub(super) fn push_mirrored<W: Scenery>(
    (land, config): (&Land<W>, &EngineConfig),
    atlas: &SpriteAtlas,
    (sprite, mirrored): (&ReflectionSprite, Mirrored<'_>),
    view: ProjectionConfig,
    queue: &mut Vec<SpriteDraw>,
) {
    let own = (*sprite, Reflected::Standing);
    let (sprite, reflected) = match mirrored {
        Mirrored::Nothing => return,
        Mirrored::Standing => own,
        Mirrored::Artwork(source) => drawn_for_water(atlas, source, sprite, view).unwrap_or(own),
    };
    let water_at = |x, y| land.water_at(iso_engine_core::grid::WorldCoord { x, y });
    let shown = (&sprite, reflected);
    push_reflection(&config.reflections, water_at, shown, view, queue);
}

/// The sprite of `source`, drawn for the water, where `sprite` stands.
fn drawn_for_water(
    atlas: &SpriteAtlas,
    source: &str,
    sprite: &ReflectionSprite,
    view: ProjectionConfig,
) -> Option<(ReflectionSprite, Reflected)> {
    let feet: ScreenPoint = sprite.feet;
    let (frame, layout) = atlas.standing(source, feet, view.tile_width)?;
    let texture = atlas.asset(source)?.texture;
    let drawn = ReflectionSprite {
        texture,
        frame,
        layout,
        ..*sprite
    };
    Some((drawn, Reflected::AsDrawn))
}

#[cfg(test)]
#[path = "mirrored.test.rs"]
mod tests;
