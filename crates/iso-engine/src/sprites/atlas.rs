use std::collections::HashMap;

use iso_engine_core::assets::{
    ATLAS_PAGE_ROWS, AssetEntry, AssetManifest, InkBox, SpriteFrame, SpriteLayout, SwayParams,
    artwork_key, ink_layout,
};
use iso_engine_core::projection::ScreenPoint;
use iso_engine_core::scene_order::CoverMask;
use macroquad::prelude::*;

use super::clump::Clumps;
use super::glow::GlowCorner;
use super::{SpriteConfig, marks};
use crate::lights::GlowMaterial;
use crate::presentation::{DepthFrame, DepthStamp};

/// The shared atlas, which is the texture of everything that is not a sheet of player poses.
pub const ATLAS_TEXTURE: usize = 0;

/// The rasterized atlas plus the lookup from an asset to its frame, by [`artwork_key`].
pub struct SpriteAtlas {
    /// The values it draws with.
    pub(super) config: SpriteConfig,
    /// The shapes of the particles.
    pub(super) clumps: Clumps,
    /// Every texture the manifest names, the first page of the shared atlas first.
    textures: Vec<Texture2D>,
    /// The texture of each page of the shared atlas, stacked end to end: a frame's `y` says which one.
    pub(super) pages: Vec<Texture2D>,
    /// Where each page sits in its texture, in pixels: pages that share one texture draw in one batch.
    origins: Vec<(u32, u32)>,
    /// The page that holds the white patch.
    pub(super) white_page: usize,
    /// Which of those textures carry their normal map on the right half.
    sheet_normals: Vec<bool>,
    /// The sprites, by [`artwork_key`].
    by_artwork: HashMap<String, SpriteAsset>,
    /// The sheets of poses, by [`artwork_key`].
    sheets: HashMap<String, SheetAsset>,
    /// The middle of the white patch in the shared atlas, in texture coordinates.
    pub(super) white: Option<(f32, f32)>,
    /// Where each sprite of the shared atlas is solid, by [`artwork_key`].
    masks: HashMap<String, CoverMask>,
    /// The same masks by the frame they were measured from, for a draw that only knows its frame.
    frame_masks: HashMap<(u32, u32, u32, u32), CoverMask>,
    /// The one mesh every draw is built in: Macroquad copies its vertices into the batch.
    pub(super) scratch: Mesh,
    /// The welded corners of the glow in hand, kept so its storage is reused.
    pub(super) welded: Vec<GlowCorner>,
    /// The depth the draw in hand writes, while the depth pass is drawing.
    pub(super) stamp: Option<DepthStamp>,
    /// What light at night is drawn with so it hides behind the scene, once the game loads it.
    pub(super) glow_material: Option<GlowMaterial>,
    /// Whether the glow material is aimed at this frame's depth map.
    pub(super) glow_aimed: bool,
    /// Whether the glow material is the one drawing right now.
    pub(super) glow_bound: bool,
    /// The depth frame of the frame being drawn, for the glow's own depth.
    pub(super) glow_frame: Option<DepthFrame>,
    /// The depth span of the glow in hand, for the material to compare with the depth map.
    pub(super) glow_span: Option<Vec3>,
}

/// What the manifest knows about one sprite: the pixels, and where they belong.
#[derive(Clone, Copy)]
pub struct SpriteAsset {
    /// Its pixels.
    pub frame: SpriteFrame,
    /// The artwork's place in the world, for everything the pipeline could measure.
    pub ink: Option<InkBox>,
    /// Which of the atlas's textures the frame is cut from.
    pub texture: usize,
    /// How the wind sways it, when it does.
    pub sway: Option<SwayParams>,
}

/// A sheet of poses: one texture, one row per facing and one column per pose.
#[derive(Clone)]
pub struct SheetAsset {
    /// Where its poses stand on the tile.
    pub ink: InkBox,
    /// Which of the textures its frames are cut from.
    pub texture: usize,
    columns: usize,
    rows: usize,
    frames: Vec<SpriteFrame>,
    poses: Vec<String>,
}

impl SheetAsset {
    /// The frame of pose `pose` in `facing`'s row, both wrapped around the sheet.
    pub fn frame(&self, facing: usize, pose: usize) -> SpriteFrame {
        let (facing, pose) = (facing % self.rows, pose % self.columns);
        self.frames[facing * self.columns + pose]
    }

    /// How many facings it is drawn in.
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// How many poses a row holds.
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// The names the artwork gives its columns, where it names them (a jump's phases); empty for a numbered cycle.
    pub fn poses(&self) -> &[String] {
        &self.poses
    }
}

impl SpriteAtlas {
    /// An atlas of the engine's defaults; see [`Self::with_config`].
    pub fn new(
        pages: Vec<Texture2D>,
        origins: Vec<(u32, u32)>,
        extra: Vec<(String, Texture2D)>,
        manifest: &AssetManifest,
    ) -> Self {
        Self::with_config(SpriteConfig::DEFAULT, pages, origins, extra, manifest)
    }

