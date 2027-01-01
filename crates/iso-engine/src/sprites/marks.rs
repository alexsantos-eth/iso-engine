use macroquad::prelude::*;

/// `normal.z` of a vertex drawn from the bound texture, which is every sprite.
pub const SPRITE: f32 = 0.0;

/// `normal.z` of a vertex whose colour is coverage read from the shadow atlas.
pub const SHADOW: f32 = 1.0;

/// `normal.x` of a sprite vertex drawn from a texture other than the atlas (a sheet of poses).
pub const UNLIT: f32 = 1.0;

/// `normal.x` of a sprite vertex drawn from a sheet that carries its own normal map on the right half.
pub const SHEET_NORMALS: f32 = 2.0;

/// `normal.x` of a vertex of a block of terrain drawn from the shared atlas.
pub const TERRAIN: f32 = 3.0;

/// `normal.x` of a vertex of a clay blob drawn lit (a leaf, a drop of water, a fly): it has no map.
pub const BLOB: f32 = 8.0;

/// The `normal.x` of a lit blob vertex with `strength` (clamped to 0..=7): the flag and an eighth.
pub fn blob_flag(strength: f32) -> f32 {
    BLOB + strength.clamp(0.0, 7.0) / 8.0
}

/// The `(normal.y, normal.z)` of a lit blob vertex that faces the left face by `left`.
pub fn blob_weights(left: f32, right: f32) -> (f32, f32) {
    (left, right * 0.4)
}

/// `normal.x` of a vertex of the top of a cell of water: the shader paints it whole, from `uv`.
pub const WATER: f32 = 5.0;

/// `normal.x` of the foam the shore lays over a cell of water, after what the water mirrors.
pub const FOAM: f32 = 6.0;

/// `normal.x` of the foam that climbs the vertical face of the bank at the water's edge.
pub const WALL_FOAM: f32 = 7.0;

/// Where `normal.y` of a sprite vertex starts when it is a reflection.
pub const WOBBLE: f32 = 10.0;

/// One vertex of the scene: a point, where to read the bound texture, a colour.
pub fn vertex(
    position: (f32, f32),
    uv: (f32, f32),
    colour: Color,
    map_uv: (f32, f32),
    kind: f32,
) -> Vertex {
    Vertex {
        position: vec3(position.0, position.1, 0.0),
        uv: vec2(uv.0, uv.1),
        color: colour.into(),
        normal: vec4(map_uv.0, map_uv.1, kind, 0.0),
    }
}

/// How a sprite the player stands behind is thinned out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Veil {
    /// What the vertex colour's alpha is multiplied by.
    pub alpha: f32,
    /// The share of the sprite's pixels the shader drops, carried in `normal.w`.
    pub dither: f32,
}

impl Veil {
    /// The veil that leaves a sprite `opacity` of itself; `dithered` says whether the scene material is bound.
    pub fn of(opacity: f32, dithered: bool) -> Self {
        let opacity = if opacity.is_nan() {
            1.0
        } else {
            opacity.clamp(0.0, 1.0)
        };
        if dithered {
            Self {
                alpha: 1.0,
                dither: 1.0 - opacity,
            }
        } else {
            Self {
                alpha: opacity,
                dither: 0.0,
            }
        }
    }

    /// `vertex` with this veil laid over it.
    pub fn over(self, mut vertex: Vertex) -> Vertex {
        vertex.normal.w = self.dither;
        vertex.color[3] = (f32::from(vertex.color[3]) * self.alpha).round() as u8;
        vertex
    }
}

#[cfg(test)]
#[path = "marks.test.rs"]
mod tests;
