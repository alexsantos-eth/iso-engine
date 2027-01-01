use std::collections::HashMap;

use iso_engine_core::assets::{
    AssetEntry, AssetKind, AssetManifest, InkBox, MANIFEST_SCHEMA_VERSION, SpriteAnchor,
    SpriteFrame,
};
use iso_engine_core::grid::ChunkGrid;
use iso_engine_core::lighting::{
    BoxMetrics, PhaseLight, ShadowProjection, ShadowVolume, ShadowVolumes, VolumeColumn,
};
use iso_engine_core::terrain::BasicMaterial;
use macroquad::prelude::{BLANK, Image, WHITE};

use super::*;
use crate::shadows::{BakedShadowConfig, CastFireConfig, SilhouetteMasks};

/// Small chunks and maps, so that a bake is quick.
pub(in crate::shadows) const SMALL: BakedShadowConfig = BakedShadowConfig {
    grid: match ChunkGrid::new(8) {
        Ok(grid) => grid,
        Err(_) => panic!("a valid size"),
    },
    pixels_per_tile: 12,
    slots_across: 2,
    fire: CastFireConfig {
        slot_texels: 120,
        ..CastFireConfig::DEFAULT
    },
    ..BakedShadowConfig::DEFAULT
};

pub(in crate::shadows) const METRICS: BoxMetrics = BoxMetrics {
    tile_width: 64.0,
    box_height: 32.0,
};

/// A sun whose shadows fall towards `+x`.
pub(in crate::shadows) const SUN: PhaseLight = PhaseLight {
    shadow: ShadowProjection {
        dir_x: 1.0,
        dir_y: 0.0,
        stretch: 1.5,
        alpha: 0.5,
    },
    shadow_strength: 1.0,
};

