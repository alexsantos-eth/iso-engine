use std::rc::Rc;

use iso_engine_core::assets::{SpriteBand, SpriteFrame, SpriteLayout};
use iso_engine_core::projection::{ScreenPoint, VoxelFaces};
use iso_engine_core::scene_order::DrawKey;
use macroquad::prelude::*;

use super::{GlowQuad, ShadeLattice};
use crate::presentation::Focus;

/// What one queued draw puts on the screen.
pub enum DrawKind {
    /// A sprite, whole or cut to the band that stands on one cell of its footprint.
    Sprite {
        /// Which texture the frame is cut from; [`ATLAS_TEXTURE`](super::ATLAS_TEXTURE) is the atlas.
        texture: usize,
        /// The pixels of the artwork.
        frame: SpriteFrame,
        /// Where the whole artwork goes on the screen.
        layout: SpriteLayout,
        /// The piece to show, when the sprite is cut across its footprint.
        band: Option<SpriteBand>,
        /// What the artwork is multiplied by.
        tint: Color,
        /// How much of itself it keeps, from 0 to 1: less than 1 when it hides the player.
        opacity: f32,
    },
    /// A sprite darkened by the shadows that fall on it.
    Shaded {
        /// Which texture the frame is cut from; [`ATLAS_TEXTURE`](super::ATLAS_TEXTURE) is the atlas.
        texture: usize,
        /// The pixels of the artwork.
        frame: SpriteFrame,
        /// Where the whole artwork goes on the screen.
        layout: SpriteLayout,
        /// How much light each part of it gets.
        shade: Rc<ShadeLattice>,
        /// The piece to show, when the sprite is cut across its footprint.
        band: Option<SpriteBand>,
        /// What the lit artwork is multiplied by; a band ignores it.
        tint: Color,
        /// How much of itself it keeps, from 0 to 1.
        opacity: f32,
    },
    /// A sprite drawn into a quad of its own instead of an upright rectangle, such as a body that leans.
    Leaning {
        /// Which texture the frame is cut from; [`ATLAS_TEXTURE`](super::ATLAS_TEXTURE) is the atlas.
        texture: usize,
        /// The pixels of the artwork.
        frame: SpriteFrame,
        /// The corners on the screen, from the one nearest the camera, clockwise.
        corners: [(f64, f64); 4],
        /// The shadows that fall on it, if any.
        shade: Option<Rc<ShadeLattice>>,
    },
    /// The baked shadow on the top of one cell. It needs the scene material.
    GroundShadow {
        /// The corners on the screen, from the one nearest the camera, clockwise.
        corners: [(f64, f64); 4],
        /// Where each corner reads the shadow map.
        map_uv: [(f32, f32); 4],
        /// How dark it is, from 0 to 1.
        opacity: f32,
    },
    /// What the water of one cell mirrors of a sprite.
    Reflection {
        /// Which texture the frame is cut from; [`ATLAS_TEXTURE`](super::ATLAS_TEXTURE) is the atlas.
        texture: usize,
        /// The pixels of the artwork.
        frame: SpriteFrame,
        /// The piece on the screen: a convex fan from its first corner.
        points: Vec<(f64, f64)>,
        /// Where each corner reads the artwork, from 0 to 1.
        uv: Vec<(f64, f64)>,
        /// The tint and opacity of the reflection.
        colour: Color,
    },
    /// The top of one cell of water. Only the scene material can paint it.
    Water {
        /// The corners on the screen, from the one nearest the camera, clockwise.
        corners: [(f64, f64); 4],
        /// The world position of each corner, in cells.
        world: [(f32, f32); 4],
        /// How far each corner is from the shore, in cells.
        shore: [f32; 4],
    },
    /// The foam of the shore over one cell of water, drawn after the reflections.
    Foam {
        /// The corners on the screen, from the one nearest the camera, clockwise.
        corners: [(f64, f64); 4],
        /// The world position of each corner, in cells.
        world: [(f32, f32); 4],
        /// How far each corner is from the shore, in cells.
        shore: [f32; 4],
    },
    /// The foam of a wave on the side of the bank.
    WallFoam {
        /// The corners on the screen, from the one nearest the camera, clockwise.
        corners: [(f64, f64); 4],
        /// How far along the bank, and how high, each corner is.
        along: [(f32, f32); 4],
    },
    /// One particle: a small round blob or a little cloud.
    Voxel {
        /// The faces of the block it fills, on the screen.
        faces: VoxelFaces,
        /// The colours of the top, the left and the right.
        colours: [Color; 3],
        /// How strongly the light of the scene shades it, where 1 is as a sprite; `None` draws it as it is.
        lit: Option<f32>,
        /// The seed of its cloud, where 0 is the plain one; `None` is a blob.
        cloud: Option<u32>,
    },
    /// Light over the scene, such as a flame or a window.
    Glow {
        /// The quads it is made of.
        quads: Vec<GlowQuad>,
        /// Its colour.
        colour: Color,
        /// Whether what is in front hides it, except for the artwork it comes out of.
        hidden_by_scene: Option<Option<SpriteFrame>>,
    },
    /// The baked shadow on a side of the ground.
    FaceShadow {
        /// The corners on the screen, from the one nearest the camera, clockwise.
        corners: [(f64, f64); 4],
        /// How much light each part of it gets.
        shade: Rc<ShadeLattice>,
        /// How dark it is, from 0 to 1.
        opacity: f32,
    },
    /// The part of a shadow that falls on one cell, in the shape of the artwork that casts it.
    Silhouette {
        /// Which texture the frame is cut from; [`ATLAS_TEXTURE`](super::ATLAS_TEXTURE) is the atlas.
        texture: usize,
        /// The pixels of the artwork.
        frame: SpriteFrame,
        /// The piece on the screen: a convex fan from its first corner.
        points: Vec<(f64, f64)>,
        /// Where each corner reads the artwork, from 0 to 1.
        uv: Vec<(f64, f64)>,
        /// How dark each corner is.
        alphas: Vec<f32>,
    },
    /// A soft round shadow on the ground, dark in the middle and clear at the rim.
    GroundEllipse {
        /// Its middle on the screen.
        centre: ScreenPoint,
        /// Its width before the shear.
        width: f64,
        /// Its height before the shear.
        height: f64,
        /// How dark its middle is.
        alpha: f32,
        /// The matrix that stretches it away from the light.
        shear: [[f64; 2]; 2],
        /// The tops of the cells it may show on; empty shows it whole.
        clip: Vec<[(f64, f64); 4]>,
    },
}

