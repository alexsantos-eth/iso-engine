mod atlas;
mod clump;
mod config;
mod draw;
mod glow;
/// What a vertex tells the scene shader in its `normal`, and how to make one.
pub mod marks;
mod meshes;
mod queue;
mod shade;

pub use atlas::{ATLAS_TEXTURE, SheetAsset, SpriteAsset, SpriteAtlas};
pub use clump::ClumpConfig;
pub use config::SpriteConfig;
pub use draw::{DrawKind, SilhouetteCorners, SpriteDraw};
pub use glow::{GlowQuad, hide_behind_scene};
pub use queue::{draw_depth, draw_sorted};
pub use shade::ShadeLattice;