/// Flat ground with a step up at `x = 6`, a stair at `(5, 1)` and whatever a test stands on it.
pub(in crate::shadows) struct Land {
    chunks: HashMap<ChunkCoord, Vec<TerrainColumn>>,
    /// What stands in it: the name of its artwork and its cell.
    pub(in crate::shadows) posts: Vec<(&'static str, WorldCoord)>,
}

pub(in crate::shadows) fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

pub(in crate::shadows) fn chunk(cx: i32, cy: i32) -> ChunkCoord {
    ChunkCoord { cx, cy }
}

impl Land {
    pub(in crate::shadows) fn new(
        chunks: &[ChunkCoord],
        posts: &[(&'static str, WorldCoord)],
    ) -> Self {
        let mut land = Self {
            chunks: HashMap::new(),
            posts: posts.to_vec(),
        };
        for chunk in chunks {
            land.load(*chunk);
        }
        land
    }

    pub(in crate::shadows) fn load(&mut self, chunk: ChunkCoord) {
        let column = |at: WorldCoord| match (at.x, at.y) {
            (5, 1) => TerrainColumn::new(at, 1, BasicMaterial::Stairs),
            (4, 1) => TerrainColumn::new(at, 0, BasicMaterial::Road),
            (6, _) => TerrainColumn::new(at, 1, BasicMaterial::Cover),
            _ => TerrainColumn::new(at, 0, BasicMaterial::Cover),
        };
        let columns = SMALL.grid.columns(chunk).map(column).collect();
        self.chunks.insert(chunk, columns);
    }

    pub(in crate::shadows) fn unload(&mut self, chunk: ChunkCoord) {
        self.chunks.remove(&chunk);
    }
}

impl ShadowWorld for Land {
    type Material = BasicMaterial;

    fn columns(&self, chunk: ChunkCoord) -> Option<&[TerrainColumn]> {
        self.chunks.get(&chunk).map(Vec::as_slice)
    }

    fn column_at(&self, cell: WorldCoord) -> Option<TerrainColumn> {
        let columns = self.chunks.get(&SMALL.grid.chunk_of(cell))?;
        columns.iter().find(|column| column.coord == cell).copied()
    }

    fn standing(&self, chunk: ChunkCoord) -> impl Iterator<Item = StandingSprite<'_>> {
        self.posts
            .iter()
            .filter(move |(_, cell)| self.is_loaded(chunk) && SMALL.grid.chunk_of(*cell) == chunk)
            .map(|(source, cell)| StandingSprite {
                source,
                cell: *cell,
                footprint: Footprint::default(),
                elevation: level_at(self, cell.x, cell.y).unwrap_or(0.0),
            })
    }

    fn stairs_source(&self, up: WorldCoord) -> Option<&str> {
        (up == cell(1, 0)).then_some("/cutout.png")
    }
}

fn entry(name: &str, x: u32, kind: Option<&str>) -> AssetEntry {
    AssetEntry {
        id: name.to_owned(),
        kind: AssetKind::Entity,
        source: name.to_owned(),
        data_tiles: None,
        frame: Some(SpriteFrame {
            x,
            y: 0,
            width: 16,
            height: 32,
        }),
        frames: None,
        texture: kind.map(str::to_owned),
        texture_size: None,
        sheet: None,
        anchor: SpriteAnchor { x: 0.5, y: 1.0 },
        ink: Some(InkBox {
            x: -0.25,
            y: -1.0,
            width: 0.5,
            height: 1.0,
        }),
        color_variants: 1,
        sway: None,
    }
}

/// A page with two solid posts and a manifest that also names a sheet of its own.
pub(in crate::shadows) fn masks() -> SilhouetteMasks {
    let mut page = Image::gen_image_color(64, 32, BLANK);
    for (x, y) in (0..32).flat_map(|x| (0..32).map(move |y| (x, y))) {
        page.set_pixel(x, y, WHITE);
    }
    let manifest = AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "atlas.png".to_owned(),
        atlas_size: SpriteFrame {
            x: 0,
            y: 0,
            width: 64,
            height: 32,
        },
        entries: vec![
            entry("/post.png", 0, None),
            entry("/cutout.png", 16, None),
            entry("/sheet.png", 0, Some("sheet.png")),
        ],
    };
    SilhouetteMasks::new(&page, &manifest)
}

/// The volume of the post, half a tile thick and a block and a half tall. The cutout has none.
pub(in crate::shadows) fn volumes() -> ShadowVolumes {
    let column = VolumeColumn {
        x: 0.0,
        y: 0.0,
        runs: [(0.0, 1.5), (0.0, 0.0)],
        len: 1,
    };
    ShadowVolumes::new([("/post.png".to_owned(), ShadowVolume::new(0.5, vec![column]))])
}

/// A world of one chunk that says no more than it has to.
struct Bare;

impl ShadowWorld for Bare {
    type Material = BasicMaterial;

    fn columns(&self, at: ChunkCoord) -> Option<&[TerrainColumn]> {
        (at == chunk(0, 0)).then_some(&[])
    }

    fn column_at(&self, _: WorldCoord) -> Option<TerrainColumn> {
        None
    }

    fn standing(&self, _: ChunkCoord) -> impl Iterator<Item = StandingSprite<'_>> {
        std::iter::empty()
    }
}

#[test]
fn a_chunk_with_columns_is_loaded_and_shown() {
    assert!(Bare.is_loaded(chunk(0, 0)) && Bare.is_shown(chunk(0, 0)));
    assert!(!Bare.is_loaded(chunk(1, 0)) && !Bare.is_shown(chunk(1, 0)));
    assert_eq!(Bare.stairs_source(cell(1, 0)), None);
    assert_eq!(Bare.standing(chunk(0, 0)).count(), 0);
}

#[test]
fn the_level_is_the_top_of_the_column() {
    let land = Land::new(&[chunk(0, 0)], &[]);
    assert_eq!(level_at(&land, 6, 3), Some(1.0));
    assert_eq!(level_at(&land, 2, 3), Some(0.0));
    assert_eq!(level_at(&land, 9, 3), None);
}