/// What a silhouette piece is made of: its screen corners, where each reads the art, and its darkness.
pub type SilhouetteCorners = (Vec<(f64, f64)>, Vec<(f64, f64)>, Vec<f32>);

/// One draw queued for this frame.
pub struct SpriteDraw {
    /// What it sorts by.
    pub key: DrawKey,
    /// How the depth of field reads it.
    pub focus: Focus,
    /// What it draws.
    pub kind: DrawKind,
}

impl SpriteDraw {
    /// A draw of `kind` that sorts by `key` and stands on the ground.
    pub fn new(key: DrawKey, kind: DrawKind) -> Self {
        Self {
            key,
            focus: Focus::Standing,
            kind,
        }
    }

    /// A whole sprite, which is everything that stands on a single cell.
    pub fn whole(key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout) -> Self {
        Self::tinted(key, texture, frame, layout, WHITE)
    }

    /// The same draw as a block of terrain whose top is at `top`, for the depth of field.
    pub fn on_surface(mut self, top: f64) -> Self {
        self.focus = Focus::Surface { top };
        self
    }

    /// A whole sprite multiplied by `tint`.
    pub fn tinted(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        tint: Color,
    ) -> Self {
        Self::new(
            key,
            DrawKind::Sprite {
                texture,
                frame,
                layout,
                band: None,
                tint,
                opacity: 1.0,
            },
        )
    }

    /// The same sprite keeping `opacity` of itself; any other draw is left as it is.
    pub fn see_through(mut self, opacity: f32) -> Self {
        if let DrawKind::Sprite { opacity: own, .. } | DrawKind::Shaded { opacity: own, .. } =
            &mut self.kind
        {
            *own = opacity;
        }
        self
    }

    /// Leaves a reflection with `share` of its opacity; any other draw is left as it is.
    pub fn fade_reflection(&mut self, share: f32) {
        if let DrawKind::Reflection { colour, .. } = &mut self.kind {
            colour.a *= share;
        }
    }

    /// The same sprite multiplied by `tint`; any other draw is left as it is.
    pub fn tinted_by(mut self, tint: Color) -> Self {
        self.tint_with(tint);
        self
    }

    /// Tints a sprite in place; any other draw is left as it is.
    pub fn tint_with(&mut self, tint: Color) {
        if let DrawKind::Sprite { tint: own, .. } | DrawKind::Shaded { tint: own, .. } =
            &mut self.kind
        {
            *own = tint;
        }
    }

    /// The band of a sprite that stands on one cell of its footprint.
    pub fn band(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        band: Option<SpriteBand>,
    ) -> Self {
        Self::new(
            key,
            DrawKind::Sprite {
                texture,
                frame,
                layout,
                band,
                tint: WHITE,
                opacity: 1.0,
            },
        )
    }

    /// A whole sprite darkened by the shadows that fall on it.
    pub fn shaded(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        shade: Rc<ShadeLattice>,
    ) -> Self {
        Self::new(
            key,
            DrawKind::Shaded {
                texture,
                frame,
                layout,
                shade,
                band: None,
                tint: WHITE,
                opacity: 1.0,
            },
        )
    }

    /// A sprite stretched over the quad `corners`.
    pub fn leaning(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        corners: [(f64, f64); 4],
        shade: Option<Rc<ShadeLattice>>,
    ) -> Self {
        Self::new(
            key,
            DrawKind::Leaning {
                texture,
                frame,
                corners,
                shade,
            },
        )
    }