    /// The atlas of `manifest`: the texture and the origin of each page, and the sheets by their path.
    pub fn with_config(
        config: SpriteConfig,
        pages: Vec<Texture2D>,
        origins: Vec<(u32, u32)>,
        extra: Vec<(String, Texture2D)>,
        manifest: &AssetManifest,
    ) -> Self {
        let mut this = Self {
            config,
            clumps: Clumps::new(config.clumps),
            textures: vec![pages[0].clone()],
            pages,
            origins,
            white_page: 0,
            sheet_normals: vec![false],
            by_artwork: HashMap::new(),
            sheets: HashMap::new(),
            white: None,
            masks: HashMap::new(),
            frame_masks: HashMap::new(),
            stamp: None,
            glow_material: None,
            glow_aimed: false,
            glow_bound: false,
            glow_frame: None,
            glow_span: None,
            welded: Vec::new(),
            scratch: Mesh {
                vertices: Vec::new(),
                indices: Vec::new(),
                texture: None,
            },
        };
        for entry in manifest
            .entries
            .iter()
            .filter(|entry| entry.texture.is_none())
        {
            this.register(entry, ATLAS_TEXTURE);
        }
        let white = this
            .by_artwork
            .get(artwork_key(config.white_patch))
            .filter(|asset| asset.texture == ATLAS_TEXTURE)
            .map(|asset| asset.frame);
        if let Some(frame) = white {
            let (page, local) = this.page_of(ATLAS_TEXTURE, frame);
            this.white_page = (frame.y / ATLAS_PAGE_ROWS) as usize;
            this.white = Some((
                (local.x as f32 + local.width as f32 / 2.0) / page.width(),
                (local.y as f32 + local.height as f32 / 2.0) / page.height(),
            ));
        }
        this.add_sheets(extra, manifest);
        this
    }

    /// Brings sheet textures that were left out of [`Self::new`], each under the path the manifest gave it.
    pub fn add_sheets(&mut self, extra: Vec<(String, Texture2D)>, manifest: &AssetManifest) {
        let mut added = Vec::new();
        for (path, texture) in extra {
            let index = self.textures.len();
            self.textures.push(texture);
            self.sheet_normals.push(false);
            added.push((path, index));
        }
        for entry in &manifest.entries {
            let Some(path) = &entry.texture else {
                continue;
            };
            let Some(&(_, index)) = added.iter().find(|(added, _)| added == path) else {
                continue;
            };
            if let Some(size) = entry.texture_size {
                self.sheet_normals[index] = self.textures[index].width() >= 2.0 * size.width as f32;
            }
            self.register(entry, index);
        }
    }

    /// Records the sheet and the sprite `entry` describes as cut from texture `texture`.
    fn register(&mut self, entry: &AssetEntry, texture: usize) {
        if let (Some(sheet), Some(frames)) = (&entry.sheet, &entry.frames)
            && let Some(ink) = entry.ink
        {
            self.sheets.insert(
                artwork_key(&entry.source).to_owned(),
                SheetAsset {
                    ink,
                    texture,
                    columns: sheet.columns as usize,
                    rows: sheet.rows as usize,
                    frames: frames.clone(),
                    poses: sheet.poses.clone(),
                },
            );
        }
        if let Some(frame) = entry.primary_frame() {
            self.by_artwork.insert(
                artwork_key(&entry.source).to_owned(),
                SpriteAsset {
                    frame,
                    ink: entry.ink,
                    texture,
                    sway: entry.sway,
                },
            );
        }
    }

    /// Measures where every sprite of the shared atlas is solid, out of the atlas's own pixels.
    pub fn measure_cover(&mut self, width: u32, height: u32, rgba: &[u8]) {
        self.masks = cover_masks(
            self.by_artwork
                .iter()
                .filter(|(_, asset)| asset.texture == ATLAS_TEXTURE && asset.ink.is_some())
                .map(|(key, asset)| (key.as_str(), asset.frame)),
            width,
            height,
            rgba,
        );
        self.frame_masks = self
            .by_artwork
            .iter()
            .filter(|(_, asset)| asset.texture == ATLAS_TEXTURE && asset.ink.is_some())
            .filter_map(|(key, asset)| {
                let frame = asset.frame;
                let mask = self.masks.get(key.as_str())?;
                Some(((frame.x, frame.y, frame.width, frame.height), mask.clone()))
            })
            .collect();
    }

    /// Where the artwork drawn from `frame` is solid, if it was measured.
    pub fn cover_of_frame(&self, frame: SpriteFrame) -> Option<&CoverMask> {
        self.frame_masks
            .get(&(frame.x, frame.y, frame.width, frame.height))
    }

    /// Where the artwork of `source` is solid, if it was measured.
    pub fn cover_mask(&self, source: &str) -> Option<&CoverMask> {
        self.masks.get(artwork_key(source))
    }

    /// Whether the atlas has the [white patch](SpriteConfig::white_patch).
    pub fn has_white_patch(&self) -> bool {
        self.white.is_some()
    }

    /// The sprite of `source`, or `None` if the atlas does not have it.
    pub fn asset(&self, source: &str) -> Option<SpriteAsset> {
        self.by_artwork.get(artwork_key(source)).copied()
    }