    /// The band of a sprite on one cell, darkened by the shadows that fall on it.
    pub fn shaded_band(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        layout: SpriteLayout,
        shade: Rc<ShadeLattice>,
        band: SpriteBand,
    ) -> Self {
        Self::new(
            key,
            DrawKind::Shaded {
                texture,
                frame,
                layout,
                shade,
                band: Some(band),
                tint: WHITE,
                opacity: 1.0,
            },
        )
    }

    /// The top of a cell of water.
    pub fn water(
        key: DrawKey,
        corners: [(f64, f64); 4],
        world: [(f32, f32); 4],
        shore: [f32; 4],
    ) -> Self {
        Self::new(
            key,
            DrawKind::Water {
                corners,
                world,
                shore,
            },
        )
    }

    /// The foam of the shore over a cell of water.
    pub fn foam(
        key: DrawKey,
        corners: [(f64, f64); 4],
        world: [(f32, f32); 4],
        shore: [f32; 4],
    ) -> Self {
        Self::new(
            key,
            DrawKind::Foam {
                corners,
                world,
                shore,
            },
        )
    }

    /// The foam of a wave on the side of the bank.
    pub fn wall_foam(key: DrawKey, corners: [(f64, f64); 4], along: [(f32, f32); 4]) -> Self {
        Self::new(key, DrawKind::WallFoam { corners, along })
    }

    /// The baked shadow on the top of a cell.
    pub fn ground_shadow(
        key: DrawKey,
        corners: [(f64, f64); 4],
        map_uv: [(f32, f32); 4],
        opacity: f32,
    ) -> Self {
        Self::new(
            key,
            DrawKind::GroundShadow {
                corners,
                map_uv,
                opacity,
            },
        )
    }

    /// What one cell of water mirrors of a sprite.
    pub fn reflection(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        points: Vec<(f64, f64)>,
        uv: Vec<(f64, f64)>,
        colour: Color,
    ) -> Self {
        Self::new(
            key,
            DrawKind::Reflection {
                texture,
                frame,
                points,
                uv,
                colour,
            },
        )
    }

    /// A particle that fills `faces`.
    pub fn voxel(key: DrawKey, faces: VoxelFaces, colours: [Color; 3]) -> Self {
        Self::new(
            key,
            DrawKind::Voxel {
                faces,
                colours,
                lit: None,
                cloud: None,
            },
        )
    }

    /// Light of `colour` over `quads`.
    pub fn glow(key: DrawKey, quads: Vec<GlowQuad>, colour: Color) -> Self {
        Self::new(
            key,
            DrawKind::Glow {
                quads,
                colour,
                hidden_by_scene: None,
            },
        )
    }

    /// The same glow, hidden by what is in front of it except for the artwork `own` it comes out of.
    pub fn hidden_by_scene(mut self, own: Option<SpriteFrame>) -> Self {
        if let DrawKind::Glow {
            hidden_by_scene, ..
        } = &mut self.kind
        {
            *hidden_by_scene = Some(own);
        }
        self
    }

    /// The same particle shaded by the light of the scene, `strength` times as much as a sprite.
    pub fn lit(mut self, strength: f32) -> Self {
        if let DrawKind::Voxel { lit, .. } = &mut self.kind {
            *lit = Some(strength);
        }
        self
    }

    /// The same particle as a little cloud, for smoke, steam or dust.
    pub fn cloud(mut self) -> Self {
        if let DrawKind::Voxel { cloud, .. } = &mut self.kind {
            *cloud = Some(0);
        }
        self
    }

    /// The same particle as a cloud of the shape `seed` grows, so that no two puffs look alike.
    pub fn cloud_seeded(mut self, seed: u32) -> Self {
        if let DrawKind::Voxel { cloud, .. } = &mut self.kind {
            *cloud = Some(seed.max(1));
        }
        self
    }

    /// The baked shadow on a side of the ground.
    pub fn face_shadow(
        key: DrawKey,
        corners: [(f64, f64); 4],
        shade: Rc<ShadeLattice>,
        opacity: f32,
    ) -> Self {
        Self::new(
            key,
            DrawKind::FaceShadow {
                corners,
                shade,
                opacity,
            },
        )
    }

    /// The part of a shadow that falls on one cell, in the shape of the artwork.
    pub fn silhouette(
        key: DrawKey,
        texture: usize,
        frame: SpriteFrame,
        (points, uv, alphas): SilhouetteCorners,
    ) -> Self {
        Self::new(
            key,
            DrawKind::Silhouette {
                texture,
                frame,
                points,
                uv,
                alphas,
            },
        )
    }

    /// A soft round shadow on the ground, sheared by `shear` and cut to the cells of `clip`.
    pub fn ground_ellipse(
        key: DrawKey,
        centre: ScreenPoint,
        width: f64,
        height: f64,
        alpha: f32,
        shear: [[f64; 2]; 2],
        clip: Vec<[(f64, f64); 4]>,
    ) -> Self {
        Self::new(
            key,
            DrawKind::GroundEllipse {
                centre,
                width,
                height,
                alpha,
                shear,
                clip,
            },
        )
    }
}

#[cfg(test)]
#[path = "draw.test.rs"]
mod tests;