    /// The sheet of poses at `source`, for an animation.
    pub fn sheet(&self, source: &str) -> Option<&SheetAsset> {
        self.sheets.get(artwork_key(source))
    }

    /// The frame for something standing on `ground` and the rectangle to draw it.
    pub fn standing(
        &self,
        source: &str,
        ground: ScreenPoint,
        tile_width: f64,
    ) -> Option<(SpriteFrame, SpriteLayout)> {
        let asset = self.by_artwork.get(artwork_key(source))?;
        Some((asset.frame, ink_layout(ground, asset.ink?, tile_width)))
    }

    /// The texture a draw names, or the shared atlas if it names one that is not loaded.
    pub(super) fn texture(&self, index: usize) -> &Texture2D {
        self.textures.get(index).unwrap_or(&self.textures[0])
    }

    /// The texture `frame` is cut from and the frame inside it: the atlas page, or the sheet `texture` names.
    pub(super) fn page_of(&self, texture: usize, frame: SpriteFrame) -> (Texture2D, SpriteFrame) {
        if texture != ATLAS_TEXTURE {
            return (self.texture(texture).clone(), frame);
        }
        let page = ((frame.y / ATLAS_PAGE_ROWS) as usize).min(self.pages.len() - 1);
        let (left, top) = self.origins[page];
        let local = SpriteFrame {
            x: frame.x + left,
            y: frame.y % ATLAS_PAGE_ROWS + top,
            ..frame
        };
        (self.pages[page].clone(), local)
    }

    /// Clears the scratch mesh and points it at `texture`: a draw fills it and hands it to Macroquad.
    pub(super) fn begin_mesh(&mut self, texture: Option<Texture2D>) -> &mut Mesh {
        let mesh = &mut self.scratch;
        mesh.vertices.clear();
        mesh.indices.clear();
        mesh.texture = texture;
        mesh
    }

    /// Hands the scratch mesh to Macroquad; during the depth pass every vertex first carries the depth stamp.
    pub(super) fn submit(&mut self) {
        if let Some(stamp) = self.stamp {
            for vertex in &mut self.scratch.vertices {
                stamp.over(vertex);
            }
        }
        let flag = self.scratch.texture.as_ref().map_or(0.0, |texture| {
            if self
                .pages
                .iter()
                .any(|page| page.raw_miniquad_id() == texture.raw_miniquad_id())
            {
                return 0.0;
            }
            self.textures
                .iter()
                .position(|known| known.raw_miniquad_id() == texture.raw_miniquad_id())
                .map_or(marks::UNLIT, |index| self.map_flag(index))
        });
        if flag != 0.0 {
            for vertex in &mut self.scratch.vertices {
                if vertex.normal.z < 0.5 {
                    vertex.normal.x = flag;
                }
            }
        }
        draw_mesh(&self.scratch);
    }

    /// What a vertex drawn from texture `index` says about its normal map in `normal.x`.
    pub(super) fn map_flag(&self, index: usize) -> f32 {
        if index == ATLAS_TEXTURE {
            0.0
        } else if self.sheet_normals.get(index).copied().unwrap_or(false) {
            marks::SHEET_NORMALS
        } else {
            marks::UNLIT
        }
    }

    /// The frame's pixels in its texture, pulled in by the configured inset on every side.
    pub(super) fn source(&self, frame: SpriteFrame) -> Rect {
        let inset = self.config.inset;
        Rect::new(
            frame.x as f32 + inset,
            frame.y as f32 + inset,
            frame.width as f32 - inset * 2.0,
            frame.height as f32 - inset * 2.0,
        )
    }

    /// Whether `layout` would land anywhere within `screen`.
    pub fn on_screen_in(layout: SpriteLayout, screen: (f32, f32)) -> bool {
        let (x, y) = (layout.x as f32, layout.y as f32);
        x + layout.width as f32 >= 0.0
            && y + layout.height as f32 >= 0.0
            && x <= screen.0
            && y <= screen.1
    }

    /// Whether `layout` would land anywhere on screen.
    pub fn on_screen(layout: SpriteLayout) -> bool {
        Self::on_screen_in(layout, (screen_width(), screen_height()))
    }
}

/// The mask of each of `frames`, read from an image `width` by `height` pixels of four bytes.
pub(super) fn cover_masks<'a>(
    frames: impl Iterator<Item = (&'a str, SpriteFrame)>,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> HashMap<String, CoverMask> {
    if rgba.len() < width as usize * height as usize * 4 {
        return HashMap::new();
    }
    frames
        .filter(|(_, frame)| {
            frame.x.saturating_add(frame.width) <= width
                && frame.y.saturating_add(frame.height) <= height
        })
        .map(|(key, frame)| {
            let mask = CoverMask::from_alpha(frame.width, frame.height, |x, y| {
                let pixel = (frame.y + y) as usize * width as usize + (frame.x + x) as usize;
                rgba[pixel * 4 + 3]
            });
            (key.to_owned(), mask)
        })
        .collect()
}

#[cfg(test)]
#[path = "atlas.test.rs"]
mod tests;
